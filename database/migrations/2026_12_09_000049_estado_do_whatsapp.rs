use laravel::db::{self, AnyTransaction};

// Estado da conexão por QR Code (H97, RF-17 CA12), avisado pelo serviço de WhatsApp. O trilho da
// operação mostra o estado em texto; a queda não trava pedido nenhum.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
            ADD COLUMN whatsapp_estado varchar(12) NOT NULL DEFAULT 'desconectado'
                CHECK (whatsapp_estado IN ('desconectado', 'conectando', 'qrcode', 'conectado', 'reconectando'))"
    )
    .unprepared()
    .await?;

    Ok(())
}
