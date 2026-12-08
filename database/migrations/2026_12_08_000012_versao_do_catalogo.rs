use laravel::db::{self, AnyTransaction};

// Versão do catálogo por loja (H30, RF-03 CA4, RF-23, D-07). Um gatilho em cada tabela do catálogo
// sobe a versão em toda alteração, venha de onde vier: nenhuma escrita esquece de avisar o PDV.
// Loja sem linha está na versão 0.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE versoes_do_catalogo (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL UNIQUE REFERENCES lojas (id),
            versao bigint NOT NULL,
            updated_at timestamptz NOT NULL
        );
        SELECT lancheiro_proteger_tabela_de_loja('versoes_do_catalogo');

        CREATE FUNCTION lancheiro_catalogo_mudou() RETURNS trigger
            LANGUAGE plpgsql
            AS $$
            DECLARE
                loja bigint;
            BEGIN
                -- Exclusão em cascata roda como dono da tabela, que a RLS forçada barra. A linha-mãe
                -- (produto ou grupo) já subiu a versão no mesmo comando, então a cascata não sobe.
                IF current_user <> 'lancheiro_app_loja' THEN
                    RETURN NULL;
                END IF;
                IF TG_OP = 'DELETE' THEN
                    loja := OLD.tenant_id;
                ELSE
                    loja := NEW.tenant_id;
                END IF;
                INSERT INTO versoes_do_catalogo (tenant_id, versao, updated_at) VALUES (loja, 1, now())
                ON CONFLICT (tenant_id) DO UPDATE SET versao = versoes_do_catalogo.versao + 1, updated_at = now();
                RETURN NULL;
            END
            $$;

        CREATE TRIGGER catalogo_mudou AFTER INSERT OR UPDATE OR DELETE ON categorias
            FOR EACH ROW EXECUTE FUNCTION lancheiro_catalogo_mudou();
        CREATE TRIGGER catalogo_mudou AFTER INSERT OR UPDATE OR DELETE ON produtos
            FOR EACH ROW EXECUTE FUNCTION lancheiro_catalogo_mudou();
        CREATE TRIGGER catalogo_mudou AFTER INSERT OR UPDATE OR DELETE ON grupos_de_opcoes
            FOR EACH ROW EXECUTE FUNCTION lancheiro_catalogo_mudou();
        CREATE TRIGGER catalogo_mudou AFTER INSERT OR UPDATE OR DELETE ON opcoes
            FOR EACH ROW EXECUTE FUNCTION lancheiro_catalogo_mudou();
        CREATE TRIGGER catalogo_mudou AFTER INSERT OR UPDATE OR DELETE ON itens_do_combo
            FOR EACH ROW EXECUTE FUNCTION lancheiro_catalogo_mudou();"
    )
    .unprepared()
    .await?;

    Ok(())
}
