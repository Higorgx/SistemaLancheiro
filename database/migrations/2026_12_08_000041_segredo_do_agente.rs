use laravel::db::{self, AnyTransaction};

// Caminho sem internet da impressão (arquitetura 10, H62): o PDV manda a comanda direto ao agente
// local com este segredo, que a loja informa ao agente (LANCHEIRO_SEGREDO_LOCAL). Um por loja,
// sorteado na criação (122 bits do gen_random_uuid).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja ADD COLUMN segredo_do_agente varchar(32) NOT NULL
            DEFAULT replace(gen_random_uuid()::text, '-', '');"
    )
    .unprepared()
    .await?;

    Ok(())
}
