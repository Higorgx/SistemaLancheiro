use laravel::db::{self, AnyTransaction};

// Documentos ativos por ponto (H42, RF-06 CA2, RF-18 CA1 e CA2). Linha presente: o documento é
// gerado no ponto dele; sem linha, não é gerado.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE documentos_ativos (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            documento varchar(20) NOT NULL CHECK (documento IN (
                'cupom_fiscal', 'pagamento', 'fechamento', 'sangria', 'suprimento',
                'ficha', 'retirada', 'pre_conta')),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, documento)
        );
        SELECT lancheiro_proteger_tabela_de_loja('documentos_ativos');"
    )
    .unprepared()
    .await?;

    Ok(())
}
