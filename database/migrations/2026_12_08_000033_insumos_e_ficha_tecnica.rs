use laravel::db::{self, AnyTransaction};

// Insumos e ficha técnica (H52, RF-13, RF-12). Quantidades em NUMERIC(12,3) (plano F8: risco das
// quantidades). Saldo e custo médio nascem zerados e só mudam por movimento: compra (H54), baixa
// (H55), perda, ajuste e inventário (H56, H57), sempre rastreados (D-46).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE insumos (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(120) NOT NULL CHECK (btrim(nome) <> ''),
            unidade varchar(2) NOT NULL CHECK (unidade IN ('un', 'kg', 'g', 'l', 'ml')),
            custo_medio_centavos numeric(14, 4) NOT NULL DEFAULT 0 CHECK (custo_medio_centavos >= 0),
            saldo numeric(12, 3) NOT NULL DEFAULT 0,
            minimo numeric(12, 3) NOT NULL DEFAULT 0 CHECK (minimo >= 0),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id)
        );
        CREATE UNIQUE INDEX insumos_nome_por_loja ON insumos (tenant_id, lower(nome));
        SELECT lancheiro_proteger_tabela_de_loja('insumos');

        CREATE TABLE itens_da_ficha (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            produto_id bigint,
            opcao_id bigint,
            insumo_id bigint NOT NULL,
            quantidade numeric(12, 3) NOT NULL CHECK (quantidade > 0),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            CHECK ((produto_id IS NULL) <> (opcao_id IS NULL)),
            FOREIGN KEY (tenant_id, produto_id) REFERENCES produtos (tenant_id, id) ON DELETE CASCADE,
            FOREIGN KEY (tenant_id, opcao_id) REFERENCES opcoes (tenant_id, id) ON DELETE CASCADE,
            FOREIGN KEY (tenant_id, insumo_id) REFERENCES insumos (tenant_id, id)
        );
        CREATE UNIQUE INDEX itens_da_ficha_do_produto ON itens_da_ficha (tenant_id, produto_id, insumo_id)
            WHERE produto_id IS NOT NULL;
        CREATE UNIQUE INDEX itens_da_ficha_da_opcao ON itens_da_ficha (tenant_id, opcao_id, insumo_id)
            WHERE opcao_id IS NOT NULL;
        SELECT lancheiro_proteger_tabela_de_loja('itens_da_ficha');"
    )
    .unprepared()
    .await?;

    Ok(())
}
