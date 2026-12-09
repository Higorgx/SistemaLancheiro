// H19: perfis padrão e matriz de permissões no servidor (RF-19 CA1, RNF-03).

use app::acesso::perfil_na_loja;
use app::lojas::{self, Cadastro, NovaLoja};
use app::models::{Modelo, PERFIS_PADRAO};
use app::permissoes::{Permissao, Permissao::*, da_matriz};
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::hash::Password;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

// Linhas da matriz de docs/requisitos.md, na ordem Proprietário, Gerente, Vendedor, Contador.
const MATRIZ: &[(Permissao, [bool; 4])] = &[
    (Assinatura, [true, false, false, false]),
    (Configuracao, [true, false, false, false]),
    (Impressoras, [true, true, false, false]),
    (PixAlterar, [true, false, false, false]),
    (DadosFiscaisEditar, [true, false, false, false]),
    (UsuariosGerenciar, [true, false, false, false]),
    (VendedoresGerenciar, [true, true, false, false]),
    (LucroVer, [true, false, false, false]),
    (VendasVerTodas, [true, true, false, true]),
    (VendasCriar, [true, true, true, false]),
    (CaixaOperar, [true, true, true, false]),
    (ProdutosVer, [true, true, true, true]),
    (ProdutosEditar, [true, true, false, false]),
    (EstoqueVer, [true, true, false, true]),
    (EstoqueEditar, [true, true, false, false]),
    (FinanceiroVer, [true, true, false, true]),
    (FinanceiroLancar, [true, true, false, false]),
    (FiscalEmitir, [true, true, true, false]),
    (FiscalCancelar, [true, true, false, false]),
    (FiscalExportar, [true, true, false, true]),
    (Desconto, [true, true, true, false]),
    (Cancelar, [true, true, false, false]),
    (Estornar, [true, true, false, false]),
    (Reabrir, [true, true, false, false]),
    (Reimprimir, [true, true, true, false]),
    (RelatoriosVer, [true, true, true, true]),
    (RelatoriosExportar, [true, true, false, true]),
];

// Unidade: cada perfil padrão tem exatamente as permissões da matriz; chave desconhecida, nenhuma.
#[test]
fn cada_perfil_padrao_segue_a_matriz() {
    for (coluna, (chave, _)) in PERFIS_PADRAO.iter().enumerate() {
        let esperadas: Vec<Permissao> = MATRIZ
            .iter()
            .filter(|(_, perfis)| perfis[coluna])
            .map(|(permissao, _)| *permissao)
            .collect();
        assert_eq!(da_matriz(chave), esperadas.as_slice(), "{chave}");
    }
    assert!(da_matriz("cozinheiro").is_empty());
}

// CA1: loja nova tem os quatro perfis padrão, e o dono fica com as permissões de Proprietário.
#[laravel::test]
async fn loja_nova_tem_os_quatro_perfis_com_a_matriz(_app: Application) -> laravel::Result<()> {
    let senha = Password::from("senha-da-loja".to_string());
    let Cadastro::Criada { usuario, loja } = lojas::criar(NovaLoja {
        nome_pessoa: "Dona",
        email: "dona@loja.test",
        senha: &senha,
        nome_loja: "Loja nova",
        modelo: Modelo::BalcaoMesas,
    })
    .await?
    else {
        panic!("cadastro recusado");
    };

    let id = loja.id;
    let chaves = em_loja(id, async |tx| {
        db::query!(tx, "SELECT chave FROM perfis ORDER BY id")
            .select_as::<(String,)>()
            .await
    })
    .await?;
    let chaves: Vec<String> = chaves.into_iter().map(|(chave,)| chave).collect();
    assert_eq!(chaves, PERFIS_PADRAO.map(|(chave, _)| chave.to_string()));

    let perfil = perfil_na_loja(id, usuario.id as i64).await?.expect("vínculo do dono");
    assert_eq!(perfil.permissoes(), da_matriz("proprietario"));

    Ok(())
}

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

