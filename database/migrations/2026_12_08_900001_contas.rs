use laravel::db::{self, AnyTransaction};

// Contas a pagar e a receber (H84, RF-20 CA1): tipo, origem, valor, vencimento e status. Parcelas
// lançadas juntas viram uma conta por vencimento, ligadas pelo `grupo` (D-90). Os status além de
// `aberta` entram com a baixa e o cancelamento (H85).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE contas (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            tipo varchar(7) NOT NULL CHECK (tipo IN ('pagar', 'receber')),
            origem varchar(120) NOT NULL CHECK (btrim(origem) <> ''),
            valor_centavos bigint NOT NULL CHECK (valor_centavos > 0),
            vencimento date NOT NULL,
            status varchar(9) NOT NULL DEFAULT 'aberta'
                CHECK (status IN ('aberta', 'parcial', 'quitada', 'cancelada')),
            grupo uuid NOT NULL,
            parcela smallint NOT NULL,
            parcelas smallint NOT NULL,
            usuario_id bigint NOT NULL REFERENCES users (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CHECK (parcelas BETWEEN 1 AND 60 AND parcela BETWEEN 1 AND parcelas),
            UNIQUE (tenant_id, id),
            UNIQUE (tenant_id, grupo, parcela)
        );
        CREATE INDEX contas_por_vencimento ON contas (tenant_id, vencimento);
        SELECT lancheiro_proteger_tabela_de_loja('contas');"
    )
    .unprepared()
    .await?;
    Ok(())
}
