// H100: chave Pix da loja (RF-10 CA5, RN-15, RN-16). Só o Proprietário altera, com a senha de novo;
// a alteração vai mascarada para a auditoria e avisa por e-mail todos os proprietários ativos.

use crate::comum;

use app::http::handlers::chave_pix::ChavePixAlterada;
use app::models::User;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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

/// Vincula a pessoa ao perfil padrão que a loja já tem.
async fn vincular(loja: i64, usuario: &User, chave: &str, ativo: bool) -> laravel::Result<()> {
    let usuario_id = usuario.id as i64;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, ativo, created_at, updated_at)
             VALUES ({loja}, {usuario_id}, (SELECT id FROM perfis WHERE chave = {chave}), {ativo}, now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
}

fn pix(tipo: &str, chave: &str, senha: &str) -> Value {
    json!({
        "modo": "chave",
        "tipo": tipo,
        "chave": chave,
        "recebedor": "Lancheria do Ze",
        "cidade": "Porto Alegre",
        "senha": senha,
    })
}

async fn salvo(loja: i64) -> laravel::Result<Option<(String, Option<String>, Option<String>)>> {
    em_loja(loja, async |tx| {
        Ok(db::query!(tx, "SELECT modo, tipo, chave FROM chaves_pix")
            .select_as::<(String, Option<String>, Option<String>)>()
            .await?
            .into_iter()
            .next())
    })
    .await
}

async fn auditorias(loja: i64) -> laravel::Result<Vec<(i64, Option<String>, Option<String>, bool)>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT usuario_id, valor_anterior, valor_novo, created_at IS NOT NULL FROM auditorias
             WHERE acao = 'chave_pix_alterada' ORDER BY id"
        )
        .select_as::<(i64, Option<String>, Option<String>, bool)>()
        .await
    })
    .await
}

// CA1: a chave é validada conforme o tipo, com o erro no campo.
#[laravel::test]
async fn chave_invalida_para_o_tipo_volta_com_erro_no_campo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let _fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    for (tipo, chave, erro) in [
        ("cpf", "529.982.247-24", "CPF inválido: confira os 11 números."),
        ("cnpj", "11.222.333/0001-82", "CNPJ inválido: confira os 14 números."),
        ("email", "loja@ze", "E-mail inválido."),
        (
            "telefone",
            "51998765432",
            "Telefone inválido: use +55, o DDD e o número.",
        ),
        (
            "aleatoria",
            "não é uuid",
            "Chave aleatória inválida: cole a chave como o banco mostra.",
        ),
    ] {
        app.put("/pix")
            .with_cookies_from(&ze)
            .json(&pix(tipo, chave, SENHA_DEMONSTRACAO))
            .await
            .assert_invalid_messages(&[("chave", erro)]);
    }
    let mut sem_cidade = pix("cpf", "529.982.247-25", SENHA_DEMONSTRACAO);
    sem_cidade["cidade"] = json!("");
    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&sem_cidade)
        .await
        .assert_invalid_messages(&[("cidade", "Informe a cidade.")]);
    assert_eq!(salvo(loja).await?, None);

    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&pix("cpf", "529.982.247-25", SENHA_DEMONSTRACAO))
        .await
        .assert_redirect_to("/pix");
    assert_eq!(
        salvo(loja).await?,
        Some((
            "chave".to_string(),
            Some("cpf".to_string()),
            Some("52998224725".to_string())
        ))
    );
    Ok(())
}

// CA2: salvar exige a senha de novo; senha errada não salva nada nem avisa ninguém.
#[laravel::test]
async fn senha_errada_nao_salva_nada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&pix("email", "loja@ze.com.br", "senha-errada"))
        .await
        .assert_invalid_messages(&[("senha", "Senha não confere.")]);
    let mut sem_senha = pix("email", "loja@ze.com.br", "");
    sem_senha.as_object_mut().unwrap().remove("senha");
    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&sem_senha)
        .await
        .assert_invalid(&["senha"]);

    assert_eq!(salvo(loja).await?, None);
    assert!(auditorias(loja).await?.is_empty());
    fila.assert_queued_times::<ChavePixAlterada>(0);
    Ok(())
}

