use laravel::db::{self, AnyTransaction};

// Chave Pix da loja (H100, RF-10 CA5, RN-15, RN-16, D-23): uma por loja, com o modo de Pix escolhido.
// Alterar é ação sensível: a auditoria guarda o valor anterior e o novo, já mascarados.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "CREATE TABLE chaves_pix (
            id bigserial PRIMARY KEY,
            tenant_id bigint NOT NULL REFERENCES lojas (id),
            modo varchar(12) NOT NULL CHECK (modo IN ('chave', 'automatico')),
            tipo varchar(10) CHECK (tipo IN ('cpf', 'cnpj', 'email', 'telefone', 'aleatoria')),
            chave varchar(77),
            recebedor varchar(25),
            cidade varchar(15),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (tenant_id),
            CHECK (modo <> 'chave' OR (tipo IS NOT NULL AND chave IS NOT NULL AND recebedor IS NOT NULL
                AND cidade IS NOT NULL))
        );
        SELECT lancheiro_proteger_tabela_de_loja('chaves_pix');

        ALTER TABLE auditorias
            ADD COLUMN valor_anterior text,
            ADD COLUMN valor_novo text;"
    )
    .unprepared()
    .await?;

    Ok(())
}
