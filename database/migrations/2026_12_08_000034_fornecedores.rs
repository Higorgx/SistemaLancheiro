use laravel::db::{self, AnyTransaction};

// Fornecedores da loja (H53, RF-12 CA2): nome, CPF ou CNPJ opcional (só dígitos) e contato.
// A compra da H54 aponta o fornecedor pela chave composta (D-47).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE fornecedores (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(120) NOT NULL CHECK (btrim(nome) <> ''),
            documento varchar(14) CHECK (documento ~ '^([0-9]{{11}}|[0-9]{{14}})$'),
            contato varchar(120) NOT NULL CHECK (btrim(contato) <> ''),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id)
        );
        CREATE UNIQUE INDEX fornecedores_nome_por_loja ON fornecedores (tenant_id, lower(nome));
        SELECT lancheiro_proteger_tabela_de_loja('fornecedores');"
    )
    .unprepared()
    .await?;
    Ok(())
}
