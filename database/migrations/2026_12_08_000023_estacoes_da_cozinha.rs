use laravel::db::{self, AnyTransaction};

// Estações da cozinha e comanda separada por categoria (H43, RF-07). A separação começa desligada;
// a estação padrão recebe as categorias sem estação; estação sem impressora segura o documento na fila.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE estacoes (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(40) NOT NULL CHECK (btrim(nome) <> ''),
            impressora_id bigint,
            padrao boolean NOT NULL DEFAULT false,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            UNIQUE (tenant_id, nome),
            FOREIGN KEY (tenant_id, impressora_id) REFERENCES impressoras (tenant_id, id)
        );
        CREATE UNIQUE INDEX estacoes_uma_padrao ON estacoes (tenant_id) WHERE padrao;
        SELECT lancheiro_proteger_tabela_de_loja('estacoes');

        ALTER TABLE categorias ADD COLUMN estacao_id bigint,
            ADD FOREIGN KEY (tenant_id, estacao_id) REFERENCES estacoes (tenant_id, id);
        ALTER TABLE configuracoes_loja ADD COLUMN separar_por_estacao boolean NOT NULL DEFAULT false;
        ALTER TABLE vendas ADD COLUMN mesa_ou_comanda varchar(20);
        ALTER TABLE documentos_impressao ADD COLUMN estacao_id bigint,
            ADD FOREIGN KEY (tenant_id, estacao_id) REFERENCES estacoes (tenant_id, id);"
    )
    .unprepared()
    .await?;

    Ok(())
}
