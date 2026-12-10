//! Planos com funcionalidades e limites (H152, D-107).

use crate::comum;
use crate::plataforma::da_equipe;

use app::plataforma::Papel;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::na_plataforma;
use laravel::db;
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn loja_do_ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja do Zé"))
}

async fn no_plano(loja: i64, plano: &str) -> laravel::Result<()> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO assinaturas (loja_id, plano_id, estado) SELECT {loja}, id, 'ativa' FROM planos WHERE nome = {plano}
             ON CONFLICT (loja_id) DO UPDATE SET plano_id = EXCLUDED.plano_id"
        )
        .statement()
        .await
    })
    .await?;
    Ok(())
}

async fn modulos_do_dono(app: &Application, dono: &TestResponse) -> serde_json::Value {
    let resposta = app.get("/configuracoes").with_cookies_from(dono).await;
    resposta.assert_ok();
    let pagina = resposta.assert_inertia();
    json!({
        "mesa": pagina.prop("auth.modulos.mesa").cloned(),
        "impressao": pagina.prop("auth.modulos.impressao").cloned(),
        "bloqueio_da_mesa": pagina.prop("bloqueios.mesa").cloned(),
    })
}

// H152 CA2 e CA4: o plano decide, a exceção com prazo ganha do plano e o interruptor geral ganha de
// tudo; o dono vê o motivo em vez do módulo sumir.
#[laravel::test]
async fn plano_excecao_e_interruptor_decidem_os_modulos(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja_do_ze().await?;
    no_plano(ze, "Balcão").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    assert_eq!(
        modulos_do_dono(&app, &dono).await,
        json!({ "mesa": false, "impressao": true, "bloqueio_da_mesa": "Não faz parte do plano Balcão." })
    );

    let (_, suporte) = da_equipe(&app, "Bia Suporte", "bia@lancheiro.test", Papel::Suporte).await;
    let excecao = |efeito: &'static str, dias: &'static str| {
        [
            ("chave", "mesa"),
            ("efeito", efeito),
            ("dias", dias),
            ("motivo", "Teste da mesa no salão novo"),
        ]
    };
    let rota = format!("/plataforma/lojas/{ze}/excecoes");
    app.post(&rota)
        .with_cookies_from(&suporte)
        .form(excecao("liga", "30"))
        .await
        .assert_invalid(&["dias"]);
    app.post(&rota)
        .with_cookies_from(&suporte)
        .form(excecao("desliga", "3"))
        .await
        .assert_invalid(&["dias"]);
    app.post(&rota)
        .with_cookies_from(&suporte)
        .form(excecao("liga", "3"))
        .await
        .assert_redirect_to(rota.replace("/excecoes", ""));
    assert_eq!(
        modulos_do_dono(&app, &dono).await,
        json!({ "mesa": true, "impressao": true, "bloqueio_da_mesa": null })
    );

    let (_, plataforma) = da_equipe(&app, "Ana Dona", "ana@lancheiro.test", Papel::Dono).await;
    app.put("/plataforma/interruptores/mesa")
        .with_cookies_from(&suporte)
        .form([("desligada", "true"), ("motivo", "Quero")])
        .await
        .assert_forbidden();
    app.put("/plataforma/interruptores/mesa")
        .with_cookies_from(&plataforma)
        .form([("desligada", "true"), ("motivo", "Falha no chamado de garçom")])
        .await
        .assert_redirect_to("/plataforma/planos");
    assert_eq!(
        modulos_do_dono(&app, &dono).await,
        json!({ "mesa": false, "impressao": true, "bloqueio_da_mesa": "Fora do ar para todas as lojas no momento." })
    );

    app.get(format!("/plataforma/lojas/{ze}"))
        .with_cookies_from(&plataforma)
        .await
        .assert_inertia()
        .equals("ficha.assinatura.plano", "Balcão")
        .equals("ficha.excecoes.0.chave", "mesa")
        .equals("ficha.excecoes.0.pessoa", "Bia Suporte")
        .equals("ficha.historico.0.acao", "excecao_criar");
    app.get("/plataforma/auditoria")
        .with_cookies_from(&plataforma)
        .await
        .assert_inertia()
        .equals("registros.0.acao", "funcionalidade_desligar")
        .equals("registros.0.detalhes.chave", "mesa");
    Ok(())
}

