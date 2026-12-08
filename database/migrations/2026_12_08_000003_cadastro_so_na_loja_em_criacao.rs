use laravel::db::{self, AnyTransaction};

// Revisão da Fase 1: o INSERT da plataforma em perfis e configuracoes_loja valia para qualquer loja.
// Agora vale só para a loja que o cadastro acabou de criar, marcada em `app.loja_em_criacao` na
// mesma transação (src/lojas.rs). Sem a marca, a plataforma não insere em loja nenhuma.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "DROP POLICY plataforma_cria ON perfis;
        DROP POLICY plataforma_cria ON configuracoes_loja;
        CREATE POLICY plataforma_cria ON perfis FOR INSERT TO lancheiro_app_plataforma
            WITH CHECK (tenant_id = nullif(current_setting('app.loja_em_criacao', true), '')::bigint);
        CREATE POLICY plataforma_cria ON configuracoes_loja FOR INSERT TO lancheiro_app_plataforma
            WITH CHECK (tenant_id = nullif(current_setting('app.loja_em_criacao', true), '')::bigint);"
    )
    .unprepared()
    .await?;

    Ok(())
}