// CA3 e CA4: auditoria com valor anterior e novo mascarados, quem e quando; e-mail pela fila a todos os
// proprietários ativos, e só a eles.
#[laravel::test]
async fn alteracao_vai_mascarada_para_a_auditoria_e_avisa_os_proprietarios(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let socia = comum::criar_usuario_com_senha("Ana Sócia", "socia@lancheriadoze.test").await?;
    vincular(loja, &socia, "proprietario", true).await?;
    let antiga = comum::criar_usuario_com_senha("Ex Sócio", "exsocio@lancheriadoze.test").await?;
    vincular(loja, &antiga, "proprietario", false).await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    let ze_id = User::query()
        .filter(User::email.eq("proprietario@lancheriadoze.test"))
        .first()
        .await?
        .expect("Zé")
        .id as i64;

    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&pix("cpf", "529.982.247-25", SENHA_DEMONSTRACAO))
        .await
        .assert_redirect_to("/pix");
    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&pix("email", "Loja@Ze.com.br", SENHA_DEMONSTRACAO))
        .await
        .assert_redirect_to("/pix");

    let linhas = auditorias(loja).await?;
    assert_eq!(linhas.len(), 2);
    let (usuario, anterior, novo, com_horario) = &linhas[1];
    assert_eq!(*usuario, ze_id);
    assert!(com_horario);
    let (anterior, novo) = (anterior.as_deref().unwrap(), novo.as_deref().unwrap());
    assert!(anterior.contains("chave: 52*******25"), "{anterior}");
    assert!(novo.contains("chave: lo**********br"), "{novo}");
    for texto in [anterior, novo] {
        assert!(
            !texto.contains("52998224725") && !texto.contains("loja@ze.com.br"),
            "{texto}"
        );
    }
    assert_eq!(linhas[0].1, None, "primeiro cadastro não tem valor anterior");

    fila.assert_queued_times::<ChavePixAlterada>(4);
    for email in ["proprietario@lancheriadoze.test", "socia@lancheriadoze.test"] {
        fila.assert_queued_where::<ChavePixAlterada>(|aviso| {
            aviso.has_to(email)
                && aviso.mailable().chave == "lo**********br"
                && aviso.mailable().loja == "Lancheria do Zé"
        });
    }
    // Só os proprietários ativos.
    for email in [
        "exsocio@lancheriadoze.test",
        "gerente@lancheriadoze.test",
        "vendedor@lancheriadoze.test",
    ] {
        assert!(
            !fila
                .queued::<ChavePixAlterada>()
                .iter()
                .any(|aviso| aviso.has_to(email)),
            "{email} não é proprietário ativo"
        );
    }
    Ok(())
}

// CA5: Gerente, Vendedor e Contador veem a chave mascarada e não alteram.
#[laravel::test]
async fn outros_perfis_veem_mascarada_e_nao_alteram(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let fila = mail::fake();
    let loja = loja_do_ze().await?;
    let contador = comum::criar_usuario_com_senha("Carla Contadora", "contadora@lancheriadoze.test").await?;
    vincular(loja, &contador, "contador", true).await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&pix("email", "loja@ze.com.br", SENHA_DEMONSTRACAO))
        .await
        .assert_redirect_to("/pix");
    app.get("/pix")
        .with_cookies_from(&ze)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pix/Edit")
        .equals("pix.chave", "loja@ze.com.br")
        .equals("pode_alterar", true);

    for (email, senha) in [
        ("gerente@lancheriadoze.test", SENHA_DEMONSTRACAO),
        ("vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO),
        ("contadora@lancheriadoze.test", "senha-forte-123"),
    ] {
        let pessoa = entrar(&app, email, senha).await;
        app.get("/pix")
            .with_cookies_from(&pessoa)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Pix/Edit")
            .equals("pix.chave", "lo**********br")
            .equals("pix.recebedor", "Lancheria do Ze")
            .equals("pode_alterar", false);
        app.put("/pix")
            .with_cookies_from(&pessoa)
            .json(&pix("cpf", "529.982.247-25", senha))
            .await
            .assert_forbidden();
    }
    assert_eq!(
        salvo(loja).await?.and_then(|(_, _, chave)| chave),
        Some("loja@ze.com.br".to_string())
    );
    fila.assert_queued_times::<ChavePixAlterada>(1);
    Ok(())
}

// CA6: o modo é escolhido na mesma tela; o modo automático não pede chave.
#[laravel::test]
async fn modo_escolhido_na_mesma_tela(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let _fila = mail::fake();
    let loja = loja_do_ze().await?;
    let ze = entrar(&app, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO).await;

    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&json!({ "modo": "outro", "senha": SENHA_DEMONSTRACAO }))
        .await
        .assert_invalid_messages(&[("modo", "Escolha o modo do Pix.")]);
    app.put("/pix")
        .with_cookies_from(&ze)
        .json(&json!({ "modo": "automatico", "senha": SENHA_DEMONSTRACAO }))
        .await
        .assert_redirect_to("/pix");
    assert_eq!(salvo(loja).await?, Some(("automatico".to_string(), None, None)));
    Ok(())
}
