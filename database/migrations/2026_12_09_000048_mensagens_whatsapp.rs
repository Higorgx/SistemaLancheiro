use laravel::db::{self, AnyTransaction};

// Mensagens que clientes mandam ao WhatsApp da loja (H96, RF-17 CA7): ligadas ao cliente pelo
// telefone e guardadas só pelo prazo de retenção (whatsapp::RETENCAO_DE_MENSAGENS_DIAS).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE mensagens_whatsapp (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            mensagem_id varchar(120) NOT NULL,
            telefone varchar(20) NOT NULL,
            texto varchar(4096) NOT NULL,
            cliente_id bigint,
            recebida_em timestamptz NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now(),
            UNIQUE (tenant_id, id),
            UNIQUE (tenant_id, mensagem_id),
            FOREIGN KEY (tenant_id, cliente_id) REFERENCES clientes (tenant_id, id)
        );
        CREATE INDEX mensagens_whatsapp_recebida_em ON mensagens_whatsapp (recebida_em);
        SELECT lancheiro_proteger_tabela_de_loja('mensagens_whatsapp');"
    )
    .unprepared()
    .await?;

    Ok(())
}
