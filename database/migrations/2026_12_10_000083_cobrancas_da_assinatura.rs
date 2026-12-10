use laravel::db::{self, AnyTransaction};

// Cobranças da mensalidade e eventos do provedor (H153, D-108). Só a plataforma lê e escreve. O
// evento entra com o id do provedor como chave: repetir a entrega não faz nada duas vezes.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE cobrancas_da_assinatura (
             id bigserial PRIMARY KEY,
             loja_id bigint NOT NULL REFERENCES assinaturas (loja_id),
             id_externo varchar(80) UNIQUE,
             valor_centavos integer NOT NULL CHECK (valor_centavos >= 0),
             vencimento date NOT NULL,
             estado varchar(12) NOT NULL
                 CHECK (estado IN ('pendente', 'paga', 'vencida', 'estornada', 'cancelada')),
             pago_em timestamptz,
             manual boolean NOT NULL DEFAULT false,
             created_at timestamptz NOT NULL DEFAULT now(),
             updated_at timestamptz NOT NULL DEFAULT now()
         );
         CREATE INDEX cobrancas_da_assinatura_loja ON cobrancas_da_assinatura (loja_id, vencimento DESC);
         GRANT SELECT, INSERT, UPDATE ON cobrancas_da_assinatura TO lancheiro_app_plataforma;
         GRANT USAGE ON SEQUENCE cobrancas_da_assinatura_id_seq TO lancheiro_app_plataforma;

         CREATE TABLE eventos_de_cobranca (
             id_evento varchar(120) PRIMARY KEY,
             tipo varchar(60) NOT NULL,
             corpo jsonb NOT NULL,
             recebido_em timestamptz NOT NULL DEFAULT now(),
             erro text
         );
         GRANT SELECT, INSERT, UPDATE ON eventos_de_cobranca TO lancheiro_app_plataforma;

         -- O e-mail do dono vai para o provedor de cobrança: a plataforma acha o perfil de proprietário.
         GRANT SELECT (chave) ON perfis TO lancheiro_app_plataforma;"
    )
    .unprepared()
    .await?;
    Ok(())
}
