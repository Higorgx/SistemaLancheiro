// H22: perfis personalizados e limites (RF-19 CA2, RN-04).

use crate::comum;

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use comum::criar_usuario_com_senha;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str, senha: &str) -> TestResponse {
    app.post("/login").form([("email", email), ("password", senha)]).await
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

async fn ligar_modulo(loja: i64, ligado: bool) -> laravel::Result<()> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja
             SET modulos = jsonb_set(modulos, '{{perfis_personalizados}}', to_jsonb({ligado}))"
        )
        .update()
        .await
    })
    .await?;
    Ok(())
}

async fn perfil_chamado(
    loja: i64,
    nome: &'static str,
) -> laravel::Result<Option<(i64, serde_json::Value, Option<i16>)>> {
    em_loja(loja, async |tx| {
        Ok(db::query!(
            tx,
            "SELECT id, permissoes, limite_desconto FROM perfis WHERE nome = {nome}"
        )
        .select_as::<(i64, serde_json::Value, Option<i16>)>()
        .await?
        .into_iter()
        .next())
    })
    .await
}

// CA1: o Proprietário cria perfil com permissões e limite de desconto percentual.
#[laravel::test]
async fn proprietario_cria_perfil_com_permissoes_e_limite(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    ligar_modulo(loja, true).await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    app.post("/perfis")
        .with_cookies_from(&ze)
        .form([
            ("nome", "Caixa"),
            ("permissoes[]", "vendas_criar"),
            ("permissoes[]", "desconto"),
            ("limite_desconto", "10"),
        ])
        .await
        .assert_redirect_to("/perfis");
    let (_, permissoes, limite) = perfil_chamado(loja, "Caixa").await?.expect("perfil criado");
    assert_eq!(permissoes, json!(["vendas_criar", "desconto"]));
    assert_eq!(limite, Some(10));

    app.get("/perfis")
        .with_cookies_from(&ze)
        .await
        .assert_inertia()
        .component("Perfis/Index")
        .has_count("perfis", 5)
        .equals("perfis.4.nome", "Caixa")
        .equals("perfis.4.limite_desconto", 10);

    // Sem limite, nome repetido, limite fora de 0 a 100 e permissão só do Proprietário.
    app.post("/perfis")
        .with_cookies_from(&ze)
        .form([("nome", "Entregador"), ("limite_desconto", "")])
        .await
        .assert_redirect_to("/perfis");
    assert_eq!(perfil_chamado(loja, "Entregador").await?.expect("perfil").2, None);
    app.post("/perfis")
        .with_cookies_from(&ze)
        .form([("nome", "Caixa")])
        .await
        .assert_invalid_messages(&[("nome", "Já existe um perfil com esse nome.")]);
    app.post("/perfis")
        .with_cookies_from(&ze)
        .form([("nome", "Promoção"), ("limite_desconto", "101")])
        .await
        .assert_invalid(&["limite_desconto"]);
    app.post("/perfis")
        .with_cookies_from(&ze)
        .form([("nome", "Sócio"), ("permissoes[]", "usuarios_gerenciar")])
        .await
        .assert_invalid_messages(&[("permissoes", "Essa permissão é só do Proprietário.")]);
    assert!(perfil_chamado(loja, "Sócio").await?.is_none());

    // Só o Proprietário cria perfil.
    let gerente = entrar(&app, "gerente@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    app.post("/perfis")
        .with_cookies_from(&gerente)
        .form([("nome", "Outro")])
        .await
        .assert_forbidden();
    app.get("/perfis").with_cookies_from(&gerente).await.assert_forbidden();

    Ok(())
}

// CA2: quem tem perfil personalizado só faz o que o perfil permite.
#[laravel::test]
async fn perfil_personalizado_so_faz_o_que_permite(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    ligar_modulo(loja, true).await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    for (nome, permissoes) in [("Caixa", vec!["vendas_criar", "desconto"]), ("Visitante", vec![])] {
        let mut campos = vec![("nome", nome.to_string()), ("limite_desconto", "5".to_string())];
        campos.extend(
            permissoes
                .into_iter()
                .map(|permissao| ("permissoes[]", permissao.to_string())),
        );
        app.post("/perfis")
            .with_cookies_from(&ze)
            .form(campos)
            .await
            .assert_redirect_to("/perfis");
    }

    for (email, perfil) in [("caixa@loja.test", "Caixa"), ("visita@loja.test", "Visitante")] {
        let pessoa = criar_usuario_com_senha(perfil, email).await?;
        let (perfil_id, _, _) = perfil_chamado(loja, perfil).await?.expect("perfil");
        let usuario_id = pessoa.id as i64;
        em_loja(loja, async |tx| {
            db::query!(
                tx,
                "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
                 VALUES ({loja}, {usuario_id}, {perfil_id}, now(), now())"
            )
            .insert()
            .await
        })
        .await?;
    }

    let caixa = entrar(&app, "caixa@loja.test", "senha-forte-123").await;
    app.get("/")
        .with_cookies_from(&caixa)
        .await
        .assert_inertia()
        .equals("auth.permissoes", json!(["vendas_criar", "desconto"]))
        .equals("auth.perfil.limite_desconto", 5);
    app.get("/pdv").with_cookies_from(&caixa).await.assert_ok();
    for rota in ["/configuracoes", "/usuarios", "/perfis"] {
        app.get(rota).with_cookies_from(&caixa).await.assert_forbidden();
    }

    let visita = entrar(&app, "visita@loja.test", "senha-forte-123").await;
    app.get("/").with_cookies_from(&visita).await.assert_ok();
    app.get("/pdv").with_cookies_from(&visita).await.assert_forbidden();
    app.post("/sync/eventos")
        .with_cookies_from(&visita)
        .json(&json!({ "eventos": [] }))
        .await
        .assert_forbidden();

    Ok(())
}

// CA3: com o módulo "perfis personalizados" desligado, não se cria perfil novo.
#[laravel::test]
async fn modulo_desligado_impede_criar_perfil(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    ligar_modulo(loja, false).await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    app.post("/perfis")
        .with_cookies_from(&ze)
        .form([("nome", "Caixa"), ("permissoes[]", "vendas_criar")])
        .await
        .assert_invalid_messages(&[(
            "nome",
            "Ligue o módulo \"Perfis personalizados\" nas configurações para criar perfis.",
        )]);
    assert!(perfil_chamado(loja, "Caixa").await?.is_none());
    app.get("/perfis")
        .with_cookies_from(&ze)
        .await
        .assert_inertia()
        .equals("modulo_ligado", false);

    Ok(())
}
