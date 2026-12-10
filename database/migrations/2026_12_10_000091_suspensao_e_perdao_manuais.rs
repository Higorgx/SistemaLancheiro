use laravel::db::{self, AnyTransaction};

// Ações da equipe que o provedor de cobrança não desfaz (revisão da Fase 22): a suspensão manual
// segura o estado até alguém reativar, e a reativação perdoa as cobranças vencidas até a data dela,
// para o próximo aviso do provedor não pôr a loja de volta em atraso.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE assinaturas
             ADD COLUMN suspensa_manualmente boolean NOT NULL DEFAULT false,
             ADD COLUMN atraso_perdoado_ate date;"
    )
    .unprepared()
    .await?;
    Ok(())
}
