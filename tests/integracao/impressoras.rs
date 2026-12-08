// H41: impressoras e pontos de impressão (RF-06 CA1 e CA3, RN-14).

use crate::comum;

use app::impressao::impressora_do_documento;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

async fn loja(nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn impressora(loja: i64, nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT id FROM impressoras WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("impressora"))
}

// CA1: impressora com nome, conexão, endereço e largura; valores fora do permitido não entram.
#[laravel::test]
async fn impressora_tem_nome_conexao_endereco_e_largura(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    app.post("/impressoras")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Caixa", "conexao": "bluetooth", "endereco": "x", "largura_mm": 58 }))
        .await
        .assert_invalid_messages(&[("conexao", "Escolha USB ou rede.")]);
    app.post("/impressoras")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Caixa", "conexao": "usb", "endereco": "/dev/usb/lp0", "largura_mm": 76 }))
        .await
        .assert_invalid_messages(&[("largura_mm", "A largura é 58 ou 80 mm.")]);
    app.post("/impressoras")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Caixa", "conexao": "usb", "endereco": "", "largura_mm": 58 }))
        .await
        .assert_invalid(&["endereco"]);

    app.post("/impressoras")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": " Caixa ", "conexao": "usb", "endereco": "/dev/usb/lp0", "largura_mm": 58 }))
        .await
        .assert_redirect_to("/impressoras");
    app.post("/impressoras")
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Caixa", "conexao": "rede", "endereco": "192.168.0.9", "largura_mm": 80 }))
        .await
        .assert_invalid_messages(&[("nome", "Já existe uma impressora com esse nome.")]);
    let caixa = impressora(ze, "Caixa").await?;
    app.put(&format!("/impressoras/{caixa}"))
        .with_cookies_from(&gerente)
        .json(&json!({ "nome": "Caixa", "conexao": "rede", "endereco": "192.168.0.20", "largura_mm": 80 }))
        .await
        .assert_redirect_to("/impressoras");

    app.get("/impressoras")
        .with_cookies_from(&gerente)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Impressoras/Index")
        .has_count("impressoras", 1)
        .equals("impressoras.0.nome", "Caixa")
        .equals("impressoras.0.conexao", "rede")
        .equals("impressoras.0.endereco", "192.168.0.20")
        .equals("impressoras.0.largura_mm", 80);
    Ok(())
}

