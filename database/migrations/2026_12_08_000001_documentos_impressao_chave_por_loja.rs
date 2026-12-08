use laravel::db::{self, AnyTransaction};

// Revisão da Fase 0 (F14): o UUID do documento passará a vir do aparelho, como nos eventos de
// sincronização; a chave inclui a loja para um UUID repetido em outra loja não colidir com uma
// linha que ela não enxerga.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE documentos_impressao DROP CONSTRAINT documentos_impressao_pkey;
        ALTER TABLE documentos_impressao ADD PRIMARY KEY (tenant_id, id);"
    )
    .unprepared()
    .await?;

    Ok(())
}
