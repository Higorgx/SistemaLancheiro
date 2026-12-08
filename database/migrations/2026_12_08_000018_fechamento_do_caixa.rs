use laravel::db::{self, AnyTransaction};

// Fechamento do caixa (H39, RF-09 CA4 e CA5, RNF-08, UC-03): para cada forma de pagamento, o valor
// registrado pelo sistema, o conferido pelo operador e a diferença (positiva: sobra; negativa: falta).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE caixas
            ADD COLUMN fechado_por bigint REFERENCES users (id),
            ADD COLUMN justificativa varchar(280);

        CREATE TABLE conferencias_do_caixa (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            caixa_id bigint NOT NULL,
            forma varchar(10) NOT NULL CHECK (forma IN ('dinheiro', 'cartao')),
            registrado_centavos bigint NOT NULL,
            conferido_centavos bigint NOT NULL CHECK (conferido_centavos >= 0),
            diferenca_centavos bigint NOT NULL CHECK (diferenca_centavos = conferido_centavos - registrado_centavos),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, caixa_id) REFERENCES caixas (tenant_id, id),
            UNIQUE (tenant_id, caixa_id, forma)
        );
        SELECT lancheiro_proteger_tabela_de_loja('conferencias_do_caixa');"
    )
    .unprepared()
    .await?;

    Ok(())
}
