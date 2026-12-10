// H70 a H73: mesas, garçom, comanda por pessoa e divisão da conta (RF-16).

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

/// Lancheria do Zé com o módulo mesa ligado ou desligado.
async fn modulo_mesa(mesa: bool) -> laravel::Result<i64> {
    let ze = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET modulos = modulos || jsonb_build_object('mesa', {mesa})"
        )
        .update()
        .await
    })
    .await?;
    Ok(ze)
}

async fn cadastrar(app: &Application, sessao: &TestResponse, nome: &str) -> TestResponse {
    app.post("/mesas")
        .with_cookies_from(sessao)
        .header("referer", "/mesas")
        .json(&json!({ "nome": nome }))
        .await
}

fn mesa_do_mapa(mesas: &Value, nome: &str) -> Value {
    mesas
        .as_array()
        .unwrap()
        .iter()
        .find(|mesa| mesa["nome"] == nome)
        .cloned()
        .unwrap()
}

// H70 CA1: com o módulo ligado, a loja cadastra mesas e o mapa mostra livre ou ocupada.
#[laravel::test]
async fn loja_cadastra_mesas_e_o_mapa_mostra_livre_ou_ocupada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    modulo_mesa(true).await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    cadastrar(&app, &gerente, "1").await.assert_redirect();
    cadastrar(&app, &gerente, "2").await.assert_redirect();
    cadastrar(&app, &gerente, " 2 ").await.assert_invalid(&["nome"]);
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    cadastrar(&app, &vendedor, "3").await.assert_forbidden();

    let mapa = app.get("/mesas").with_cookies_from(&vendedor).await;
    let pagina = mapa.assert_inertia();
    pagina.component("Mesas/Index").has_count("mesas", 2);
    let pagina = pagina.prop("mesas").cloned().unwrap();
    let um = mesa_do_mapa(&pagina, "1");
    assert_eq!(um["ocupada"], false);

    app.post(&format!("/mesas/{}/abertura", um["id"]))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .await
        .assert_redirect();
    let pagina = app
        .get("/mesas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .prop("mesas")
        .cloned()
        .unwrap();
    assert_eq!(mesa_do_mapa(&pagina, "1")["ocupada"], true);
    assert_eq!(mesa_do_mapa(&pagina, "2")["ocupada"], false);
    Ok(())
}

// H70 CA2: mesa ocupada não abre de novo; módulo desligado recusa as rotas.
#[laravel::test]
async fn mesa_ocupada_nao_abre_de_novo_e_modulo_desligado_recusa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = modulo_mesa(true).await?;
    let mesa = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({ze}, '7', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let abrir = async || {
        app.post(&format!("/mesas/{mesa}/abertura"))
            .with_cookies_from(&vendedor)
            .header("referer", "/mesas")
            .await
    };
    // Loja fechada não recebe cliente novo na mesa.
    let fechar_a_loja = async |aberta: bool| {
        em_loja(ze, async |tx| {
            db::query!(
                tx,
                "UPDATE configuracoes_loja SET abertura = 'manual', aberta_agora = {aberta}"
            )
            .update()
            .await
        })
        .await
    };
    fechar_a_loja(false).await?;
    abrir().await.assert_invalid(&["mesa"]);
    fechar_a_loja(true).await?;
    abrir().await.assert_redirect();
    abrir().await.assert_invalid(&["mesa"]);
    let abertas = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(*) FROM comandas WHERE fechada_em IS NULL")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(abertas, Some(1));

    modulo_mesa(false).await?;
    app.get("/mesas").with_cookies_from(&vendedor).await.assert_not_found();
    abrir().await.assert_not_found();
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    cadastrar(&app, &gerente, "8").await.assert_not_found();
    Ok(())
}

