use laravel::db::{self, AnyTransaction};

// Taxa de serviço (revisão da Fase 20): a venda guarda a porcentagem de quando foi lançada, para
// "cobrar a taxa de novo" não usar a porcentagem que o dono mudou depois. Vendas antigas ficam
// nulas e usam a da loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN taxa_servico_percentual numeric(5, 2)
             CHECK (taxa_servico_percentual BETWEEN 0 AND 30);"
    )
    .unprepared()
    .await?;
    Ok(())
}
