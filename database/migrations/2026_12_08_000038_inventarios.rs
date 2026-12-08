use laravel::db::{self, AnyTransaction};

// Inventário (H57, RF-13 CA4): aberto com todos os insumos, recebe a contagem por item e, ao
// concluir, grava o saldo do sistema, a diferença e ajusta o saldo por movimento `inventario`.
// Um inventário aberto por loja (D-51).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE inventarios (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            usuario_id bigint NOT NULL REFERENCES users (id),
            concluido_por bigint REFERENCES users (id),
            concluido_em timestamptz,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            CHECK ((concluido_em IS NULL) = (concluido_por IS NULL))
        );
        CREATE UNIQUE INDEX inventarios_um_aberto_por_loja ON inventarios (tenant_id) WHERE concluido_em IS NULL;
        SELECT lancheiro_proteger_tabela_de_loja('inventarios');

        CREATE TABLE itens_do_inventario (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            inventario_id bigint NOT NULL,
            insumo_id bigint NOT NULL,
            contado numeric(12, 3) CHECK (contado >= 0),
            saldo_no_sistema numeric(12, 3),
            diferenca numeric(12, 3),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, inventario_id, insumo_id),
            CHECK ((saldo_no_sistema IS NULL) = (diferenca IS NULL)),
            CHECK (diferenca IS NULL OR contado IS NOT NULL),
            FOREIGN KEY (tenant_id, inventario_id) REFERENCES inventarios (tenant_id, id),
            FOREIGN KEY (tenant_id, insumo_id) REFERENCES insumos (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('itens_do_inventario');

        ALTER TABLE movimentos_de_estoque
            ADD COLUMN inventario_id bigint,
            ADD FOREIGN KEY (tenant_id, inventario_id) REFERENCES inventarios (tenant_id, id),
            DROP CONSTRAINT movimentos_de_estoque_tipo_check,
            ADD CONSTRAINT movimentos_de_estoque_tipo_check
                CHECK (tipo IN ('venda', 'reversao_de_venda', 'perda', 'ajuste', 'inventario')),
            ADD CONSTRAINT movimentos_de_estoque_inventario_check
                CHECK ((tipo = 'inventario') = (inventario_id IS NOT NULL));"
    )
    .unprepared()
    .await?;

    Ok(())
}
