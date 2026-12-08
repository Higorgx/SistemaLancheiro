use laravel::db::{self, AnyTransaction};

// Grupos de opções do produto e as opções de cada grupo (H28, RF-03, RN-05). Mínimo maior que
// zero torna o grupo obrigatório; opção de preço zero é adicional grátis. Chaves compostas mantêm
// grupo e opção na loja do produto.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE grupos_de_opcoes (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            produto_id bigint NOT NULL,
            nome varchar(60) NOT NULL,
            minimo smallint NOT NULL CHECK (minimo >= 0),
            maximo smallint NOT NULL CHECK (maximo >= 1),
            ordem integer NOT NULL DEFAULT 0,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            UNIQUE (tenant_id, produto_id, nome),
            FOREIGN KEY (tenant_id, produto_id) REFERENCES produtos (tenant_id, id) ON DELETE CASCADE
        );
        SELECT lancheiro_proteger_tabela_de_loja('grupos_de_opcoes');

        CREATE TABLE opcoes (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            grupo_id bigint NOT NULL,
            nome varchar(60) NOT NULL,
            preco_centavos bigint NOT NULL DEFAULT 0 CHECK (preco_centavos >= 0),
            ordem integer NOT NULL DEFAULT 0,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, grupo_id) REFERENCES grupos_de_opcoes (tenant_id, id) ON DELETE CASCADE
        );
        CREATE INDEX opcoes_grupo ON opcoes (tenant_id, grupo_id);
        SELECT lancheiro_proteger_tabela_de_loja('opcoes');"
    )
    .unprepared()
    .await?;

    Ok(())
}
