use laravel::db::{self, AnyTransaction};

// Fila de impressão (RF-06, RF-18, RNF-06, INT-05) e agentes locais pareados com a loja (D-08, D-12).
// O token do agente é "{loja}.{agente}.{segredo}"; o servidor guarda só o SHA-256 do segredo.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE agentes_impressao (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(80) NOT NULL,
            segredo_hash char(64) NOT NULL,
            ultimo_contato_em timestamptz,
            revogado_em timestamptz,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        SELECT lancheiro_proteger_tabela_de_loja('agentes_impressao');

        CREATE TABLE documentos_impressao (
            id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            tipo varchar(30) NOT NULL,
            conteudo text NOT NULL,
            estado varchar(20) NOT NULL DEFAULT 'pendente'
                CHECK (estado IN ('pendente', 'impresso', 'falha')),
            tentativas integer NOT NULL DEFAULT 0,
            ultimo_erro text,
            impresso_em timestamptz,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        CREATE INDEX documentos_impressao_fila_index ON documentos_impressao (tenant_id, estado, created_at);
        SELECT lancheiro_proteger_tabela_de_loja('documentos_impressao');"
    )
    .unprepared()
    .await?;

    Ok(())
}
