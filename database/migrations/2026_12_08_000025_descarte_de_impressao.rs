use laravel::db::{self, AnyTransaction};

// Falha de impressão (H45, RF-06 CA4, RF-18 CA4, RN-09): o documento falho só sai da fila impresso
// ou descartado com autorização e motivo; o descarte aponta a auditoria que o autorizou.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE documentos_impressao DROP CONSTRAINT documentos_impressao_estado_check;
        ALTER TABLE documentos_impressao ADD CONSTRAINT documentos_impressao_estado_check
            CHECK (estado IN ('pendente', 'impresso', 'falha', 'descartado'));
        ALTER TABLE auditorias ADD CONSTRAINT auditorias_tenant_id_id_key UNIQUE (tenant_id, id);
        ALTER TABLE documentos_impressao ADD COLUMN descarte_auditoria_id bigint,
            ADD FOREIGN KEY (tenant_id, descarte_auditoria_id) REFERENCES auditorias (tenant_id, id),
            ADD CONSTRAINT documentos_impressao_descarte_auditado
                CHECK ((estado = 'descartado') = (descarte_auditoria_id IS NOT NULL));"
    )
    .unprepared()
    .await?;

    Ok(())
}
