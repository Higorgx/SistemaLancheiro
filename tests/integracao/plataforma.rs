//! Painel da plataforma (F22, RF-22): equipe com papéis e segundo fator obrigatório (H150).

use crate::comum;

use app::models::User;
use app::plataforma::{self, Papel};
use app::segundo_fator;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", "senha-forte-123")])
        .await
}

/// Pessoa da equipe com o papel dado e o segundo fator já ligado, com a sessão aberta pelo código.
pub async fn da_equipe(app: &Application, nome: &str, email: &str, papel: Papel) -> (User, TestResponse) {
    let pessoa = comum::criar_usuario_com_senha(nome, email).await.unwrap();
    plataforma::promover(pessoa.id).await.unwrap();
    if papel != Papel::Dono {
        let (id, chave) = (pessoa.id as i64, papel.chave());
        app::tenant::na_plataforma(async |tx| {
            db::query!(
                tx,
                "UPDATE administradores_da_plataforma SET papel = {chave} WHERE usuario_id = {id}"
            )
            .update()
            .await
        })
        .await
        .unwrap();
    }
    let segredo = segundo_fator::gerar_segredo();
    let passo = laravel::time::Timestamp::now().as_second() / 30;
    segundo_fator::ativar(pessoa.id, &segredo, passo - 5).await.unwrap();
    let senha = entrar(app, email).await;
    let sessao = app
        .post("/login/codigo")
        .with_cookies_from(&senha)
        .form([("codigo", segundo_fator::codigo_agora(&segredo).unwrap())])
        .await;
    sessao.assert_authenticated();
    (pessoa, sessao)
}

#[laravel::test]
async fn equipe_ve_todas_as_lojas(app: Application) -> laravel::Result<()> {
    let (_, sessao) = da_equipe(&app, "Admin", "admin@lancheiro.test", Papel::Suporte).await;
    let ze = comum::criar_usuario_com_senha("José", "ze@lancheria.test").await?;
    let loja_do_ze = comum::criar_loja("Lancheria do Zé").await?;
    comum::vincular(&ze, loja_do_ze.id, "Proprietário").await?;
    comum::criar_loja("Hamburgueria Centro").await?;

    app.get("/plataforma")
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Plataforma/Lojas")
        .equals("auth.plataforma", "suporte")
        .has_count("lojas", 2)
        .equals("lojas.0.nome", "Hamburgueria Centro")
        .equals("lojas.1.nome", "Lancheria do Zé")
        .equals("lojas.1.pessoas", 1);
    app.get("/lojas")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("administrador", true);
    Ok(())
}

// H150 CA1: sem segundo fator, o painel manda ligar o fator antes de abrir.
#[laravel::test]
async fn painel_exige_o_segundo_fator(app: Application) -> laravel::Result<()> {
    let admin = comum::criar_usuario_com_senha("Admin", "admin@lancheiro.test").await?;
    plataforma::promover(admin.id).await?;
    plataforma::promover(admin.id).await?; // repetir não duplica
    let sessao = entrar(&app, "admin@lancheiro.test").await;

    app.get("/plataforma")
        .with_cookies_from(&sessao)
        .await
        .assert_redirect_to("/plataforma/seguranca");
    let pagina = app
        .get("/plataforma/seguranca")
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_inertia();
    pagina
        .component("Seguranca/Edit")
        .equals("ativo", false)
        .equals("plataforma", true)
        .equals("acao", "/plataforma/seguranca");
    let segredo = pagina
        .prop("segredo")
        .and_then(|valor| valor.as_str())
        .unwrap()
        .to_string();
    app.post("/plataforma/seguranca")
        .with_cookies_from(&sessao)
        .form([("codigo", segundo_fator::codigo_agora(&segredo).unwrap())])
        .await
        .assert_redirect_to("/plataforma/seguranca");
    app.get("/plataforma")
        .with_cookies_from(&sessao)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Plataforma/Lojas");
    Ok(())
}

#[laravel::test]
async fn quem_nao_e_da_equipe_nao_entra(app: Application) -> laravel::Result<()> {
    let ze = comum::criar_usuario_com_senha("José", "ze@lancheria.test").await?;
    let loja = comum::criar_loja("Lancheria do Zé").await?;
    comum::vincular(&ze, loja.id, "Proprietário").await?;
    let sessao = entrar(&app, "ze@lancheria.test").await;

    for rota in [
        "/plataforma",
        "/plataforma/seguranca",
        "/plataforma/equipe",
        "/plataforma/auditoria",
    ] {
        app.get(rota).with_cookies_from(&sessao).await.assert_forbidden();
    }
    app.post("/plataforma/seguranca")
        .with_cookies_from(&sessao)
        .form([("codigo", "123456")])
        .await
        .assert_forbidden();
    app.get("/lojas")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("administrador", false)
        .equals("auth.plataforma", serde_json::Value::Null);
    app.get("/plataforma").await.assert_redirect_to("/login");
    Ok(())
}

