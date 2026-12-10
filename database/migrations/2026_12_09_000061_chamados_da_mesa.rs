use laravel::db::{self, AnyTransaction};

// Chamar o garçom e pedir a conta pelo QR da mesa (H122): um chamado aberto por mesa, até alguém
// marcar como atendido.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE chamados_da_mesa (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            mesa_id bigint NOT NULL,
            tipo varchar(10) NOT NULL CHECK (tipo IN ('garcom', 'conta')),
            atendido_em timestamptz,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            FOREIGN KEY (tenant_id, mesa_id) REFERENCES mesas (tenant_id, id)
        );
        CREATE UNIQUE INDEX chamados_da_mesa_um_aberto ON chamados_da_mesa (tenant_id, mesa_id)
            WHERE atendido_em IS NULL;
        SELECT lancheiro_proteger_tabela_de_loja('chamados_da_mesa');"
    )
    .unprepared()
    .await?;
    Ok(())
}
