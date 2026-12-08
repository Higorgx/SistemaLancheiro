use laravel::db::{self, AnyTransaction};

// Lojas (plataforma, sem RLS por loja), perfis e vínculos usuário-loja (tabelas de loja).
// O papel de plataforma lê e grava lojas, usuários e vínculos, e nenhuma outra tabela de loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE lojas (
            id bigserial PRIMARY KEY,
            public_id uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            nome varchar(120) NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        GRANT SELECT, INSERT, UPDATE, DELETE ON lojas TO lancheiro_app_plataforma;
        GRANT USAGE, SELECT ON SEQUENCE lojas_id_seq TO lancheiro_app_plataforma;
        GRANT SELECT ON lojas TO lancheiro_app_loja;

        CREATE TABLE perfis (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(60) NOT NULL,
            chave varchar(30),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, nome),
            UNIQUE (tenant_id, chave),
            UNIQUE (tenant_id, id)
        );
        SELECT lancheiro_proteger_tabela_de_loja('perfis');

        CREATE TABLE vinculos_loja_usuario (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            usuario_id bigint NOT NULL REFERENCES users (id),
            perfil_id bigint NOT NULL,
            ativo boolean NOT NULL DEFAULT true,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, usuario_id),
            FOREIGN KEY (tenant_id, perfil_id) REFERENCES perfis (tenant_id, id)
        );
        CREATE INDEX vinculos_loja_usuario_usuario_id_index ON vinculos_loja_usuario (usuario_id);
        SELECT lancheiro_proteger_tabela_de_loja('vinculos_loja_usuario');
        CREATE POLICY plataforma ON vinculos_loja_usuario TO lancheiro_app_plataforma USING (true) WITH CHECK (true);
        GRANT SELECT, INSERT, UPDATE, DELETE ON vinculos_loja_usuario TO lancheiro_app_plataforma;
        GRANT USAGE, SELECT ON SEQUENCE vinculos_loja_usuario_id_seq TO lancheiro_app_plataforma;"
    )
    .unprepared()
    .await?;

    Ok(())
}
