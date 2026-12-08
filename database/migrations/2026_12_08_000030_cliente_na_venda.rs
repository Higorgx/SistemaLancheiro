use laravel::db::{self, AnyTransaction};

// Cliente vinculado à venda (H49, RF-25 CA4): opcional, sempre da mesma loja da venda (chave
// composta). Fiado fica fora do MVP (RN-10): a venda só guarda quem comprou.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE vendas ADD COLUMN cliente_id bigint;
        ALTER TABLE vendas ADD CONSTRAINT vendas_cliente_da_loja_fkey
            FOREIGN KEY (tenant_id, cliente_id) REFERENCES clientes (tenant_id, id);
        CREATE INDEX vendas_por_cliente ON vendas (tenant_id, cliente_id) WHERE cliente_id IS NOT NULL;"
    )
    .unprepared()
    .await?;

    Ok(())
}
