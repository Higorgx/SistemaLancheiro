use laravel::db::{self, AnyTransaction};

// Configuração da loja (RF-01) e cadastro por autoatendimento numa transação só (H16, D-26).
// O cadastro roda com o papel de plataforma, que ganha só INSERT, sem leitura, em perfis e
// configuracoes_loja: cria a loja inteira e continua sem enxergar dados de loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE configuracoes_loja (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL UNIQUE REFERENCES lojas (id),
            modelo varchar(30) NOT NULL
                CHECK (modelo IN ('so_delivery', 'balcao_mesas', 'hamburgueria_completa')),
            modulos jsonb NOT NULL,
            telefone varchar(20),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        SELECT lancheiro_proteger_tabela_de_loja('configuracoes_loja');

        GRANT INSERT ON perfis, configuracoes_loja TO lancheiro_app_plataforma;
        GRANT USAGE ON SEQUENCE perfis_id_seq, configuracoes_loja_id_seq TO lancheiro_app_plataforma;
        CREATE POLICY plataforma_cria ON perfis FOR INSERT TO lancheiro_app_plataforma WITH CHECK (true);
        CREATE POLICY plataforma_cria ON configuracoes_loja FOR INSERT TO lancheiro_app_plataforma
            WITH CHECK (true);"
    )
    .unprepared()
    .await?;

    Ok(())
}
