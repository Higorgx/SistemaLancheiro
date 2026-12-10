use laravel::db::{self, AnyTransaction};

// Retrato de uso das lojas (H151, D-106): um trabalho agendado entra em cada loja pelo papel de
// loja, conta só números e grava aqui pelo papel da plataforma. Nada de cliente, item ou preço.
// O papel de loja não lê esta tabela. A plataforma passa a ler o nome dos perfis, para a ficha da
// loja mostrar quem trabalha nela e com qual perfil.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE uso_das_lojas (
             loja_id bigint NOT NULL REFERENCES lojas (id),
             dia date NOT NULL,
             pedidos integer NOT NULL DEFAULT 0,
             por_canal jsonb NOT NULL DEFAULT jsonb_build_object(),
             ultimo_pedido_em timestamptz,
             impressoes_com_falha integer NOT NULL DEFAULT 0,
             whatsapp_conectado boolean NOT NULL DEFAULT false,
             pix_configurado boolean NOT NULL DEFAULT false,
             cidade varchar(80),
             atualizado_em timestamptz NOT NULL DEFAULT now(),
             PRIMARY KEY (loja_id, dia)
         );
         GRANT SELECT, INSERT, UPDATE ON uso_das_lojas TO lancheiro_app_plataforma;

         GRANT SELECT (id, tenant_id, nome) ON perfis TO lancheiro_app_plataforma;
         CREATE POLICY plataforma_le ON perfis FOR SELECT TO lancheiro_app_plataforma USING (true);"
    )
    .unprepared()
    .await?;
    Ok(())
}
