use laravel::db::{self, AnyTransaction};

// Estoque insuficiente (H58, RF-13 erro): a loja escolhe avisar ou bloquear a venda com internet.
// Venda sem internet nunca é bloqueada (arquitetura 8.6). Começa em avisar (D-52).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja ADD COLUMN estoque_insuficiente varchar(8) NOT NULL DEFAULT 'avisar'
            CHECK (estoque_insuficiente IN ('avisar', 'bloquear'));"
    )
    .unprepared()
    .await?;

    Ok(())
}
