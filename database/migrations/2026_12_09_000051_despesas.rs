use laravel::db::{self, AnyTransaction};

// Despesas da loja (H86, RF-20 CA4): categoria, valor e data. Entram no fluxo de caixa junto com
// os recebimentos das vendas e as baixas das contas.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE despesas (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            categoria varchar(40) NOT NULL CHECK (btrim(categoria) <> ''),
            descricao varchar(120),
            valor_centavos bigint NOT NULL CHECK (valor_centavos > 0),
            data date NOT NULL,
            usuario_id bigint NOT NULL REFERENCES users (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id)
        );
        CREATE INDEX despesas_por_data ON despesas (tenant_id, data);
        SELECT lancheiro_proteger_tabela_de_loja('despesas');"
    )
    .unprepared()
    .await?;
    Ok(())
}
