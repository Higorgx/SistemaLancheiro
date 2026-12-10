use laravel::db::{self, AnyTransaction};

// Sessão de suporte auditada (H155, D-111): a pessoa da equipe vê a loja como ela mesma, só
// leitura, por 30 minutos, com motivo. Só o papel da plataforma lê e grava; o papel de loja não vê
// esta tabela (o registro para o dono vai para `auditorias`).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE sessoes_de_suporte (
             id bigserial PRIMARY KEY,
             usuario_id bigint NOT NULL REFERENCES users (id),
             loja_id bigint NOT NULL REFERENCES lojas (id),
             motivo text NOT NULL,
             chamado varchar(40),
             inicio timestamptz NOT NULL DEFAULT now(),
             ate timestamptz NOT NULL,
             encerrada_em timestamptz,
             CHECK (ate <= inicio + interval '30 minutes')
         );
         CREATE INDEX sessoes_de_suporte_loja ON sessoes_de_suporte (loja_id, inicio DESC);
         GRANT SELECT, INSERT, UPDATE (encerrada_em) ON sessoes_de_suporte TO lancheiro_app_plataforma;
         GRANT USAGE ON SEQUENCE sessoes_de_suporte_id_seq TO lancheiro_app_plataforma;"
    )
    .unprepared()
    .await?;
    Ok(())
}
