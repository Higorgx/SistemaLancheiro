use laravel::db::{self, AnyTransaction};

// Respostas e avisos automáticos de WhatsApp (H98, RF-17 CA8 a CA11, CA13). Toda mensagem que sai
// passa pela fila: só para quem escreveu ou tem pedido em andamento, com intervalo variável entre
// envios, limite por minuto por loja e prazo de validade (vencida não sai).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
            ADD COLUMN whatsapp_resposta_automatica boolean NOT NULL DEFAULT false,
            ADD COLUMN whatsapp_resposta_texto varchar(300),
            ADD COLUMN whatsapp_proximo_envio_em timestamptz;

        CREATE TABLE fila_whatsapp (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            telefone varchar(20) NOT NULL,
            texto varchar(1000) NOT NULL,
            motivo varchar(10) NOT NULL CHECK (motivo IN ('resposta', 'status')),
            venda_id bigint,
            estado varchar(10) NOT NULL DEFAULT 'pendente' CHECK (estado IN ('pendente', 'enviada', 'vencida')),
            tentativas int NOT NULL DEFAULT 0,
            valida_ate timestamptz NOT NULL,
            enviada_em timestamptz,
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now(),
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, venda_id) REFERENCES vendas (tenant_id, id)
        );
        CREATE INDEX fila_whatsapp_pendentes ON fila_whatsapp (tenant_id, id) WHERE estado = 'pendente';
        SELECT lancheiro_proteger_tabela_de_loja('fila_whatsapp');"
    )
    .unprepared()
    .await?;

    Ok(())
}
