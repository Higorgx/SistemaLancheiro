use laravel::db::{self, AnyTransaction};

// Mesa opcional (H70 a H73, RF-16): mesas da loja e comandas abertas nelas, da mesa ou de uma pessoa
// identificada. Cada lançamento do garçom é uma venda ligada à comanda: cozinha, estoque e
// impressão seguem iguais à venda do balcão. Mesa com comanda aberta está ocupada.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE mesas (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(20) NOT NULL CHECK (btrim(nome) <> ''),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id)
        );
        CREATE UNIQUE INDEX mesas_nome ON mesas (tenant_id, lower(btrim(nome)));
        SELECT lancheiro_proteger_tabela_de_loja('mesas');

        CREATE TABLE comandas (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            mesa_id bigint NOT NULL,
            pessoa varchar(40) CHECK (btrim(pessoa) <> ''),
            aberta_por bigint NOT NULL REFERENCES users (id),
            fechada_em timestamptz,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, mesa_id) REFERENCES mesas (tenant_id, id)
        );
        -- Uma comanda da mesa aberta por vez: mesa ocupada não abre de novo (H70 CA2).
        CREATE UNIQUE INDEX comandas_da_mesa_aberta ON comandas (tenant_id, mesa_id)
            WHERE fechada_em IS NULL AND pessoa IS NULL;
        SELECT lancheiro_proteger_tabela_de_loja('comandas');

        ALTER TABLE vendas
            ADD COLUMN comanda_id bigint,
            ADD FOREIGN KEY (tenant_id, comanda_id) REFERENCES comandas (tenant_id, id),
            DROP CONSTRAINT vendas_canal_check;
        ALTER TABLE vendas ADD CONSTRAINT vendas_canal_check CHECK (canal IN ('balcao', 'cardapio', 'delivery', 'mesa'));"
    )
    .unprepared()
    .await?;

    Ok(())
}