async fn sessoes(app: &Application) -> laravel::Result<Vec<(&'static str, TestResponse)>> {
    let ze = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja do Zé");
    let contador = entrar(app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    Ok(vec![
        ("proprietario", entrar(app, "proprietario@lancheriadoze.test").await),
        ("gerente", entrar(app, "gerente@lancheriadoze.test").await),
        ("vendedor", entrar(app, "vendedor@lancheriadoze.test").await),
        ("contador", contador),
    ])
}

// CA2: toda rota de loja confere a permissão no servidor; sem ela, 403 sem os dados da tela.
#[laravel::test]
async fn cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    for (chave, sessao) in sessoes(&app).await? {
        let pode = |permissao: Permissao| da_matriz(chave).contains(&permissao);

        let painel = app.get("/").with_cookies_from(&sessao).await;
        painel.assert_ok();

        let pdv = app.get("/pdv").with_cookies_from(&sessao).await;
        if pode(VendasCriar) {
            pdv.assert_ok();
        } else {
            pdv.assert_forbidden();
        }

        let configuracoes = app.get("/configuracoes").with_cookies_from(&sessao).await;
        if pode(Configuracao) {
            configuracoes.assert_ok().assert_see("\"modelo\"");
        } else {
            // `auth.modulos` é prop de todas as páginas (o menu usa); o que só a Configuração traz é o
            // modelo e o telefone da loja.
            configuracoes
                .assert_forbidden()
                .assert_dont_see("\"modelo\"")
                .assert_dont_see("telefone");
        }

        let alterar = app
            .put("/configuracoes")
            .with_cookies_from(&sessao)
            .json(&json!({ "nome": "Lancheria do Zé", "modulos": app::models::Modulos::default() }))
            .await;
        let modelo = app
            .post("/configuracoes/modelo")
            .with_cookies_from(&sessao)
            .json(&json!({ "modelo": "hamburgueria_completa" }))
            .await;
        if pode(Configuracao) {
            alterar.assert_redirect_to("/configuracoes");
            modelo.assert_redirect_to("/configuracoes");
        } else {
            alterar.assert_forbidden();
            modelo.assert_forbidden();
        }

        let ze = loja_do_ze().await?;
        let evento = json!({
            "id": format!("0195f4a0-0000-7000-8000-00000000000{}", chave.len() % 10),
            "loja": ze,
            "tipo": "venda_criada",
            "aparelho": format!("caixa-{chave}"),
            "sequencia": 1,
            "criado_em": "2026-12-07T21:00:00-03:00",
            "dados": { "numero": "A-0001", "itens": [{ "produto": 1, "quantidade": 2 }] },
        });
        let sincronizar = app
            .post("/sync/eventos")
            .with_cookies_from(&sessao)
            .json(&json!({ "eventos": [evento] }))
            .await;
        if pode(VendasCriar) {
            sincronizar.assert_ok();
        } else {
            sincronizar.assert_forbidden();
        }

        // 403 sem dados: quem não pode abrir a tela recebe a página de erro, nunca as props dela.
        for (rota, permissao, componente) in [
            ("/pdv", VendasCriar, "PDV/Index"),
            ("/configuracoes", Configuracao, "Configuracoes/Edit"),
            ("/usuarios", VendedoresGerenciar, "Usuarios/Index"),
            ("/perfis", UsuariosGerenciar, "Perfis/Index"),
            ("/seguranca", UsuariosGerenciar, "Seguranca/Edit"),
        ] {
            let resposta = app.get(rota).with_cookies_from(&sessao).await;
            if pode(permissao) {
                resposta.assert_ok().assert_inertia().component(componente);
            } else {
                resposta
                    .assert_forbidden()
                    .assert_dont_see(componente)
                    .assert_dont_see("convites")
                    .assert_dont_see("pessoas")
                    .assert_dont_see("segredo");
            }
        }
    }

    Ok(())
}

// CA3: as permissões chegam à página só para esconder botões; a rota continua conferindo.
#[laravel::test]
async fn permissoes_chegam_a_pagina_e_a_rota_confere_mesmo_assim(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;

    app.get("/")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("auth.permissoes", json!(da_matriz("vendedor")));
    // Mesmo pedindo direto o que a página esconde, o servidor recusa.
    app.get("/configuracoes")
        .with_cookies_from(&vendedor)
        .await
        .assert_forbidden();

    Ok(())
}
