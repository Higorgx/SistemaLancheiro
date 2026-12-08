use laravel::db::{self, AnyTransaction};

// Sangria e suprimento (H37, RF-09 CA2 e CA3, RF-23 CA3). Chegam pela fila do aparelho
// (`movimento_caixa`); o UUID do evento não se repete na loja, então o reenvio não duplica.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE movimentos_do_caixa (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            caixa_id bigint NOT NULL,
            evento_id uuid NOT NULL,
            tipo varchar(10) NOT NULL CHECK (tipo IN ('sangria', 'suprimento')),
            valor_centavos bigint NOT NULL CHECK (valor_centavos > 0),
            motivo varchar(140) NOT NULL CHECK (btrim(motivo) <> ''),
            usuario_id bigint NOT NULL REFERENCES users (id),
            feito_no_aparelho_em timestamptz NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, caixa_id) REFERENCES caixas (tenant_id, id),
            UNIQUE (tenant_id, evento_id)
        );
        CREATE INDEX movimentos_do_caixa_caixa_index ON movimentos_do_caixa (tenant_id, caixa_id);
        SELECT lancheiro_proteger_tabela_de_loja('movimentos_do_caixa');"
    )
    .unprepared()
    .await?;

    Ok(())
}
