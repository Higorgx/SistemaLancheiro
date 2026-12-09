use laravel::db::{self, AnyTransaction};

// Taxa de entrega (H67, RF-05 CA2, RN-06): a loja escolhe a regra ativa (fixa, por bairro ou por
// faixa de distância). A distância é em linha reta das coordenadas da loja até a localização que o
// cliente compartilha (D-61). Sem regra ativa, a loja não faz entrega.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
            ADD COLUMN regra_de_entrega varchar(10) CHECK (regra_de_entrega IN ('fixa', 'bairro', 'distancia')),
            ADD COLUMN taxa_fixa_centavos integer NOT NULL DEFAULT 0 CHECK (taxa_fixa_centavos >= 0),
            ADD COLUMN latitude numeric(9, 6) CHECK (latitude BETWEEN -90 AND 90),
            ADD COLUMN longitude numeric(9, 6) CHECK (longitude BETWEEN -180 AND 180),
            ADD COLUMN tempo_estimado_minutos integer NOT NULL DEFAULT 40
                CHECK (tempo_estimado_minutos BETWEEN 1 AND 300);

        CREATE TABLE taxas_por_bairro (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            bairro varchar(80) NOT NULL CHECK (btrim(bairro) <> ''),
            valor_centavos integer NOT NULL CHECK (valor_centavos >= 0),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        CREATE UNIQUE INDEX taxas_por_bairro_nome ON taxas_por_bairro (tenant_id, lower(btrim(bairro)));
        SELECT lancheiro_proteger_tabela_de_loja('taxas_por_bairro');

        CREATE TABLE faixas_de_distancia (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            ate_metros integer NOT NULL CHECK (ate_metros > 0),
            valor_centavos integer NOT NULL CHECK (valor_centavos >= 0),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, ate_metros)
        );
        SELECT lancheiro_proteger_tabela_de_loja('faixas_de_distancia');"
    )
    .unprepared()
    .await?;

    Ok(())
}
