use laravel::db::{self, AnyTransaction};

// Delivery próprio (H68, RF-05): entregadores da loja e, na venda, entrega ou retirada, endereço,
// taxa, estimativa, entregador e status. Venda de balcão fica sem tipo de entrega.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE entregadores (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(80) NOT NULL CHECK (btrim(nome) <> ''),
            telefone varchar(20),
            ativo boolean NOT NULL DEFAULT true,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('entregadores');

        ALTER TABLE vendas
            ADD COLUMN tipo_de_entrega varchar(10) CHECK (tipo_de_entrega IN ('entrega', 'retirada')),
            ADD COLUMN entrega jsonb,
            ADD COLUMN taxa_entrega_centavos integer NOT NULL DEFAULT 0 CHECK (taxa_entrega_centavos >= 0),
            ADD COLUMN estimativa_minutos integer,
            ADD COLUMN entregador_id bigint,
            ADD COLUMN status_entrega varchar(20) CHECK (status_entrega IN
                ('recebido', 'em_preparo', 'saiu_para_entrega', 'entregue', 'retirado')),
            ADD FOREIGN KEY (tenant_id, entregador_id) REFERENCES entregadores (tenant_id, id),
            ADD CHECK ((tipo_de_entrega IS NULL) = (status_entrega IS NULL)),
            ADD CHECK (tipo_de_entrega IS DISTINCT FROM 'entrega' OR entrega IS NOT NULL),
            ADD CHECK (tipo_de_entrega = 'entrega' OR entregador_id IS NULL);
        ALTER TABLE vendas DROP CONSTRAINT vendas_canal_check;
        ALTER TABLE vendas ADD CHECK (canal IN ('balcao', 'cardapio', 'delivery'));"
    )
    .unprepared()
    .await?;

    Ok(())
}
