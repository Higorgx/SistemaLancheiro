use laravel::db::{self, AnyTransaction};

// Modos de WhatsApp da loja (H74, RF-17). O segredo assina o webhook da integração (API oficial ou
// serviço por QR Code); pedido que chega e não vira venda fica pendente com o motivo, sem se perder.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
            ADD COLUMN whatsapp_modo varchar(10) NOT NULL DEFAULT 'desligado'
                CHECK (whatsapp_modo IN ('desligado', 'manual', 'link', 'api', 'qrcode')),
            ADD COLUMN whatsapp_segredo varchar(64) NOT NULL DEFAULT replace(gen_random_uuid()::text, '-', '');

        ALTER TABLE vendas DROP CONSTRAINT vendas_canal_check;
        ALTER TABLE vendas ADD CONSTRAINT vendas_canal_check
            CHECK (canal IN ('balcao', 'cardapio', 'delivery', 'mesa', 'whatsapp'));

        CREATE TABLE pedidos_whatsapp (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            mensagem_id varchar(120) NOT NULL,
            telefone varchar(20) NOT NULL,
            itens jsonb NOT NULL,
            estado varchar(10) NOT NULL CHECK (estado IN ('criado', 'pendente')),
            motivo text,
            venda_id bigint,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            UNIQUE (tenant_id, mensagem_id),
            FOREIGN KEY (tenant_id, venda_id) REFERENCES vendas (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('pedidos_whatsapp');"
    )
    .unprepared()
    .await?;

    Ok(())
}
