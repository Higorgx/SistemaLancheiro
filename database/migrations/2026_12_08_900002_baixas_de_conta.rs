use laravel::db::{self, AnyTransaction};

// Baixa parcial e cancelamento de conta (H85, RF-20 CA2 e CA3). Cada baixa guarda o valor e o saldo
// que restou; o cancelamento muda o status e guarda quem, quando e por quê, sem apagar as baixas
// (D-91).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE baixas_de_conta (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            conta_id bigint NOT NULL,
            valor_centavos bigint NOT NULL CHECK (valor_centavos > 0),
            saldo_restante_centavos bigint NOT NULL CHECK (saldo_restante_centavos >= 0),
            pago_em date NOT NULL,
            usuario_id bigint NOT NULL REFERENCES users (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, conta_id) REFERENCES contas (tenant_id, id)
        );
        CREATE INDEX baixas_de_conta_por_conta ON baixas_de_conta (tenant_id, conta_id);
        SELECT lancheiro_proteger_tabela_de_loja('baixas_de_conta');
        ALTER TABLE contas
            ADD COLUMN pago_centavos bigint NOT NULL DEFAULT 0 CHECK (pago_centavos >= 0),
            ADD COLUMN cancelada_em timestamptz,
            ADD COLUMN cancelada_por bigint REFERENCES users (id),
            ADD COLUMN motivo_do_cancelamento varchar(200),
            ADD CONSTRAINT contas_pago_ate_o_valor CHECK (pago_centavos <= valor_centavos),
            ADD CONSTRAINT contas_cancelamento_completo CHECK (
                (status = 'cancelada') = (cancelada_em IS NOT NULL AND cancelada_por IS NOT NULL
                                          AND btrim(coalesce(motivo_do_cancelamento, '')) <> '')
            );"
    )
    .unprepared()
    .await?;
    Ok(())
}
