use laravel::db::{self, AnyTransaction};

// Conta a pagar ligada ao fornecedor (H148, D-90): o texto livre fica para o que não é fornecedor
// (aluguel, luz). As contas de compra a prazo já existentes ganham o fornecedor da compra. A RLS
// forçada esconde as linhas até do dono das tabelas, então ela sai só durante o preenchimento.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE contas ADD COLUMN fornecedor_id bigint,
             ADD FOREIGN KEY (tenant_id, fornecedor_id) REFERENCES fornecedores (tenant_id, id);
         CREATE INDEX contas_por_fornecedor ON contas (tenant_id, fornecedor_id) WHERE fornecedor_id IS NOT NULL;
         ALTER TABLE contas NO FORCE ROW LEVEL SECURITY;
         ALTER TABLE compras NO FORCE ROW LEVEL SECURITY;
         UPDATE contas c SET fornecedor_id = co.fornecedor_id
             FROM compras co WHERE co.tenant_id = c.tenant_id AND co.id = c.compra_id;
         ALTER TABLE contas FORCE ROW LEVEL SECURITY;
         ALTER TABLE compras FORCE ROW LEVEL SECURITY;"
    )
    .unprepared()
    .await?;
    Ok(())
}
