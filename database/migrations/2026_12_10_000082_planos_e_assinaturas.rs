use laravel::db::{self, AnyTransaction};

// Planos, exceções e assinaturas (H152, H153, D-107). Tudo é da plataforma: o papel de loja não lê
// nenhuma destas tabelas; `acesso::modulos` consulta pelo papel da plataforma. Os três planos e os
// preços são a proposta da pesquisa (D-103), a revisar pelo usuário na PU-029; mudam pela tela.
// Lojas que já existem entram em teste de 14 dias no Completo, como uma loja nova.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE planos (
             id bigserial PRIMARY KEY,
             nome varchar(60) NOT NULL UNIQUE,
             preco_centavos integer NOT NULL CHECK (preco_centavos >= 0),
             dias_de_teste integer NOT NULL DEFAULT 14 CHECK (dias_de_teste BETWEEN 0 AND 90),
             funcionalidades jsonb NOT NULL DEFAULT jsonb_build_array(),
             limites jsonb NOT NULL DEFAULT jsonb_build_object(),
             do_teste boolean NOT NULL DEFAULT false,
             ativo boolean NOT NULL DEFAULT true,
             created_at timestamptz NOT NULL DEFAULT now(),
             updated_at timestamptz NOT NULL DEFAULT now()
         );
         CREATE UNIQUE INDEX planos_um_do_teste ON planos (do_teste) WHERE do_teste;
         GRANT SELECT, INSERT, UPDATE ON planos TO lancheiro_app_plataforma;
         GRANT USAGE ON SEQUENCE planos_id_seq TO lancheiro_app_plataforma;

         INSERT INTO planos (nome, preco_centavos, funcionalidades, limites, do_teste) VALUES
             ('Balcão', 11900, jsonb_build_array('impressao', 'cardapio'),
                 jsonb_build_object('pessoas', 3), false),
             ('Delivery', 18900, jsonb_build_array('impressao', 'cardapio', 'delivery', 'whatsapp', 'pix', 'link'),
                 jsonb_build_object('pessoas', 6), false),
             ('Completo', 27900, jsonb_build_array('impressao', 'cardapio', 'delivery', 'whatsapp', 'pix', 'link',
                 'mesa', 'perfis_personalizados', 'cozinha_por_estacao'),
                 jsonb_build_object('pessoas', 20), true);

         CREATE TABLE funcionalidades_desligadas (
             chave varchar(40) PRIMARY KEY,
             motivo text NOT NULL,
             usuario_id bigint NOT NULL REFERENCES users (id),
             created_at timestamptz NOT NULL DEFAULT now()
         );
         GRANT SELECT, INSERT, DELETE ON funcionalidades_desligadas TO lancheiro_app_plataforma;

         CREATE TABLE excecoes_da_loja (
             id bigserial PRIMARY KEY,
             loja_id bigint NOT NULL REFERENCES lojas (id),
             chave varchar(40) NOT NULL,
             liga boolean,
             limite integer CHECK (limite >= 0),
             motivo text NOT NULL,
             usuario_id bigint NOT NULL REFERENCES users (id),
             valida_ate timestamptz NOT NULL,
             created_at timestamptz NOT NULL DEFAULT now(),
             CHECK ((liga IS NULL) <> (limite IS NULL))
         );
         CREATE INDEX excecoes_da_loja_vigentes ON excecoes_da_loja (loja_id, valida_ate);
         GRANT SELECT, INSERT ON excecoes_da_loja TO lancheiro_app_plataforma;
         GRANT USAGE ON SEQUENCE excecoes_da_loja_id_seq TO lancheiro_app_plataforma;

         CREATE TABLE assinaturas (
             loja_id bigint PRIMARY KEY REFERENCES lojas (id),
             plano_id bigint NOT NULL REFERENCES planos (id),
             estado varchar(12) NOT NULL DEFAULT 'teste'
                 CHECK (estado IN ('teste', 'ativa', 'em_atraso', 'restrita', 'suspensa', 'cancelada')),
             teste_ate timestamptz,
             vencimento date,
             em_atraso_desde date,
             id_externo varchar(80) UNIQUE,
             created_at timestamptz NOT NULL DEFAULT now(),
             updated_at timestamptz NOT NULL DEFAULT now()
         );
         GRANT SELECT, INSERT, UPDATE ON assinaturas TO lancheiro_app_plataforma;

         INSERT INTO assinaturas (loja_id, plano_id, teste_ate)
         SELECT l.id, p.id, now() + make_interval(days => p.dias_de_teste)
         FROM lojas l CROSS JOIN planos p WHERE p.do_teste;"
    )
    .unprepared()
    .await?;
    Ok(())
}
