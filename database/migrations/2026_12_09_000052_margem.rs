use laravel::db::{self, AnyTransaction};

// CMV e margem (H89, RF-21 CA3, RN-13). O movimento de estoque guarda o custo médio do insumo na
// hora, para o CMV do período não mudar quando o custo mudar depois. O Gerente só vê margem com a
// liberação do Proprietário; o Contador nunca.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE movimentos_de_estoque
            ADD COLUMN custo_unitario_centavos numeric(14, 4) NOT NULL DEFAULT 0 CHECK (custo_unitario_centavos >= 0);
        ALTER TABLE configuracoes_loja
            ADD COLUMN margem_liberada_ao_gerente boolean NOT NULL DEFAULT false;"
    )
    .unprepared()
    .await?;
    Ok(())
}
