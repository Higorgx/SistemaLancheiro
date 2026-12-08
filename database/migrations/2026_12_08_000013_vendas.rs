use laravel::db::{self, AnyTransaction};

// Venda do PDV (H33, RF-02, RF-23, D-07, D-09). A venda nasce no aparelho e chega pelo evento
// `venda_criada`; o servidor confere pelo catálogo da versão que o aparelho tinha, guardado em
// `catalogos_servidos` quando `/sync/catalogo` o entregou. Itens guardam nome, opções e preço
// congelados: mudar o catálogo depois não muda a venda.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE catalogos_servidos (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            versao bigint NOT NULL,
            dados jsonb NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, versao)
        );
        SELECT lancheiro_proteger_tabela_de_loja('catalogos_servidos');

        CREATE TABLE vendas (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            uuid uuid NOT NULL,
            numero varchar(20) NOT NULL,
            aparelho varchar(80) NOT NULL,
            usuario_id bigint NOT NULL REFERENCES users (id),
            catalogo_versao bigint NOT NULL,
            total_centavos bigint NOT NULL CHECK (total_centavos >= 0),
            criada_no_aparelho_em timestamptz NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, uuid),
            UNIQUE (tenant_id, id)
        );
        CREATE INDEX vendas_tenant_criada_index ON vendas (tenant_id, criada_no_aparelho_em);
        SELECT lancheiro_proteger_tabela_de_loja('vendas');

        CREATE TABLE itens_da_venda (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            venda_id bigint NOT NULL,
            produto_id bigint NOT NULL,
            nome varchar(120) NOT NULL,
            quantidade integer NOT NULL CHECK (quantidade BETWEEN 1 AND 99),
            preco_centavos bigint NOT NULL CHECK (preco_centavos >= 0),
            observacao varchar(140),
            opcoes jsonb NOT NULL DEFAULT '[]',
            inclui jsonb NOT NULL DEFAULT '[]',
            ordem integer NOT NULL DEFAULT 0,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, venda_id) REFERENCES vendas (tenant_id, id) ON DELETE CASCADE
        );
        CREATE INDEX itens_da_venda_venda_index ON itens_da_venda (tenant_id, venda_id);
        SELECT lancheiro_proteger_tabela_de_loja('itens_da_venda');"
    )
    .unprepared()
    .await?;

    Ok(())
}
