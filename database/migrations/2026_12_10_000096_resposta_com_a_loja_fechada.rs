use laravel::db::{self, AnyTransaction};

// Mensagem do WhatsApp com a loja fechada, personalizável ao lado da resposta automática (pedido do
// usuário). Nula: vale a mensagem padrão.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja ADD COLUMN whatsapp_resposta_fechada varchar(300)"
    )
    .unprepared()
    .await?;
    Ok(())
}
