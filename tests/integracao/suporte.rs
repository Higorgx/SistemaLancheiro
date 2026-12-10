//! Sessão de suporte auditada (H155, D-111).

use crate::comum;
use crate::plataforma::da_equipe;

use app::plataforma::Papel;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::prelude::*;

async fn contar(sql_da_plataforma: bool, loja: i64, acao: &str) -> laravel::Result<i64> {
    let acao = acao.to_string();
    let total = if sql_da_plataforma {
        na_plataforma(async |tx| {
            db::query!(
                tx,
                "SELECT count(*) FROM auditoria_da_plataforma WHERE loja_id = {loja} AND acao = {acao}"
            )
            .scalar::<i64>()
            .await
        })
        .await?
    } else {
        em_loja(loja, async |tx| {
            db::query!(tx, "SELECT count(*) FROM auditorias WHERE acao = {acao}")
                .scalar::<i64>()
                .await
        })
        .await?
    };
    Ok(total.unwrap_or(0))
}

// H155 CA1 a CA3: o suporte abre com motivo, vê a loja como ela é, não altera nada, não vê dado de
// cliente; fica registrado nos dois lados, com faixa; termina sozinha em 30 minutos.
#[laravel::test]
async fn sessao_de_suporte_so_le_e_fica_nos_dois_lados(app: Application) -> laravel::Result<()> {
    let loja = comum::criar_loja("Lancheria do Zé").await?.id;
    let (_, financeiro) = da_equipe(&app, "Caio", "caio@lancheiro.test", Papel::Financeiro).await;
    let (_, suporte) = da_equipe(&app, "Bia", "bia@lancheiro.test", Papel::Suporte).await;
    let rota = format!("/plataforma/lojas/{loja}/suporte");

    app.post(&rota)
        .with_cookies_from(&financeiro)
        .form([("motivo", "Ver o caixa")])
        .await
        .assert_forbidden();
    app.post(&rota)
        .with_cookies_from(&suporte)
        .form([("motivo", "")])
        .await
        .assert_invalid(&["motivo"]);
    app.post(&rota)
        .with_cookies_from(&suporte)
        .form([("motivo", "Dono não acha o relatório de vendas"), ("chamado", "#123")])
        .await
        .assert_redirect_to("/");

    app.get("/relatorios/vendas")
        .with_cookies_from(&suporte)
        .await
        .assert_inertia()
        .equals("auth.loja.id", loja)
        .equals("auth.suporte.loja", "Lancheria do Zé")
        .equals("auth.perfil.nome", "Suporte do Lancheiro");
    app.put("/configuracoes")
        .with_cookies_from(&suporte)
        .header("referer", "/configuracoes")
        .form([("nome", "Trocado pelo suporte")])
        .await
        .assert_redirect_to("/configuracoes");
    // Dado de cliente, segredos da loja e valor da assinatura ficam fora da sessão.
    for tela in ["/clientes", "/pdv", "/whatsapp", "/assinatura", "/entregas"] {
        app.get(tela).with_cookies_from(&suporte).await.assert_redirect_to("/");
    }
    let nome = na_plataforma(async |tx| {
        db::query!(tx, "SELECT nome FROM lojas WHERE id = {loja}")
            .scalar::<String>()
            .await
    })
    .await?;
    assert_eq!(nome.as_deref(), Some("Lancheria do Zé"));

    assert_eq!(contar(true, loja, "suporte_abrir").await?, 1);
    assert_eq!(contar(true, loja, "suporte_tela").await?, 1, "só a tela vista entra");
    assert_eq!(contar(false, loja, "suporte_acesso").await?, 1);

    db::query!(
        "UPDATE sessoes_de_suporte SET ate = now() - interval '2 minutes', inicio = now() - interval '31 minutes'"
    )
    .statement()
    .await?;
    app.get("/")
        .with_cookies_from(&suporte)
        .await
        .assert_redirect_to("/plataforma");
    app.get("/").with_cookies_from(&suporte).await.assert_redirect();
    Ok(())
}

// H155 CA2: toda rota de escrita da loja é recusada no servidor durante a sessão de suporte.
#[laravel::test]
async fn toda_rota_de_escrita_da_loja_e_recusada_no_suporte(app: Application) -> laravel::Result<()> {
    let loja = comum::criar_loja("Lancheria do Zé").await?.id;
    let (_, suporte) = da_equipe(&app, "Bia", "bia@lancheiro.test", Papel::Suporte).await;
    app.post(format!("/plataforma/lojas/{loja}/suporte"))
        .with_cookies_from(&suporte)
        .form([("motivo", "Conferir tudo")])
        .await
        .assert_redirect_to("/");

    let rotas = include_str!("../../src/routes/web.rs");
    let da_loja = &rotas[rotas.find("route.middleware(exigir_loja)").expect("grupo da loja")..];
    // Cada `route.post(`, `route.put(` e `route.delete(`, mesmo quando o rustfmt quebra a linha.
    let mut escritas = Vec::new();
    for metodo in ["post", "put", "delete"] {
        let marca = format!("route.{metodo}(");
        for resto in da_loja.split(marca.as_str()).skip(1) {
            escritas.push((metodo, resto.trim_start().trim_start_matches('"')));
        }
    }
    let mut conferidas = 0;
    for (metodo, resto) in escritas {
        let caminho = resto.split('"').next().unwrap_or_default();
        let caminho: String = caminho
            .split('/')
            .map(|parte| if parte.starts_with('{') { "1" } else { parte })
            .collect::<Vec<_>>()
            .join("/");
        let pedido = match metodo {
            "post" => app.post(&caminho),
            "put" => app.put(&caminho),
            _ => app.delete(&caminho),
        };
        let resposta = pedido
            .with_cookies_from(&suporte)
            .header("accept", "application/json")
            .await;
        assert_eq!(resposta.status().as_u16(), 403, "{metodo} {caminho}");
        conferidas += 1;
    }
    assert!(conferidas > 90, "achou só {conferidas} rotas de escrita");

    // Saiu da equipe: a sessão de suporte acaba na hora.
    db::query!("UPDATE administradores_da_plataforma SET ativo = false")
        .statement()
        .await?;
    app.get("/relatorios/vendas")
        .with_cookies_from(&suporte)
        .await
        .assert_redirect_to("/plataforma");
    Ok(())
}