// H152 CA1 e CA3: o dono da plataforma cria o plano; o limite de pessoas vale no servidor e a
// exceção de limite abre vaga.
#[laravel::test]
async fn limite_de_pessoas_e_conferido_no_servidor(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let _fila = mail::fake();
    let ze = loja_do_ze().await?;
    let (_, plataforma) = da_equipe(&app, "Ana Dona", "ana@lancheiro.test", Papel::Dono).await;
    app.post("/plataforma/planos")
        .with_cookies_from(&plataforma)
        .json(json!({
            "nome": "Mínimo", "preco_centavos": 4900, "dias_de_teste": 7,
            "funcionalidades": ["impressao", "voar"], "pessoas": 1, "ativo": true, "motivo": "Plano de entrada",
        }))
        .await
        .assert_invalid(&["funcionalidades"]);
    app.post("/plataforma/planos")
        .with_cookies_from(&plataforma)
        .json(json!({
            "nome": "Mínimo", "preco_centavos": 4900, "dias_de_teste": 7,
            "funcionalidades": ["impressao"], "pessoas": 1, "ativo": true, "motivo": "Plano de entrada",
        }))
        .await
        .assert_redirect_to("/plataforma/planos");
    app.post("/plataforma/planos")
        .with_cookies_from(&plataforma)
        .json(json!({
            "nome": "mínimo", "preco_centavos": 100, "dias_de_teste": 7,
            "funcionalidades": [], "ativo": true, "motivo": "Repetido",
        }))
        .await
        .assert_invalid(&["nome"]);
    no_plano(ze, "Mínimo").await?;

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let gerente = em_perfil(ze, "gerente").await?;
    let convidar = || {
        app.post("/convites").with_cookies_from(&dono).form([
            ("email", "nova@pessoa.test".to_string()),
            ("perfil_id", gerente.to_string()),
        ])
    };
    convidar().await.assert_invalid(&["email"]);

    app.post(format!("/plataforma/lojas/{ze}/excecoes"))
        .with_cookies_from(&plataforma)
        .form([
            ("chave", "pessoas"),
            ("efeito", "limite"),
            ("limite", "50"),
            ("dias", "30"),
            ("motivo", "Rede com muitos turnos"),
        ])
        .await
        .assert_redirect_to(format!("/plataforma/lojas/{ze}"));
    convidar().await.assert_redirect_to("/usuarios");

    app.get("/plataforma/planos")
        .with_cookies_from(&plataforma)
        .await
        .assert_inertia()
        .component("Plataforma/Planos")
        .has_count("planos", 4)
        .has_count("catalogo.funcionalidades", 10);
    Ok(())
}

async fn em_perfil(loja: i64, chave: &'static str) -> laravel::Result<i64> {
    Ok(app::tenant::em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM perfis WHERE chave = {chave}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("perfil"))
}

#[laravel::test]
async fn so_o_dono_da_plataforma_mexe_em_planos(app: Application) -> laravel::Result<()> {
    let (_, financeiro) = da_equipe(&app, "Caio", "caio@lancheiro.test", Papel::Financeiro).await;
    app.get("/plataforma/planos")
        .with_cookies_from(&financeiro)
        .await
        .assert_forbidden();
    app.post("/plataforma/planos")
        .with_cookies_from(&financeiro)
        .json(json!({ "nome": "X", "preco_centavos": 1, "dias_de_teste": 1, "ativo": true, "motivo": "X" }))
        .await
        .assert_forbidden();
    app.post("/plataforma/lojas/1/excecoes")
        .with_cookies_from(&financeiro)
        .form([("chave", "mesa"), ("efeito", "liga"), ("dias", "1"), ("motivo", "X")])
        .await
        .assert_forbidden();
    Ok(())
}

// D-115: o modo do WhatsApp, decidido dentro da transação da loja (venda, fila, webhook), também
// respeita o plano e a exceção, não só a escolha do dono.
#[laravel::test]
async fn whatsapp_respeita_o_plano_dentro_da_transacao_da_loja(_app: Application) -> laravel::Result<()> {
    let dona = comum::criar_usuario_com_senha("Rita", "rita@lanche.test").await?;
    let loja = app::lojas::criar_para(&dona, "Lanche da Rita", app::models::Modelo::SoDelivery)
        .await?
        .id;
    let modo = async || {
        app::tenant::em_loja(loja, async |tx| {
            db::query!(
                tx,
                "UPDATE configuracoes_loja SET whatsapp_modo = 'qrcode',
                        modulos = modulos || jsonb_build_object('whatsapp', true)"
            )
            .statement()
            .await?;
            app::whatsapp::modo(tx).await
        })
        .await
    };
    assert_eq!(modo().await?, "qrcode", "plano do teste tem WhatsApp");

    app::tenant::na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE assinaturas SET plano_id = (SELECT id FROM planos WHERE nome = 'Balcão') WHERE loja_id = {loja}"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await?;
    assert_eq!(modo().await?, "desligado", "Balcão não tem WhatsApp");

    let dono_id = comum::criar_usuario_com_senha("Ana", "ana@lancheiro.test").await?.id as i64;
    app::tenant::na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO excecoes_da_loja (loja_id, chave, liga, motivo, usuario_id, valida_ate)
             VALUES ({loja}, 'whatsapp', true, 'Teste do WhatsApp', {dono_id}, now() + interval '1 day')"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await?;
    assert_eq!(modo().await?, "qrcode", "exceção libera");
    Ok(())
}
