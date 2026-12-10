use laravel::db::{self, AnyTransaction};

// Conta do cliente no cardápio (D-124): celular e CPF, e-mail quando o WhatsApp da loja está fora.
// O celular é confirmado pelo código: o cliente manda pelo WhatsApp para a loja, ou recebe por
// e-mail. O endereço do cliente ganha o CEP.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE clientes ADD COLUMN email varchar(160);
         ALTER TABLE enderecos_de_cliente ADD COLUMN cep varchar(8) CHECK (cep ~ '^[0-9]{{8}}$');
         CREATE TABLE acessos_do_cardapio (
             id bigserial PRIMARY KEY,
             tenant_id bigint NOT NULL REFERENCES lojas (id),
             token uuid NOT NULL DEFAULT gen_random_uuid() UNIQUE,
             telefone varchar(11) NOT NULL,
             codigo char(6) NOT NULL,
             cliente_id bigint,
             cadastro jsonb,
             pelo varchar(10) NOT NULL CHECK (pelo IN ('whatsapp', 'email')),
             tentativas smallint NOT NULL DEFAULT 0,
             confirmado_em timestamptz,
             valido_ate timestamptz NOT NULL,
             created_at timestamptz NOT NULL DEFAULT now(),
             updated_at timestamptz NOT NULL DEFAULT now(),
             CHECK ((cliente_id IS NULL) <> (cadastro IS NULL)),
             FOREIGN KEY (tenant_id, cliente_id) REFERENCES clientes (tenant_id, id) ON DELETE CASCADE
         );
         CREATE INDEX acessos_do_cardapio_telefone ON acessos_do_cardapio (tenant_id, telefone, valido_ate);
         SELECT lancheiro_proteger_tabela_de_loja('acessos_do_cardapio');"
    )
    .unprepared()
    .await?;
    Ok(())
}
