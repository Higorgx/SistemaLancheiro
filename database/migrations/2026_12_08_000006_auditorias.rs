use laravel::db::{self, AnyTransaction};

// Auditoria de ação sensível autorizada na hora (H24, RN-03, RNF-04): ação, quem pediu, quem
// autorizou, motivo e quando. Só autorização aceita vira linha.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE auditorias (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            acao varchar(30) NOT NULL,
            usuario_id bigint NOT NULL REFERENCES users (id),
            autorizador_id bigint NOT NULL REFERENCES users (id),
            motivo text NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        SELECT lancheiro_proteger_tabela_de_loja('auditorias');"
    )
    .unprepared()
    .await?;

    Ok(())
}
