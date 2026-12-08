use laravel::db::{self, AnyTransaction};

// Compra recebida e entrada de mercadoria (H54, RF-12 CA2 a CA4). A compra é gravada já confirmada:
// cada item soma ao saldo do insumo e recalcula o custo médio ponderado na mesma transação (D-48).
// O item guarda saldo e custo médio de antes da entrada, para conferir o cálculo depois.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE compras (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            fornecedor_id bigint NOT NULL,
            usuario_id bigint NOT NULL REFERENCES users (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, fornecedor_id) REFERENCES fornecedores (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('compras');

        CREATE TABLE itens_da_compra (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            compra_id bigint NOT NULL,
            insumo_id bigint NOT NULL,
            quantidade numeric(12, 3) NOT NULL CHECK (quantidade > 0),
            custo_unitario_centavos bigint NOT NULL CHECK (custo_unitario_centavos > 0),
            saldo_anterior numeric(12, 3) NOT NULL,
            custo_medio_anterior_centavos numeric(14, 4) NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, compra_id) REFERENCES compras (tenant_id, id),
            FOREIGN KEY (tenant_id, insumo_id) REFERENCES insumos (tenant_id, id)
        );
        CREATE INDEX itens_da_compra_compra ON itens_da_compra (tenant_id, compra_id);
        SELECT lancheiro_proteger_tabela_de_loja('itens_da_compra');"
    )
    .unprepared()
    .await?;

    Ok(())
}
