use laravel::db::{self, AnyTransaction};

// Combos (H29, RF-04, D-32): combo é um produto marcado, com itens fixos e grupos de escolha cujas
// opções apontam para produtos da mesma loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE produtos ADD COLUMN combo boolean NOT NULL DEFAULT false;

        ALTER TABLE opcoes ADD COLUMN produto_id bigint;
        ALTER TABLE opcoes ADD FOREIGN KEY (tenant_id, produto_id) REFERENCES produtos (tenant_id, id);

        CREATE TABLE itens_do_combo (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            combo_id bigint NOT NULL,
            produto_id bigint NOT NULL,
            quantidade smallint NOT NULL DEFAULT 1 CHECK (quantidade BETWEEN 1 AND 99),
            ordem integer NOT NULL DEFAULT 0,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, combo_id, produto_id),
            FOREIGN KEY (tenant_id, combo_id) REFERENCES produtos (tenant_id, id) ON DELETE CASCADE,
            FOREIGN KEY (tenant_id, produto_id) REFERENCES produtos (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('itens_do_combo');"
    )
    .unprepared()
    .await?;

    Ok(())
}