// H150 CA3: o dono da plataforma inclui, troca papel e desativa; tudo fica na auditoria.
#[laravel::test]
async fn dono_gere_a_equipe_com_auditoria(app: Application) -> laravel::Result<()> {
    let (dona, sessao) = da_equipe(&app, "Ana Dona", "ana@lancheiro.test", Papel::Dono).await;
    let (bia, sessao_da_bia) = da_equipe(&app, "Bia Suporte", "bia@lancheiro.test", Papel::Suporte).await;
    let caio = comum::criar_usuario_com_senha("Caio", "caio@lancheiro.test").await?;

    // Sem conta, não inclui; motivo é obrigatório.
    app.post("/plataforma/equipe")
        .with_cookies_from(&sessao)
        .form([
            ("email", "ninguem@lancheiro.test"),
            ("papel", "suporte"),
            ("motivo", "Novo atendente"),
        ])
        .await
        .assert_invalid(&["email"]);
    app.post("/plataforma/equipe")
        .with_cookies_from(&sessao)
        .form([
            ("email", "caio@lancheiro.test"),
            ("papel", "financeiro"),
            ("motivo", ""),
        ])
        .await
        .assert_invalid(&["motivo"]);
    app.post("/plataforma/equipe")
        .with_cookies_from(&sessao)
        .form([
            ("email", "Caio@Lancheiro.test"),
            ("papel", "financeiro"),
            ("motivo", "Cuida das cobranças"),
        ])
        .await
        .assert_redirect_to("/plataforma/equipe");
    assert_eq!(plataforma::papel(caio.id).await?, Some(Papel::Financeiro));

    // Suporte não gere a equipe nem vê a auditoria.
    app.get("/plataforma/equipe")
        .with_cookies_from(&sessao_da_bia)
        .await
        .assert_forbidden();
    app.get("/plataforma/auditoria")
        .with_cookies_from(&sessao_da_bia)
        .await
        .assert_forbidden();
    app.post("/plataforma/equipe")
        .with_cookies_from(&sessao_da_bia)
        .form([("email", "caio@lancheiro.test"), ("papel", "dono"), ("motivo", "Quero")])
        .await
        .assert_forbidden();

    // Ninguém muda o próprio acesso.
    app.put(format!("/plataforma/equipe/{}", dona.id))
        .with_cookies_from(&sessao)
        .form([("papel", "suporte"), ("ativo", "true"), ("motivo", "Teste")])
        .await
        .assert_invalid(&["papel"]);

    // Desativar tira o acesso na hora, mesmo com a sessão aberta.
    app.put(format!("/plataforma/equipe/{}", bia.id))
        .with_cookies_from(&sessao)
        .form([("papel", "suporte"), ("ativo", "false"), ("motivo", "Saiu da empresa")])
        .await
        .assert_redirect_to("/plataforma/equipe");
    app.get("/plataforma")
        .with_cookies_from(&sessao_da_bia)
        .await
        .assert_forbidden();

    app.get("/plataforma/equipe")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .component("Plataforma/Equipe")
        .has_count("equipe", 3)
        .equals("eu", dona.id);
    app.get("/plataforma/auditoria")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .component("Plataforma/Auditoria")
        .has_count("registros", 2)
        .equals("registros.0.acao", "equipe_alterar")
        .equals("registros.0.motivo", "Saiu da empresa")
        .equals("registros.0.pessoa", "Ana Dona")
        .equals("registros.1.acao", "equipe_incluir")
        .equals("registros.1.detalhes.papel", "financeiro");
    Ok(())
}

// H150 CA3: o papel da aplicação só insere e lê a auditoria; nem um erro no código a apaga.
#[laravel::test]
async fn auditoria_da_plataforma_nao_se_altera(app: Application) -> laravel::Result<()> {
    let (dona, _) = da_equipe(&app, "Ana Dona", "ana@lancheiro.test", Papel::Dono).await;
    app::tenant::na_plataforma(async |tx| {
        plataforma::auditar(tx, dona.id, "teste", None, "Motivo", serde_json::json!({})).await
    })
    .await?;
    for sql in [
        "UPDATE auditoria_da_plataforma SET motivo = 'outro'",
        "DELETE FROM auditoria_da_plataforma",
    ] {
        let erro = db::transaction(async |tx| {
            db::query!(tx, "SET LOCAL ROLE lancheiro_app_plataforma")
                .statement()
                .await?;
            tx.query(sql).statement().await?;
            Ok(())
        })
        .await
        .unwrap_err()
        .to_string();
        assert!(erro.contains("permission denied"), "{sql}: {erro}");
    }
    Ok(())
}
