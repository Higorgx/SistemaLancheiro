use laravel::db::{self, AnyTransaction};

// Perdas e ajustes (H56, RF-13 CA2 e CA3): entram em movimentos_de_estoque com motivo e usuário. O
// ajuste guarda o saldo anterior e a diferença; o saldo novo é a soma dos dois (D-50).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE movimentos_de_estoque
            ADD COLUMN motivo varchar(200),
            DROP CONSTRAINT movimentos_de_estoque_tipo_check,
            ADD CONSTRAINT movimentos_de_estoque_tipo_check
                CHECK (tipo IN ('venda', 'reversao_de_venda', 'perda', 'ajuste')),
            ADD CONSTRAINT movimentos_de_estoque_motivo_check
                CHECK ((tipo IN ('perda', 'ajuste')) = (motivo IS NOT NULL AND btrim(motivo) <> '')),
            ADD CONSTRAINT movimentos_de_estoque_venda_check
                CHECK ((tipo IN ('venda', 'reversao_de_venda')) = (venda_id IS NOT NULL)),
            ADD CONSTRAINT movimentos_de_estoque_perda_check CHECK (tipo <> 'perda' OR quantidade < 0);"
    )
    .unprepared()
    .await?;

    Ok(())
}
