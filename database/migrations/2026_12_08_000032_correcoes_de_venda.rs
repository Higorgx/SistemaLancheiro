use laravel::db::{self, AnyTransaction};

// Correções de venda (H51, RF-24, RN-03, UC-09): cancelamento, estorno, devolução e reabertura.
// Cada correção vira uma linha de auditoria (estado anterior em `valor_anterior`) e, quando mexe em
// dinheiro, uma saída por pagamento no caixa em que ele entrou (D-45).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas
            DROP CONSTRAINT vendas_situacao_check,
            ADD CONSTRAINT vendas_situacao_check CHECK (situacao IN ('pendente', 'paga', 'cancelada', 'estornada'));
        ALTER TABLE itens_da_venda
            ADD COLUMN devolvidos integer NOT NULL DEFAULT 0,
            ADD CONSTRAINT itens_da_venda_devolvidos_check CHECK (devolvidos BETWEEN 0 AND quantidade);
        ALTER TABLE pagamentos
            ADD COLUMN revertido_em timestamptz,
            ADD CONSTRAINT pagamentos_tenant_id_id_key UNIQUE (tenant_id, id);
        CREATE TABLE saidas_de_correcao (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            auditoria_id bigint NOT NULL,
            venda_id bigint NOT NULL,
            pagamento_id bigint NOT NULL,
            caixa_id bigint NOT NULL,
            acao varchar(12) NOT NULL CHECK (acao IN ('cancelamento', 'estorno', 'devolucao', 'reabertura')),
            forma varchar(10) NOT NULL CHECK (forma IN ('dinheiro', 'cartao', 'pix_chave')),
            valor_centavos bigint NOT NULL CHECK (valor_centavos > 0),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, auditoria_id) REFERENCES auditorias (tenant_id, id),
            FOREIGN KEY (tenant_id, venda_id) REFERENCES vendas (tenant_id, id),
            FOREIGN KEY (tenant_id, pagamento_id) REFERENCES pagamentos (tenant_id, id),
            FOREIGN KEY (tenant_id, caixa_id) REFERENCES caixas (tenant_id, id)
        );
        CREATE INDEX saidas_de_correcao_caixa_index ON saidas_de_correcao (tenant_id, caixa_id);
        CREATE INDEX saidas_de_correcao_pagamento_index ON saidas_de_correcao (tenant_id, pagamento_id);
        SELECT lancheiro_proteger_tabela_de_loja('saidas_de_correcao');"
    )
    .unprepared()
    .await?;

    Ok(())
}
