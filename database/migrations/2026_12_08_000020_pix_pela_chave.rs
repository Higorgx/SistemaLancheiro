use laravel::db::{self, AnyTransaction};

// Pix pela chave no recebimento e no fechamento (H102, RF-10 CA8 a CA10). A parte em Pix só conta
// como paga quando alguém confirma que caiu, com quem e quando; no fechamento é forma própria,
// separada do Pix automático do RF-11.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE pagamentos
            DROP CONSTRAINT pagamentos_forma_check,
            ADD CONSTRAINT pagamentos_forma_check CHECK (forma IN ('dinheiro', 'cartao', 'pix_chave')),
            ADD COLUMN pix_confirmado_em timestamptz,
            ADD COLUMN pix_confirmado_por bigint REFERENCES users (id),
            ADD CONSTRAINT pagamentos_confirmacao_so_no_pix CHECK (forma = 'pix_chave' OR pix_confirmado_em IS NULL),
            ADD CONSTRAINT pagamentos_confirmacao_completa
                CHECK ((pix_confirmado_em IS NULL) = (pix_confirmado_por IS NULL));

        ALTER TABLE conferencias_do_caixa
            DROP CONSTRAINT conferencias_do_caixa_forma_check,
            ADD CONSTRAINT conferencias_do_caixa_forma_check CHECK (forma IN ('dinheiro', 'cartao', 'pix_chave'));"
    )
    .unprepared()
    .await?;

    Ok(())
}
