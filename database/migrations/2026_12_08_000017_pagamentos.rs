use laravel::db::{self, AnyTransaction};

// Recebimento (H38, RF-10 CA1 a CA4, RF-09 erro de caixa fechado). O pagamento chega pela fila do
// aparelho (`pagamento_registrado`), em uma ou mais partes, no caixa aberto do aparelho. A venda fica
// pendente até as partes somarem o total; aí passa a paga.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN situacao varchar(10) NOT NULL DEFAULT 'pendente'
            CHECK (situacao IN ('pendente', 'paga'));

        CREATE TABLE pagamentos (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            venda_id bigint NOT NULL,
            caixa_id bigint NOT NULL,
            evento_id uuid NOT NULL,
            parte smallint NOT NULL,
            forma varchar(10) NOT NULL CHECK (forma IN ('dinheiro', 'cartao')),
            valor_centavos bigint NOT NULL CHECK (valor_centavos > 0),
            recebido_centavos bigint CHECK (recebido_centavos >= valor_centavos),
            troco_centavos bigint NOT NULL DEFAULT 0 CHECK (troco_centavos >= 0),
            cartao_tipo varchar(7) CHECK (cartao_tipo IN ('credito', 'debito')),
            bandeira varchar(30),
            usuario_id bigint NOT NULL REFERENCES users (id),
            feito_no_aparelho_em timestamptz NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, venda_id) REFERENCES vendas (tenant_id, id),
            FOREIGN KEY (tenant_id, caixa_id) REFERENCES caixas (tenant_id, id),
            UNIQUE (tenant_id, evento_id, parte),
            CHECK (forma <> 'cartao' OR (cartao_tipo IS NOT NULL AND bandeira IS NOT NULL)),
            CHECK (forma <> 'dinheiro' OR recebido_centavos IS NOT NULL)
        );
        CREATE INDEX pagamentos_venda_index ON pagamentos (tenant_id, venda_id);
        CREATE INDEX pagamentos_caixa_index ON pagamentos (tenant_id, caixa_id);
        SELECT lancheiro_proteger_tabela_de_loja('pagamentos');"
    )
    .unprepared()
    .await?;

    Ok(())
}
