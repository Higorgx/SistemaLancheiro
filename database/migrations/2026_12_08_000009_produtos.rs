use laravel::db::{self, AnyTransaction};

// Produtos do catálogo (H27, RF-12 CA1). A chave estrangeira composta só aceita categoria da
// própria loja (CA3) e impede excluir categoria com produto (H26 CA2, D-30).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE produtos (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            categoria_id bigint NOT NULL,
            nome varchar(120) NOT NULL,
            preco_centavos bigint NOT NULL CHECK (preco_centavos >= 0),
            disponivel boolean NOT NULL DEFAULT true,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, nome),
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, categoria_id) REFERENCES categorias (tenant_id, id)
        );
        CREATE INDEX produtos_categoria ON produtos (tenant_id, categoria_id);
        SELECT lancheiro_proteger_tabela_de_loja('produtos');"
    )
    .unprepared()
    .await?;

    Ok(())
}
