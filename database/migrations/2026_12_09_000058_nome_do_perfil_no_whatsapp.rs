use laravel::db::{self, AnyTransaction};

// Nome do perfil de quem escreveu ao WhatsApp da loja: agrupa a conversa com um nome e preenche o
// cadastro rápido do cliente (H105).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE mensagens_whatsapp ADD COLUMN nome_do_perfil varchar(100);
         CREATE INDEX mensagens_whatsapp_telefone_index ON mensagens_whatsapp (tenant_id, telefone, recebida_em DESC);"
    )
    .unprepared()
    .await?;
    Ok(())
}
