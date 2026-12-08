use laravel::db::{self, AnyTransaction};

// Base do isolamento por loja (RN-01, RNF-02, D-02, D-10).
// - O dono das tabelas pode assumir os papéis da aplicação só com SET ROLE, sem herdar permissões (D-13).
// - loja_atual() lê a loja da transação e falha quando ela não foi definida (falha fechada).
// - lancheiro_proteger_tabela_de_loja() é o único jeito de criar tabela de loja: RLS habilitada e
//   forçada, política pela loja atual para lancheiro_app_loja e permissões de escrita.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "GRANT lancheiro_app_loja, lancheiro_app_plataforma TO CURRENT_USER WITH INHERIT FALSE, SET TRUE;

        CREATE FUNCTION loja_atual() RETURNS bigint
            LANGUAGE sql STABLE
            AS $$ SELECT current_setting('app.current_tenant_id')::bigint $$;

        CREATE FUNCTION lancheiro_proteger_tabela_de_loja(tabela regclass) RETURNS void
            LANGUAGE plpgsql
            AS $$
            DECLARE
                sequencia text := pg_get_serial_sequence(tabela::text, 'id');
            BEGIN
                EXECUTE format('ALTER TABLE %s ENABLE ROW LEVEL SECURITY', tabela);
                EXECUTE format('ALTER TABLE %s FORCE ROW LEVEL SECURITY', tabela);
                EXECUTE format(
                    'CREATE POLICY loja_atual ON %s TO lancheiro_app_loja
                        USING (tenant_id = loja_atual()) WITH CHECK (tenant_id = loja_atual())',
                    tabela
                );
                EXECUTE format('GRANT SELECT, INSERT, UPDATE, DELETE ON %s TO lancheiro_app_loja', tabela);
                IF sequencia IS NOT NULL THEN
                    EXECUTE format('GRANT USAGE, SELECT ON SEQUENCE %s TO lancheiro_app_loja', sequencia);
                END IF;
            END
            $$;

        REVOKE EXECUTE ON FUNCTION lancheiro_proteger_tabela_de_loja(regclass) FROM PUBLIC;"
    )
    .unprepared()
    .await?;

    Ok(())
}
