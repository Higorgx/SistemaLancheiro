use laravel::db::{self, AnyTransaction};

// Endereços do cliente (H48, RF-25 CA3): vários por cliente, sempre da mesma loja do cliente (chave
// composta). Referência é opcional (D-43).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE enderecos_de_cliente (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            cliente_id bigint NOT NULL,
            logradouro varchar(160) NOT NULL CHECK (btrim(logradouro) <> ''),
            numero varchar(20) NOT NULL CHECK (btrim(numero) <> ''),
            bairro varchar(80) NOT NULL CHECK (btrim(bairro) <> ''),
            cidade varchar(80) NOT NULL CHECK (btrim(cidade) <> ''),
            referencia varchar(160),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, cliente_id) REFERENCES clientes (tenant_id, id) ON DELETE CASCADE
        );
        CREATE INDEX enderecos_por_cliente ON enderecos_de_cliente (tenant_id, cliente_id);
        SELECT lancheiro_proteger_tabela_de_loja('enderecos_de_cliente');"
    )
    .unprepared()
    .await?;

    Ok(())
}
