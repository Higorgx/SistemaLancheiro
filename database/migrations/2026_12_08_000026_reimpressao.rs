use laravel::db::{self, AnyTransaction};

// Reimpressão auditada (H46, RF-08, RF-18 CA5): o documento guarda quem o gerou; a reimpressão é um
// documento novo, de quem pediu, ligado ao original.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE documentos_impressao ADD COLUMN usuario_id bigint REFERENCES users (id),
            ADD COLUMN original_id uuid,
            ADD FOREIGN KEY (tenant_id, original_id) REFERENCES documentos_impressao (tenant_id, id);
        CREATE INDEX documentos_impressao_original ON documentos_impressao (tenant_id, original_id);"
    )
    .unprepared()
    .await?;

    Ok(())
}
