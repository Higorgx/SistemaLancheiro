//! Comando que gera e apaga as vendas de demonstração (`crate::demonstracao`).

use laravel::console::{Console, command};
use laravel::db;

use crate::demonstracao::{APARELHO, apagar as apagar_demonstracao, popular};
use crate::tenant::{em_loja, na_plataforma};

#[command("demo:popular")]
async fn demo_popular(
    /// Nome da loja que recebe os dados.
    loja: String,
    /// Quantos dias para trás, até ontem.
    #[arg(long, default_value_t = 365)]
    dias: i32,
    /// Só apaga os dados de demonstração da loja.
    #[arg(long)]
    apagar: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    crate::seeders::recusar_em_producao(&laravel::config().app.env)?;
    let nome = loja.clone();
    let loja = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .ok_or_else(|| laravel::Error::msg(format!("loja \"{loja}\" não encontrada")))?;
    let dias = dias.clamp(7, 730);

    let vendas = em_loja(loja, async |tx| {
        apagar_demonstracao(tx).await?;
        if apagar {
            return Ok(0);
        }
        let Some(usuario) = crate::cardapio::responsavel(tx).await? else {
            return Err(laravel::Error::msg("a loja não tem proprietário"));
        };
        popular(tx, loja, usuario, dias).await?;
        db::query!(tx, "SELECT count(*) FROM vendas WHERE aparelho = {APARELHO}")
            .scalar::<i64>()
            .await
            .map(|total| total.unwrap_or_default())
    })
    .await?;

    console.line(if apagar {
        "Dados de demonstração apagados.".to_string()
    } else {
        format!("{vendas} vendas de demonstração em {dias} dias. Para tirar: demo:popular \"{nome}\" --apagar")
    });
    Ok(())
}
