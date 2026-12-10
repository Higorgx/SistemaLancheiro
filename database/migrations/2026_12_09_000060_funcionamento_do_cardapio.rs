use laravel::db::{self, AnyTransaction};

// Funcionamento do cardápio (H120, H121): horário por dia da semana (lista vazia = sempre aberto;
// fechar antes de abrir passa da meia-noite), pausa de pedidos ('infinity' = até retomar) e o pedido
// mínimo da entrega.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
             ADD COLUMN horarios jsonb NOT NULL DEFAULT '[]' CHECK (jsonb_typeof(horarios) = 'array'),
             ADD COLUMN pausado_ate timestamptz,
             ADD COLUMN pedido_minimo_centavos integer NOT NULL DEFAULT 0 CHECK (pedido_minimo_centavos >= 0);"
    )
    .unprepared()
    .await?;
    Ok(())
}