/// Mesa "5" aberta na Lancheria do Zé com o módulo ligado: (loja, mesa, comanda da mesa).
async fn mesa_aberta(app: &Application, vendedor: &TestResponse) -> laravel::Result<(i64, i64, i64)> {
    let ze = modulo_mesa(true).await?;
    let mesa = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({ze}, '5', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    app.post(&format!("/mesas/{mesa}/abertura"))
        .with_cookies_from(vendedor)
        .header("referer", "/mesas")
        .await
        .assert_redirect();
    let comanda = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM comandas WHERE mesa_id = {mesa}")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    Ok((ze, mesa, comanda))
}

/// X-Salada "Ao ponto" com o catálogo atual: (versão, produto, preço, opção).
async fn x_salada(app: &Application, vendedor: &TestResponse, mesa: i64) -> (i64, i64, i64, i64) {
    let pagina = app
        .get(&format!("/mesas/{mesa}"))
        .with_cookies_from(vendedor)
        .await
        .assert_inertia();
    let catalogo = pagina.prop("catalogo").cloned().unwrap();
    let produto = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "X-Salada")
        .unwrap()
        .clone();
    let id = produto["id"].as_i64().unwrap();
    let ponto = catalogo["grupos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|grupo| grupo["produto_id"] == id && grupo["nome"] == "Ponto da carne")
        .unwrap()["opcoes"][1]["id"]
        .as_i64()
        .unwrap();
    (
        catalogo["versao"].as_i64().unwrap(),
        id,
        produto["preco_centavos"].as_i64().unwrap(),
        ponto,
    )
}

async fn lancar(
    app: &Application,
    sessao: &TestResponse,
    comanda: i64,
    versao: i64,
    produto: i64,
    preco: i64,
    opcoes: &[i64],
) -> TestResponse {
    app.post(&format!("/comandas/{comanda}/lancamentos"))
        .with_cookies_from(sessao)
        .header("referer", "/mesas")
        .json(&json!({
            "catalogo_versao": versao, "total_centavos": preco,
            "itens": [{ "produto_id": produto, "quantidade": 1, "preco_centavos": preco, "opcoes": opcoes }],
        }))
        .await
}

// H71 CA1 e CA2: o garçom lança itens com opções na comanda da mesa; a cozinha recebe a comanda.
#[laravel::test]
async fn garcom_lanca_itens_e_a_cozinha_recebe(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (ze, mesa, comanda) = mesa_aberta(&app, &vendedor).await?;
    let (versao, produto, preco, ponto) = x_salada(&app, &vendedor, mesa).await;

    lancar(&app, &vendedor, comanda, versao, produto, preco, &[])
        .await
        .assert_invalid(&["itens"]);
    lancar(&app, &vendedor, comanda, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();

    let (canal, mesa_ou_comanda, ligada, cozinha) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT v.canal, v.mesa_ou_comanda, v.comanda_id,
                    (SELECT count(*) FROM documentos_impressao d WHERE d.tipo = 'comanda_cozinha' AND d.conteudo LIKE '%Mesa 5%')
             FROM vendas v WHERE v.canal = 'mesa'"
        )
        .select_as::<(String, Option<String>, Option<i64>, i64)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!(
        (canal.as_str(), mesa_ou_comanda.as_deref(), ligada),
        ("mesa", Some("Mesa 5"), Some(comanda))
    );
    assert!(cozinha >= 1);
    app.get("/cozinha")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("pedidos.0.numero", "M1");
    app.get(&format!("/mesas/{mesa}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("comandas.0.itens.0.nome", "X-Salada")
        .equals("comandas.0.total_centavos", preco);
    Ok(())
}

// H72 CA1: a comanda é da mesa ou de uma pessoa identificada nela.
#[laravel::test]
async fn comanda_da_mesa_ou_da_pessoa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (ze, mesa, da_mesa) = mesa_aberta(&app, &vendedor).await?;
    app.post(&format!("/mesas/{mesa}/comandas"))
        .with_cookies_from(&vendedor)
        .header("referer", &format!("/mesas/{mesa}"))
        .json(&json!({ "pessoa": "Ana" }))
        .await
        .assert_redirect();
    let da_ana = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT id FROM comandas WHERE pessoa = 'Ana'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    let (versao, produto, preco, ponto) = x_salada(&app, &vendedor, mesa).await;
    lancar(&app, &vendedor, da_mesa, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();
    lancar(&app, &vendedor, da_ana, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();

    let pagina = app
        .get(&format!("/mesas/{mesa}"))
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia();
    pagina
        .has_count("comandas", 2)
        .equals("comandas.0.pessoa", Value::Null)
        .equals("comandas.1.pessoa", "Ana")
        .has_count("comandas.0.itens", 1)
        .has_count("comandas.1.itens", 1);
    let identificacoes = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT mesa_ou_comanda FROM vendas WHERE canal = 'mesa' ORDER BY id"
        )
        .select_as::<(String,)>()
        .await
    })
    .await?;
    assert_eq!(identificacoes, [("Mesa 5".to_string(),), ("Mesa 5 Ana".to_string(),)]);

    // Mesa livre não ganha comanda de pessoa.
    let livre = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({ze}, '6', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    app.post(&format!("/mesas/{livre}/comandas"))
        .with_cookies_from(&vendedor)
        .header("referer", "/mesas")
        .json(&json!({ "pessoa": "Bia" }))
        .await
        .assert_invalid(&["pessoa"]);
    Ok(())
}

// H73 CA3: cada parte é recebida pelas regras do RF-10; a mesa libera quando tudo é pago.
#[laravel::test]
async fn conta_paga_em_partes_libera_a_mesa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (ze, mesa, comanda) = mesa_aberta(&app, &vendedor).await?;
    let (versao, produto, preco, ponto) = x_salada(&app, &vendedor, mesa).await;
    lancar(&app, &vendedor, comanda, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();
    lancar(&app, &vendedor, comanda, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();
    let total = 2 * preco;

    let pagar = async |dados: Value| {
        app.post(&format!("/mesas/{mesa}/pagamentos"))
            .with_cookies_from(&vendedor)
            .header("referer", &format!("/mesas/{mesa}"))
            .json(&dados)
            .await
    };
    // Sem caixa aberto neste aparelho, nada é registrado.
    pagar(json!({ "aparelho": "M5X1", "forma": "dinheiro", "valor_centavos": preco }))
        .await
        .assert_invalid(&["valor_centavos"]);

    app.post("/caixas")
        .with_cookies_from(&vendedor)
        .json(&json!({ "aparelho": "M5X1", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect();
    // Valor acima do que falta é recusado.
    pagar(json!({ "aparelho": "M5X1", "forma": "dinheiro", "valor_centavos": total + 1 }))
        .await
        .assert_invalid(&["valor_centavos"]);
    // Dinheiro recebido abaixo da parte é recusado (o caixa não fecha com falta escondida).
    pagar(json!({ "aparelho": "M5X1", "forma": "dinheiro", "valor_centavos": preco, "recebido_centavos": preco - 1 }))
        .await
        .assert_invalid_messages(&[("valor_centavos", "O valor recebido em dinheiro não cobre a parte.")]);

    // Duas partes iguais: a primeira em dinheiro com troco, atravessando as duas vendas.
    let partes = app::mesas::dividir_igual(total, 2);
    let primeira = partes[0] + 300;
    pagar(
        json!({ "aparelho": "M5X1", "forma": "dinheiro", "valor_centavos": primeira,
                  "recebido_centavos": primeira + 500 }),
    )
    .await
    .assert_redirect_contains(&format!("/mesas/{mesa}"));
    let ocupada = app
        .get("/mesas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .prop("mesas")
        .cloned()
        .unwrap();
    assert_eq!(mesa_do_mapa(&ocupada, "5")["ocupada"], true);

    pagar(
        json!({ "aparelho": "M5X1", "forma": "cartao", "valor_centavos": total - primeira,
                  "cartao_tipo": "debito", "bandeira": "Visa" }),
    )
    .await
    .assert_redirect_contains("/mesas");

    let (pagas, troco, abertas) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT (SELECT count(*) FROM vendas WHERE canal = 'mesa' AND situacao = 'paga'),
                    (SELECT coalesce(sum(troco_centavos), 0)::int8 FROM pagamentos),
                    (SELECT count(*) FROM comandas WHERE fechada_em IS NULL)"
        )
        .select_as::<(i64, i64, i64)>()
        .await
    })
    .await?
    .remove(0);
    assert_eq!((pagas, troco, abertas), (2, 500, 0));
    let livre = app
        .get("/mesas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .prop("mesas")
        .cloned()
        .unwrap();
    assert_eq!(mesa_do_mapa(&livre, "5")["ocupada"], false);
    Ok(())
}

// C-010 (RF-23 CA2): a pré-conta só sai com o documento ativo no balcão, com os itens, o total e o
// que falta pagar.
#[laravel::test]
async fn pre_conta_sai_so_com_o_documento_ativo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (ze, mesa, comanda) = mesa_aberta(&app, &vendedor).await?;
    let (versao, produto, preco, ponto) = x_salada(&app, &vendedor, mesa).await;
    lancar(&app, &vendedor, comanda, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();
    let pre_contas = async || -> laravel::Result<Vec<String>> {
        Ok(em_loja(ze, async |tx| {
            db::query!(tx, "SELECT conteudo FROM documentos_impressao WHERE tipo = 'pre_conta'")
                .select_as::<(String,)>()
                .await
        })
        .await?
        .into_iter()
        .map(|(conteudo,)| conteudo)
        .collect())
    };

    app.post(&format!("/mesas/{mesa}/pre-conta"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to(&format!("/mesas/{mesa}"));
    assert!(pre_contas().await?.is_empty(), "desligada não imprime");

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.put("/documentos-ativos")
        .with_cookies_from(&dono)
        .json(&json!({ "documentos": ["pre_conta"] }))
        .await
        .assert_redirect();
    app.post(&format!("/mesas/{mesa}/pre-conta"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to(&format!("/mesas/{mesa}"));
    let impressas = pre_contas().await?;
    assert_eq!(impressas.len(), 1);
    let total = app::vendas::reais(preco);
    for trecho in [
        "PRÉ-CONTA - Mesa 5".to_string(),
        "1x X-Salada".to_string(),
        format!("Total: {total}"),
        format!("Falta pagar: {total}"),
    ] {
        assert!(impressas[0].contains(&trecho), "{trecho} em {}", impressas[0]);
    }
    Ok(())
}

// Revisão da F11: mesa aberta sem nada pendente é liberada sem pagamento; com venda pendente, recusa.
#[laravel::test]
async fn mesa_sem_pendencia_e_liberada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let (_, mesa, comanda) = mesa_aberta(&app, &vendedor).await?;
    let (versao, produto, preco, ponto) = x_salada(&app, &vendedor, mesa).await;
    lancar(&app, &vendedor, comanda, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();
    let liberar = async || {
        app.post(&format!("/mesas/{mesa}/liberacao"))
            .with_cookies_from(&vendedor)
            .header("referer", &format!("/mesas/{mesa}"))
            .await
    };
    liberar().await.assert_invalid_messages(&[(
        "valor_centavos",
        format!("Falta pagar {}.", app::vendas::reais(preco)).as_str(),
    )]);

    let (_, livre, _) = {
        let outra = app
            .post("/mesas")
            .with_cookies_from(&entrar(&app, "proprietario@lancheriadoze.test").await)
            .header("referer", "/mesas")
            .json(&json!({ "nome": "6" }))
            .await;
        outra.assert_redirect();
        let mapa = app.get("/mesas").with_cookies_from(&vendedor).await.assert_inertia();
        let seis = mesa_do_mapa(mapa.prop("mesas").unwrap(), "6")["id"].as_i64().unwrap();
        app.post(&format!("/mesas/{seis}/abertura"))
            .with_cookies_from(&vendedor)
            .header("referer", "/mesas")
            .await
            .assert_redirect();
        ((), seis, ())
    };
    app.post(&format!("/mesas/{livre}/liberacao"))
        .with_cookies_from(&vendedor)
        .await
        .assert_redirect_to("/mesas");
    let mapa = app.get("/mesas").with_cookies_from(&vendedor).await.assert_inertia();
    assert_eq!(mesa_do_mapa(mapa.prop("mesas").unwrap(), "6")["ocupada"], false);
    assert_eq!(mesa_do_mapa(mapa.prop("mesas").unwrap(), "5")["ocupada"], true);
    Ok(())
}

// H125: o dono liga a taxa de serviço e escolhe a porcentagem; ela entra na conta da mesa; se o
// cliente não aceitar, sai daquela conta (antes de receber) e pode voltar.
#[laravel::test]
async fn taxa_de_servico_entra_na_conta_e_o_cliente_pode_recusar(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let taxa = async |sessao: &TestResponse, percentual: f64| {
        app.put("/configuracoes/taxa-de-servico")
            .with_cookies_from(sessao)
            .header("referer", "/configuracoes")
            .json(&json!({ "percentual": percentual }))
            .await
    };
    let (_, mesa, comanda) = mesa_aberta(&app, &vendedor).await?;
    taxa(&vendedor, 10.0).await.assert_forbidden();
    taxa(&dono, 31.0).await.assert_invalid(&["percentual"]);
    // A taxa fica nas Configurações, junto com as outras parametrizações da loja.
    taxa(&dono, 10.0).await.assert_redirect_to("/configuracoes");
    app.get("/configuracoes")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("taxa_de_servico", 10.0);

    let (versao, produto, preco, ponto) = x_salada(&app, &vendedor, mesa).await;
    let servico = (preco as f64 * 0.1).round() as i64;
    lancar(&app, &vendedor, comanda, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();
    let conta = async || {
        app.get(&format!("/mesas/{mesa}"))
            .with_cookies_from(&vendedor)
            .await
            .assert_inertia()
            .prop("comandas.0")
            .cloned()
            .unwrap()
    };
    let com_taxa = conta().await;
    assert_eq!(
        (
            com_taxa["taxa_servico_centavos"].as_i64(),
            com_taxa["total_centavos"].as_i64()
        ),
        (Some(servico), Some(preco + servico))
    );

    // O cliente não aceita: a taxa sai, e o que for lançado depois também vem sem.
    let recusa = format!("/comandas/{comanda}/recusa-da-taxa");
    app.post(&recusa)
        .with_cookies_from(&vendedor)
        .header("referer", &format!("/mesas/{mesa}"))
        .await
        .assert_redirect_to(&format!("/mesas/{mesa}"));
    lancar(&app, &vendedor, comanda, versao, produto, preco, &[ponto])
        .await
        .assert_redirect();
    let sem_taxa = conta().await;
    assert_eq!(
        (
            sem_taxa["sem_taxa_de_servico"].as_bool(),
            sem_taxa["total_centavos"].as_i64()
        ),
        (Some(true), Some(2 * preco))
    );
    // Mudou de ideia: a taxa volta nas duas vendas, com a porcentagem de quando foram lançadas,
    // mesmo que o dono tenha mudado a da loja no meio.
    taxa(&dono, 20.0).await.assert_redirect_to("/configuracoes");
    app.delete(&recusa)
        .with_cookies_from(&vendedor)
        .header("referer", &format!("/mesas/{mesa}"))
        .await
        .assert_redirect();
    assert_eq!(conta().await["total_centavos"].as_i64(), Some(2 * (preco + servico)));

    // Com pagamento feito, a taxa não muda; a conta fecha com a taxa.
    app.post("/caixas")
        .with_cookies_from(&vendedor)
        .json(&json!({ "aparelho": "M5X1", "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect();
    let pagar = async |valor: i64| {
        app.post(&format!("/mesas/{mesa}/pagamentos"))
            .with_cookies_from(&vendedor)
            .header("referer", &format!("/mesas/{mesa}"))
            .json(&json!({ "aparelho": "M5X1", "forma": "cartao", "valor_centavos": valor,
                           "cartao_tipo": "debito", "bandeira": "Visa" }))
            .await
    };
    pagar(preco).await.assert_redirect_contains(&format!("/mesas/{mesa}"));
    // Liberar a mesa cobra também a taxa que falta.
    app.post(&format!("/mesas/{mesa}/liberacao"))
        .with_cookies_from(&vendedor)
        .header("referer", &format!("/mesas/{mesa}"))
        .await
        .assert_invalid(&["valor_centavos"]);
    app.post(&recusa)
        .with_cookies_from(&vendedor)
        .header("referer", &format!("/mesas/{mesa}"))
        .await
        .assert_invalid(&["comanda"]);
    pagar(2 * (preco + servico) - preco).await.assert_redirect_to("/mesas");
    Ok(())
}
