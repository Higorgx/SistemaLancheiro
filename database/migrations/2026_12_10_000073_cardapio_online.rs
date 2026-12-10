use laravel::db::{self, AnyTransaction};

// Pessoa técnica "Cardápio online" e limites de pedido por loja (H147, D-60). A pessoa técnica
// responde pelos pedidos sem login (cardápio, mesa pelo QR, WhatsApp integrado), não entra no
// sistema e não aparece na lista de pessoas. Os limites ficam dentro de uma faixa fixa.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE users ADD COLUMN tecnico boolean NOT NULL DEFAULT false;
         ALTER TABLE configuracoes_loja
             ADD COLUMN pedidos_por_ip_por_minuto int NOT NULL DEFAULT 10
                 CHECK (pedidos_por_ip_por_minuto BETWEEN 5 AND 30),
             ADD COLUMN pedidos_por_loja_por_minuto int NOT NULL DEFAULT 30
                 CHECK (pedidos_por_loja_por_minuto BETWEEN 10 AND 120);"
    )
    .unprepared()
    .await?;
    Ok(())
}
