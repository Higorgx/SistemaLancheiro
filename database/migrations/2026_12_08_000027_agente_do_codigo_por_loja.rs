use laravel::db::{self, AnyTransaction};

// O agente ligado ao código de pareamento é da mesma loja do código (revisão da Fase 6): a chave
// estrangeira simples da H44 vira composta, como nas outras tabelas de loja.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE agentes_impressao ADD CONSTRAINT agentes_impressao_tenant_id_id_key UNIQUE (tenant_id, id);
        ALTER TABLE codigos_de_pareamento DROP CONSTRAINT codigos_de_pareamento_agente_id_fkey;
        ALTER TABLE codigos_de_pareamento ADD CONSTRAINT codigos_de_pareamento_agente_da_loja_fkey
            FOREIGN KEY (tenant_id, agente_id) REFERENCES agentes_impressao (tenant_id, id);"
    )
    .unprepared()
    .await?;

    Ok(())
}
