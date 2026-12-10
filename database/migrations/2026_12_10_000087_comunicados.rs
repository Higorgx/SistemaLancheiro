use laravel::db::{self, AnyTransaction};

// Comunicados da plataforma (H158, D-114): aviso para todas as lojas ou para as de um plano, com
// início e fim. Só a plataforma grava; a loja lê pelo papel da plataforma, no topo da retaguarda.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE comunicados (
             id bigserial PRIMARY KEY,
             texto varchar(300) NOT NULL,
             plano_id bigint REFERENCES planos (id),
             inicio timestamptz NOT NULL,
             fim timestamptz NOT NULL,
             usuario_id bigint NOT NULL REFERENCES users (id),
             created_at timestamptz NOT NULL DEFAULT now(),
             CHECK (fim > inicio)
         );
         CREATE INDEX comunicados_vigentes ON comunicados (fim, inicio);
         GRANT SELECT, INSERT, UPDATE (fim) ON comunicados TO lancheiro_app_plataforma;
         GRANT USAGE ON SEQUENCE comunicados_id_seq TO lancheiro_app_plataforma;"
    )
    .unprepared()
    .await?;
    Ok(())
}
