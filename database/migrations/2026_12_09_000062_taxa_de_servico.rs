use laravel::db::{self, AnyTransaction};

// Taxa de serviço da mesa (H125, PU-027): o dono liga e escolhe a porcentagem (0 = desligada); cada
// venda da mesa guarda a sua taxa; a comanda guarda se o cliente recusou.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE configuracoes_loja
             ADD COLUMN taxa_de_servico_percentual numeric(5, 2) NOT NULL DEFAULT 0
                 CHECK (taxa_de_servico_percentual BETWEEN 0 AND 30);
         ALTER TABLE vendas
             ADD COLUMN taxa_servico_centavos integer NOT NULL DEFAULT 0 CHECK (taxa_servico_centavos >= 0);
         ALTER TABLE comandas
             ADD COLUMN sem_taxa_de_servico boolean NOT NULL DEFAULT false;"
    )
    .unprepared()
    .await?;
    Ok(())
}