// CA2: cada ponto usa uma impressora; o cupom fiscal vai para a térmica do caixa. Impressora de outra
// loja não serve.
#[laravel::test]
async fn ponto_usa_uma_impressora_e_o_cupom_fiscal_vai_para_o_caixa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let centro = loja("Hamburgueria Centro").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    for (nome, largura) in [("Térmica do caixa", 80), ("Térmica da cozinha", 58)] {
        app.post("/impressoras")
            .with_cookies_from(&dono)
            .json(&json!({ "nome": nome, "conexao": "rede", "endereco": "192.168.0.30", "largura_mm": largura }))
            .await
            .assert_redirect_to("/impressoras");
    }
    let do_caixa = impressora(ze, "Térmica do caixa").await?;
    let da_cozinha = impressora(ze, "Térmica da cozinha").await?;
    let de_outra_loja = em_loja(centro, async |tx| {
        db::query!(
            tx,
            "INSERT INTO impressoras (tenant_id, nome, conexao, endereco, largura_mm, created_at, updated_at)
             VALUES ({centro}, 'Do Centro', 'usb', '/dev/usb/lp0', 80, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("impressora do Centro");

    app.put("/pontos-de-impressao")
        .with_cookies_from(&dono)
        .json(&json!({ "caixa": de_outra_loja }))
        .await
        .assert_invalid_messages(&[("caixa", "Escolha uma impressora desta loja.")]);
    app.put("/pontos-de-impressao")
        .with_cookies_from(&dono)
        .json(&json!({ "caixa": do_caixa, "balcao": do_caixa, "cozinha": da_cozinha }))
        .await
        .assert_redirect_to("/impressoras");

    let (fiscal, cozinha, ficha, sem_ponto) = em_loja(ze, async |tx| {
        Ok((
            impressora_do_documento(tx, "cupom_fiscal").await?,
            impressora_do_documento(tx, "comanda_cozinha").await?,
            impressora_do_documento(tx, "ficha").await?,
            impressora_do_documento(tx, "desconhecido").await?,
        ))
    })
    .await?;
    assert_eq!(fiscal, Some((do_caixa, "Térmica do caixa".to_string(), 80)));
    assert_eq!(cozinha, Some((da_cozinha, "Térmica da cozinha".to_string(), 58)));
    assert_eq!(ficha.map(|(id, _, _)| id), Some(do_caixa));
    assert_eq!(sem_ponto, None);

    // Tirar a impressora de um ponto deixa o ponto sem impressora.
    app.put("/pontos-de-impressao")
        .with_cookies_from(&dono)
        .json(&json!({ "caixa": do_caixa }))
        .await
        .assert_redirect_to("/impressoras");
    let cozinha = em_loja(ze, async |tx| impressora_do_documento(tx, "comanda_cozinha").await).await?;
    assert_eq!(cozinha, None);
    app.get("/impressoras")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .has_count("pontos", 1)
        .equals("pontos.0.ponto", "caixa");
    Ok(())
}

// CA3: Proprietário e Gerente editam; Vendedor e Contador recebem 403; editar impressora não abre a
// configuração geral.
#[laravel::test]
async fn so_proprietario_e_gerente_editam_impressoras(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    // Contador só desta loja, para entrar direto nela.
    let contador = comum::criar_usuario_com_senha("Carla Contadora", "contadora@lancheriadoze.test").await?;
    let contador_id = contador.id as i64;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({ze}, {contador_id}, (SELECT id FROM perfis WHERE chave = 'contador'), now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    let nova = json!({ "nome": "Balcão", "conexao": "usb", "endereco": "/dev/usb/lp1", "largura_mm": 58 });
    for (email, senha) in [
        ("vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO),
        ("contadora@lancheriadoze.test", "senha-forte-123"),
    ] {
        let pessoa = app.post("/login").form([("email", email), ("password", senha)]).await;
        app.get("/impressoras")
            .with_cookies_from(&pessoa)
            .await
            .assert_forbidden();
        app.post("/impressoras")
            .with_cookies_from(&pessoa)
            .json(&nova)
            .await
            .assert_forbidden();
        app.put("/pontos-de-impressao")
            .with_cookies_from(&pessoa)
            .json(&json!({}))
            .await
            .assert_forbidden();
    }
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.get("/impressoras").with_cookies_from(&gerente).await.assert_ok();
    app.get("/configuracoes")
        .with_cookies_from(&gerente)
        .await
        .assert_forbidden();
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.post("/impressoras")
        .with_cookies_from(&dono)
        .json(&nova)
        .await
        .assert_redirect_to("/impressoras");

    // Editar a impressora: Vendedor recebe 403; impressora de outra loja é 404 e não muda.
    let balcao = impressora(ze, "Balcão").await?;
    let alterada = json!({ "nome": "Balcão 2", "conexao": "rede", "endereco": "192.168.0.40", "largura_mm": 80 });
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.put(&format!("/impressoras/{balcao}"))
        .with_cookies_from(&vendedor)
        .json(&alterada)
        .await
        .assert_forbidden();
    let centro = loja("Hamburgueria Centro").await?;
    let do_centro = em_loja(centro, async |tx| {
        db::query!(
            tx,
            "INSERT INTO impressoras (tenant_id, nome, conexao, endereco, largura_mm, created_at, updated_at)
             VALUES ({centro}, 'Do Centro', 'usb', '/dev/usb/lp0', 80, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .expect("impressora do Centro");
    app.put(&format!("/impressoras/{do_centro}"))
        .with_cookies_from(&dono)
        .json(&alterada)
        .await
        .assert_not_found();
    let nomes = em_loja(centro, async |tx| {
        db::query!(tx, "SELECT nome FROM impressoras")
            .select_as::<(String,)>()
            .await
    })
    .await?;
    assert_eq!(nomes, vec![("Do Centro".to_string(),)]);
    let nomes = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT nome FROM impressoras ORDER BY nome")
            .select_as::<(String,)>()
            .await
    })
    .await?;
    assert_eq!(nomes, vec![("Balcão".to_string(),)], "o 404 e o 403 não alteram nada");
    Ok(())
}
