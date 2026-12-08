//! Pontos únicos de acesso ao banco com papel e loja definidos (D-02, D-10, D-13).
//!
//! Todo acesso a tabela de loja passa por [`em_loja`]. Login, troca de loja, convites e
//! administração passam por [`na_plataforma`]. Fora deles o banco recusa: sem loja definida
//! a política falha, e o dono das tabelas não tem política (RLS forçada).

use laravel::db::{self, AnyTransaction};

use crate::config::database::CONEXAO_PLATAFORMA;

/// Roda `trabalho` numa transação com o papel `lancheiro_app_loja` e a loja `loja_id` ativa.
pub async fn em_loja<T>(
    loja_id: i64,
    trabalho: impl AsyncFnOnce(&mut AnyTransaction<'_>) -> laravel::Result<T>,
) -> laravel::Result<T> {
    db::transaction(async move |tx| {
        let loja = loja_id.to_string();
        db::query!(tx, "SET LOCAL ROLE lancheiro_app_loja").statement().await?;
        db::query!(tx, "SELECT set_config('app.current_tenant_id', {loja}, true)")
            .statement()
            .await?;

        let resultado = trabalho(tx).await?;

        // Nos testes a transação é um savepoint e o SET LOCAL sobreviveria a ele.
        db::query!(tx, "SELECT set_config('app.current_tenant_id', '', true)")
            .statement()
            .await?;
        db::query!(tx, "SET LOCAL ROLE NONE").statement().await?;

        Ok(resultado)
    })
    .await
}

/// Roda `trabalho` numa transação com o papel `lancheiro_app_plataforma`. Em produção usa a
/// conexão `plataforma` (login próprio); sem ela, como nos testes, assume o papel na conexão padrão.
pub async fn na_plataforma<T>(
    trabalho: impl AsyncFnOnce(&mut AnyTransaction<'_>) -> laravel::Result<T>,
) -> laravel::Result<T> {
    let transacao = async move {
        db::transaction(async move |tx| {
            db::query!(tx, "SET LOCAL ROLE lancheiro_app_plataforma")
                .statement()
                .await?;
            let resultado = trabalho(tx).await?;
            db::query!(tx, "SET LOCAL ROLE NONE").statement().await?;
            Ok(resultado)
        })
        .await
    };

    if db::connection(CONEXAO_PLATAFORMA).is_ok() {
        db::using_connection(CONEXAO_PLATAFORMA, transacao).await
    } else {
        transacao.await
    }
}
