use laravel::db::{self, AnyTransaction};

// Cadastro de cliente (H47, RF-25 CA1 e CA2): nome e telefone obrigatórios, CPF ou CNPJ opcional.
// O servidor guarda só os dígitos; a validação dos dígitos verificadores fica em `src/clientes.rs`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE clientes (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(120) NOT NULL CHECK (btrim(nome) <> ''),
            telefone varchar(11) NOT NULL CHECK (telefone ~ '^[1-9][1-9][0-9]{{8,9}}$'),
            documento varchar(14) CHECK (documento ~ '^([0-9]{{11}}|[0-9]{{14}})$'),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id)
        );
        CREATE INDEX clientes_por_nome ON clientes (tenant_id, nome);
        SELECT lancheiro_proteger_tabela_de_loja('clientes');"
    )
    .unprepared()
    .await?;

    Ok(())
}
