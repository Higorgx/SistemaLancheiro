use laravel::db::{self, AnyTransaction};

// Equipe da plataforma (H150, D-103): cada administrador ganha um papel (dono da plataforma,
// financeiro ou suporte) e pode ser desativado sem perder o histórico. A auditoria da plataforma
// só aceita INSERT e SELECT do papel da aplicação: nenhum erro no código consegue editar ou apagar.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE administradores_da_plataforma
             ADD COLUMN papel varchar(12) NOT NULL DEFAULT 'dono'
                 CHECK (papel IN ('dono', 'financeiro', 'suporte')),
             ADD COLUMN ativo boolean NOT NULL DEFAULT true,
             ADD COLUMN convidado_por bigint REFERENCES users (id);
         GRANT UPDATE (papel, ativo) ON administradores_da_plataforma TO lancheiro_app_plataforma;

         CREATE TABLE auditoria_da_plataforma (
             id bigserial PRIMARY KEY,
             usuario_id bigint NOT NULL REFERENCES users (id),
             acao varchar(40) NOT NULL,
             loja_id bigint REFERENCES lojas (id),
             motivo text NOT NULL,
             detalhes jsonb NOT NULL DEFAULT jsonb_build_object(),
             created_at timestamptz NOT NULL DEFAULT now()
         );
         CREATE INDEX auditoria_da_plataforma_loja ON auditoria_da_plataforma (loja_id, created_at DESC);
         GRANT SELECT, INSERT ON auditoria_da_plataforma TO lancheiro_app_plataforma;
         GRANT USAGE ON SEQUENCE auditoria_da_plataforma_id_seq TO lancheiro_app_plataforma;"
    )
    .unprepared()
    .await?;
    Ok(())
}
