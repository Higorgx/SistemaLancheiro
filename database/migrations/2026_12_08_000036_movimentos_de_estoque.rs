use laravel::db::{self, AnyTransaction};

// Movimentos de estoque (H55, RF-13 CA1, RF-24 CA4): cada baixa de venda e cada reversão por
// cancelamento ou devolução, com o saldo de antes. Quantidade com sinal: saída negativa, volta
// positiva. Perdas, ajustes e inventário (H56, H57) entram nesta tabela (D-49).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE itens_da_venda ADD CONSTRAINT itens_da_venda_tenant_id_id_key UNIQUE (tenant_id, id);

        CREATE TABLE movimentos_de_estoque (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            insumo_id bigint NOT NULL,
            tipo varchar(20) NOT NULL CHECK (tipo IN ('venda', 'reversao_de_venda')),
            quantidade numeric(12, 3) NOT NULL CHECK (quantidade <> 0),
            saldo_anterior numeric(12, 3) NOT NULL,
            venda_id bigint,
            item_da_venda_id bigint,
            auditoria_id bigint,
            usuario_id bigint NOT NULL REFERENCES users (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CHECK ((venda_id IS NULL) = (item_da_venda_id IS NULL)),
            FOREIGN KEY (tenant_id, insumo_id) REFERENCES insumos (tenant_id, id),
            FOREIGN KEY (tenant_id, venda_id) REFERENCES vendas (tenant_id, id),
            FOREIGN KEY (tenant_id, item_da_venda_id) REFERENCES itens_da_venda (tenant_id, id),
            FOREIGN KEY (tenant_id, auditoria_id) REFERENCES auditorias (tenant_id, id)
        );
        CREATE INDEX movimentos_de_estoque_venda ON movimentos_de_estoque (tenant_id, venda_id);
        CREATE INDEX movimentos_de_estoque_insumo ON movimentos_de_estoque (tenant_id, insumo_id);
        SELECT lancheiro_proteger_tabela_de_loja('movimentos_de_estoque');"
    )
    .unprepared()
    .await?;

    Ok(())
}
