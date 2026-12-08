use laravel::db::{self, AnyTransaction};

// Impressoras térmicas e pontos de impressão (H41, RF-06 CA1 e CA3, RN-14). Cada ponto (caixa, balcão,
// cozinha) usa no máximo uma impressora da loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE impressoras (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            nome varchar(60) NOT NULL CHECK (btrim(nome) <> ''),
            conexao varchar(4) NOT NULL CHECK (conexao IN ('usb', 'rede')),
            endereco varchar(120) NOT NULL CHECK (btrim(endereco) <> ''),
            largura_mm smallint NOT NULL CHECK (largura_mm IN (58, 80)),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id, id),
            UNIQUE (tenant_id, nome)
        );
        SELECT lancheiro_proteger_tabela_de_loja('impressoras');

        CREATE TABLE pontos_de_impressao (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            ponto varchar(7) NOT NULL CHECK (ponto IN ('caixa', 'balcao', 'cozinha')),
            impressora_id bigint NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            FOREIGN KEY (tenant_id, impressora_id) REFERENCES impressoras (tenant_id, id),
            UNIQUE (tenant_id, ponto)
        );
        SELECT lancheiro_proteger_tabela_de_loja('pontos_de_impressao');"
    )
    .unprepared()
    .await?;

    Ok(())
}
