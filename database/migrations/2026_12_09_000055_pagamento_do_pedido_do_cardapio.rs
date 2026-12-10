use laravel::db::{self, AnyTransaction};

// Como o cliente do cardápio disse que vai pagar: Pix pela chave da loja, dinheiro (com troco
// para quanto) ou cartão na maquininha. É só a intenção; o pagamento de verdade continua em
// `pagamentos`, registrado por quem recebe.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas
             ADD COLUMN pagamento_previsto varchar(10)
                 CHECK (pagamento_previsto IN ('pix_chave', 'dinheiro', 'cartao')),
             ADD COLUMN troco_para_centavos bigint CHECK (troco_para_centavos > 0),
             ADD CONSTRAINT vendas_troco_so_no_dinheiro
                 CHECK (troco_para_centavos IS NULL OR pagamento_previsto = 'dinheiro');"
    )
    .unprepared()
    .await?;
    Ok(())
}
