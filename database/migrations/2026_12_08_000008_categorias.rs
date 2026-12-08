use laravel::db::{self, AnyTransaction};

// Categorias do catálogo (H26, RF-12). `(tenant_id, id)` único para o produto apontar só para
// categoria da própria loja (H27 CA3).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE categorias (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(60) NOT NULL,
            ordem integer NOT NULL DEFAULT 0,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, nome),
            UNIQUE (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('categorias');"
    )
    .unprepared()
    .await?;

    Ok(())
}
