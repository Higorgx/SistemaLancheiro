//! Visão geral da plataforma com métricas (H157).

use crate::comum;
use crate::plataforma::da_equipe;

use app::plataforma::Papel;
use app::tenant::na_plataforma;
use laravel::db;
use laravel::testing::prelude::*;

async fn assinar(loja: i64, estado: &str, plano: &str) -> laravel::Result<()> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO assinaturas (loja_id, plano_id, estado, teste_ate)
             SELECT {loja}, id, {estado}, now() - interval '1 day' FROM planos WHERE nome = {plano}"
        )
        .statement()
        .await
    })
    .await?;
    Ok(())
}

async fn cobranca(loja: i64, estado: &str, dias_vencida: i32) -> laravel::Result<()> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO cobrancas_da_assinatura (loja_id, valor_centavos, vencimento, estado)
             VALUES ({loja}, 18900, current_date - {dias_vencida}, {estado})"
        )
        .statement()
        .await
    })
    .await?;
    Ok(())
}

// H157 CA1: lojas por estado, receita mensal, testes que viraram pagantes, paradas e inadimplência;
// o suporte vê as contagens sem valores.
#[laravel::test]
async fn visao_geral_conta_pelas_assinaturas_e_pelo_uso(app: Application) -> laravel::Result<()> {
    let ativa = comum::criar_loja("Ativa").await?.id;
    let atrasada = comum::criar_loja("Atrasada").await?.id;
    let sem_pagar = comum::criar_loja("Teste sem pagar").await?.id;
    let parada = comum::criar_loja("Parada").await?.id;
    assinar(ativa, "ativa", "Delivery").await?;
    cobranca(ativa, "paga", 3).await?;
    assinar(atrasada, "em_atraso", "Completo").await?;
    cobranca(atrasada, "paga", 40).await?;
    cobranca(atrasada, "vencida", 10).await?;
    assinar(sem_pagar, "restrita", "Balcão").await?;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO uso_das_lojas (loja_id, dia, pedidos, ultimo_pedido_em)
             VALUES ({parada}, current_date - 5, 4, now() - interval '5 days'),
                    ({ativa}, current_date, 9, now())"
        )
        .statement()
        .await
    })
    .await?;

    let (_, financeiro) = da_equipe(&app, "Caio", "caio@lancheiro.test", Papel::Financeiro).await;
    let (_, suporte) = da_equipe(&app, "Bia", "bia@lancheiro.test", Papel::Suporte).await;
    let resposta = app.get("/plataforma/visao-geral").with_cookies_from(&financeiro).await;
    resposta
        .assert_inertia()
        .equals("visao.lojas", 4)
        .equals("visao.por_estado.ativa", 1)
        .equals("visao.por_estado.em_atraso", 1)
        .equals("visao.por_estado.sem_assinatura", 1)
        .equals("visao.receita_mensal_centavos", 18900 + 27900 + 11900)
        .equals("visao.pagantes", 2)
        .equals("visao.testes_sem_pagar", 1)
        .equals("visao.inadimplencia.1.lojas", 1)
        .equals("visao.inadimplencia.1.valor_centavos", 18900)
        .equals("visao.paradas.0.nome", "Parada")
        .equals("visao.paradas.0.dias", 5);

    app.get("/plataforma/visao-geral")
        .with_cookies_from(&suporte)
        .await
        .assert_inertia()
        .equals("visao.receita_mensal_centavos", serde_json::Value::Null)
        .equals("visao.inadimplencia.1.valor_centavos", serde_json::Value::Null)
        .equals("visao.inadimplencia.1.lojas", 1);
    app.get("/plataforma/visao-geral").await.assert_redirect_to("/login");
    Ok(())
}
