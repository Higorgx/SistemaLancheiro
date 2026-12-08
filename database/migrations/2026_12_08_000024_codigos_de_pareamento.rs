use laravel::db::{self, AnyTransaction};

// Pareamento do agente de impressão (H44, RF-06, D-08): código de uso único, válido por pouco tempo,
// guardado só como hash; o agente troca o código por um token.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE codigos_de_pareamento (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(80) NOT NULL CHECK (btrim(nome) <> ''),
            codigo_hash char(64) NOT NULL,
            criado_por bigint NOT NULL REFERENCES users (id),
            expira_em timestamptz NOT NULL,
            usado_em timestamptz,
            agente_id bigint REFERENCES agentes_impressao (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, codigo_hash)
        );
        SELECT lancheiro_proteger_tabela_de_loja('codigos_de_pareamento');"
    )
    .unprepared()
    .await?;

    Ok(())
}
