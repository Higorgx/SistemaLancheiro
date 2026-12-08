use laravel::db::{self, AnyTransaction};

// Sessão de caixa (H36, RF-09, UC-02, arquitetura seção 8): pertence a um único aparelho e abre só
// com conexão. O índice parcial garante um caixa aberto por aparelho na loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE caixas (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            usuario_id bigint NOT NULL REFERENCES users (id),
            aparelho varchar(80) NOT NULL,
            valor_inicial_centavos bigint NOT NULL CHECK (valor_inicial_centavos >= 0),
            aberto_em timestamptz NOT NULL,
            fechado_em timestamptz,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id)
        );
        CREATE UNIQUE INDEX caixas_um_aberto_por_aparelho ON caixas (tenant_id, aparelho) WHERE fechado_em IS NULL;
        SELECT lancheiro_proteger_tabela_de_loja('caixas');"
    )
    .unprepared()
    .await?;

    Ok(())
}
