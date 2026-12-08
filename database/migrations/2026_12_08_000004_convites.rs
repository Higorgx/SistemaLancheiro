use laravel::db::{self, AnyTransaction};

// Convite de pessoa para a loja (H20, RF-19). Só o hash do token fica no banco; o link leva o
// `public_id` da loja, que acha a loja sem ler convites de outra.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE convites (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            email varchar(255) NOT NULL,
            perfil_id bigint NOT NULL,
            token_hash char(64) NOT NULL UNIQUE,
            expira_em timestamptz NOT NULL,
            aceito_em timestamptz,
            convidado_por bigint NOT NULL REFERENCES users (id),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, perfil_id) REFERENCES perfis (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('convites');"
    )
    .unprepared()
    .await?;

    Ok(())
}
