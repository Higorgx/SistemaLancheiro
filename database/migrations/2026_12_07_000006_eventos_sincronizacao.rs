use laravel::db::{self, AnyTransaction};

// Eventos enviados pelos aparelhos (RF-23, D-07, D-09). A chave inclui a loja: o UUID vem do
// aparelho, e um UUID repetido em outra loja não pode colidir com uma linha que ela não enxerga.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE eventos_sincronizacao (
            id uuid NOT NULL,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            usuario_id bigint NOT NULL REFERENCES users (id),
            aparelho varchar(80) NOT NULL,
            sequencia bigint NOT NULL,
            tipo varchar(60) NOT NULL,
            dados jsonb NOT NULL,
            criado_no_aparelho_em timestamptz NOT NULL,
            estado varchar(20) NOT NULL CHECK (estado IN ('confirmado', 'conflito', 'rejeitado')),
            motivo text,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            PRIMARY KEY (tenant_id, id)
        );
        CREATE INDEX eventos_sincronizacao_estado_index ON eventos_sincronizacao (tenant_id, estado);
        SELECT lancheiro_proteger_tabela_de_loja('eventos_sincronizacao');"
    )
    .unprepared()
    .await?;

    Ok(())
}
