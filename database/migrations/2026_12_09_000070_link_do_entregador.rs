use laravel::db::{self, AnyTransaction};

// Link do entregador (H142): segredo de uma entrega só, trocado quando muda o entregador, para quem
// está na rua avançar o status sem login.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN link_do_entregador uuid;
         CREATE UNIQUE INDEX vendas_link_do_entregador ON vendas (link_do_entregador)
             WHERE link_do_entregador IS NOT NULL;"
    )
    .unprepared()
    .await?;
    Ok(())
}
