// H87: relatório de vendas por canal e forma de pagamento (RF-21 CA1, RNF-09), com canceladas e
// devoluções por canal; o Vendedor vê só as próprias vendas.

use crate::comum;

use app::correcoes::{Acao, Devolvido, Pedido, corrigir};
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

async fn id_de(sql_email: &str) -> laravel::Result<i64> {
    let email = sql_email.to_string();
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap())
}

/// Abre o caixa no aparelho e registra vendas de refrigerante (quantidade, pagamento) no dia 08/12.
async fn vender(
    app: &Application,
    sessao: &TestResponse,
    loja: i64,
    aparelho: &str,
    vendas: &[(i64, Value)],
) -> laravel::Result<i64> {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": aparelho, "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect();
    let catalogo = app.get("/sync/catalogo").with_cookies_from(sessao).await.json();
    let refri = catalogo["produtos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|produto| produto["nome"] == "Refrigerante lata")
        .unwrap()
        .clone();
    let preco = refri["preco_centavos"].as_i64().unwrap();
    let mut eventos = Vec::new();
    for (numero, (quantidade, parte)) in vendas.iter().enumerate() {
        let numero = numero as i64 + 1;
        let venda = format!("0195f4a0-{aparelho}-7000-8000-0000008700{numero:02}");
        let total = quantidade * preco;
        let mut parte = parte.clone();
        parte["valor_centavos"] = json!(total);
        if parte["forma"] == "dinheiro" {
            parte["recebido_centavos"] = json!(total);
        }
        eventos.push(
            json!({ "id": venda, "loja": loja, "tipo": "venda_criada", "aparelho": aparelho,
            "sequencia": numero * 2 - 1, "criado_em": "2026-12-08T20:00:00-03:00",
            "dados": { "numero": format!("{aparelho}-{numero:04}"), "catalogo_versao": catalogo["versao"],
                       "total_centavos": total,
                       "itens": [{ "produto_id": refri["id"], "quantidade": quantidade, "preco_centavos": preco }] } }),
        );
        eventos.push(
            json!({ "id": format!("0195f4a0-{aparelho}-7000-8000-0000008701{numero:02}"), "loja": loja,
            "tipo": "pagamento_registrado", "aparelho": aparelho, "sequencia": numero * 2,
            "criado_em": "2026-12-08T20:00:00-03:00", "dados": { "venda": venda, "partes": [parte] } }),
        );
    }
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": eventos }))
        .await;
    resposta.assert_ok();
    assert!(
        resposta
            .json()
            .as_array()
            .unwrap()
            .iter()
            .all(|resultado| resultado["estado"] == "confirmado"),
        "{:?}",
        resposta.json()
    );
    Ok(preco)
}

#[laravel::test]
async fn relatorio_separa_canais_formas_e_correcoes(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap();
    let dinheiro = json!({ "forma": "dinheiro" });
    let debito = json!({ "forma": "cartao", "cartao_tipo": "debito", "bandeira": "Visa" });
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let preco = vender(
        &app,
        &vendedor,
        loja,
        "A1B2",
        &[(1, dinheiro.clone()), (1, debito), (2, dinheiro.clone())],
    )
    .await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    vender(&app, &gerente, loja, "C3D4", &[(3, dinheiro)]).await?;

    // A primeira do vendedor é cancelada; a terceira devolve uma lata. Uma vira mesa.
    let gerente_id = id_de("gerente@lancheriadoze.test").await?;
    let vendedor_id = id_de("vendedor@lancheriadoze.test").await?;
    let (primeira, terceira, item) = em_loja(loja, async |tx| {
        let ids = db::query!(
            tx,
            "SELECT v.id, (SELECT min(i.id) FROM itens_da_venda i WHERE i.venda_id = v.id) FROM vendas v
             WHERE v.numero IN ('A1B2-0001', 'A1B2-0003') ORDER BY v.numero"
        )
        .select_as::<(i64, i64)>()
        .await?;
        db::query!(tx, "UPDATE vendas SET canal = 'mesa' WHERE numero = 'C3D4-0001'")
            .update()
            .await?;
        Ok((ids[0].0, ids[1].0, ids[1].1))
    })
    .await?;
    for (venda, acao, itens) in [
        (primeira, Acao::Cancelamento, vec![]),
        (
            terceira,
            Acao::Devolucao,
            vec![Devolvido {
                item_id: item,
                quantidade: 1,
            }],
        ),
    ] {
        corrigir(Pedido {
            loja,
            venda_id: venda,
            acao,
            motivo: "Cliente desistiu",
            usuario_id: vendedor_id,
            autorizador_id: gerente_id,
            itens: &itens,
        })
        .await?
        .unwrap();
    }

    let pagina = app
        .get("/relatorios/vendas?de=2026-12-08&ate=2026-12-08")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia();
    pagina
        .component("Relatorios/Vendas")
        .equals("so_as_minhas", false)
        .has_count("canais", 2)
        .equals("canais.0.canal", "balcao")
        .equals("canais.0.vendas", 2)
        .equals("canais.0.total_centavos", 3 * preco)
        .equals("canais.0.canceladas", 1)
        .equals("canais.0.canceladas_centavos", preco)
        .equals("canais.0.devolvido_centavos", preco)
        .equals("canais.1.canal", "mesa")
        .equals("canais.1.total_centavos", 3 * preco)
        .has_count("modalidades", 2)
        .equals("modalidades.0.modalidade", "balcao")
        .equals("modalidades.0.vendas", 2)
        .equals("modalidades.1.modalidade", "mesa")
        .has_count("formas", 2)
        .equals("formas.0.forma", "cartao_debito")
        .equals("formas.0.total_centavos", preco)
        .equals("formas.1.forma", "dinheiro")
        .equals("formas.1.pagamentos", 2)
        .equals("formas.1.total_centavos", 5 * preco);

    // CA3: o Vendedor vê só as dele.
    app.get("/relatorios/vendas?de=2026-12-08&ate=2026-12-08")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .equals("so_as_minhas", true)
        .has_count("canais", 1)
        .equals("canais.0.canal", "balcao")
        .equals("formas.1.total_centavos", 2 * preco);
    Ok(())
}

async fn loja_do_ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .unwrap())
}

// H89 (RF-21 CA3, RN-13): Proprietário vê CMV e margem; Gerente só com a liberação dele; Vendedor e
// Contador nunca, nem nas props.
#[laravel::test]
async fn cmv_e_margem_so_com_liberacao(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    // Cada refrigerante gasta uma lata de R$ 1,50 do estoque.
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "WITH lata AS (
                 INSERT INTO insumos (tenant_id, nome, unidade, custo_medio_centavos, saldo, created_at, updated_at)
                 VALUES ({loja}, 'Lata', 'un', 150, 100, now(), now()) RETURNING id)
             INSERT INTO itens_da_ficha (tenant_id, produto_id, insumo_id, quantidade, created_at, updated_at)
             SELECT {loja}, p.id, lata.id, 1, now(), now() FROM produtos p, lata WHERE p.nome = 'Refrigerante lata'"
        )
        .statement()
        .await
    })
    .await?;
    let dinheiro = json!({ "forma": "dinheiro" });
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let preco = vender(&app, &vendedor, loja, "A1B2", &[(1, dinheiro.clone()), (2, dinheiro)]).await?;
    let rota = "/relatorios/vendas?de=2026-12-08&ate=2026-12-08";

    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get(rota)
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("margem.receita_centavos", 3 * preco)
        .equals("margem.cmv_centavos", 450)
        .equals("margem.margem_centavos", 3 * preco - 450)
        .equals("margem_liberada_ao_gerente", false);

    // A lata encarece; a devolução de uma lata volta pelo custo da baixa (R$ 1,50), não pelo de hoje.
    let (venda, item) = em_loja(loja, async |tx| {
        db::query!(tx, "UPDATE insumos SET custo_medio_centavos = 300 WHERE nome = 'Lata'")
            .update()
            .await?;
        Ok(db::query!(
            tx,
            "SELECT v.id, i.id FROM vendas v JOIN itens_da_venda i ON i.venda_id = v.id WHERE v.numero = 'A1B2-0002'"
        )
        .select_as::<(i64, i64)>()
        .await?
        .remove(0))
    })
    .await?;
    let gerente_id = id_de("gerente@lancheriadoze.test").await?;
    corrigir(Pedido {
        loja,
        venda_id: venda,
        acao: Acao::Devolucao,
        motivo: "Lata amassada",
        usuario_id: gerente_id,
        autorizador_id: gerente_id,
        itens: &[Devolvido {
            item_id: item,
            quantidade: 1,
        }],
    })
    .await?
    .unwrap();
    app.get(rota)
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("margem.receita_centavos", 2 * preco)
        .equals("margem.cmv_centavos", 300);

    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let sem_margem = |pagina: &laravel::inertia::AssertablePage| {
        assert!(pagina.prop("margem").is_none() && pagina.prop("margem_liberada_ao_gerente").is_none());
    };
    sem_margem(&app.get(rota).with_cookies_from(&gerente).await.assert_inertia());
    app.put("/relatorios/margem-do-gerente")
        .with_cookies_from(&gerente)
        .json(&json!({ "liberada": true }))
        .await
        .assert_forbidden();

    app.put("/relatorios/margem-do-gerente")
        .with_cookies_from(&dono)
        .json(&json!({ "liberada": true }))
        .await
        .assert_redirect();
    let pagina = app.get(rota).with_cookies_from(&gerente).await.assert_inertia();
    pagina.equals("margem.cmv_centavos", 300);
    assert!(pagina.prop("margem_liberada_ao_gerente").is_none());

    // Retirar a liberação vale na hora; ligar e desligar ficam na auditoria.
    app.put("/relatorios/margem-do-gerente")
        .with_cookies_from(&dono)
        .json(&json!({ "liberada": false }))
        .await
        .assert_redirect();
    sem_margem(&app.get(rota).with_cookies_from(&gerente).await.assert_inertia());
    let dono_id = id_de("proprietario@lancheriadoze.test").await?;
    let auditadas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT count(*) FROM auditorias WHERE acao = 'margem_do_gerente' AND usuario_id = {dono_id}"
        )
        .scalar::<i64>()
        .await
    })
    .await?;
    assert_eq!(auditadas, Some(2));

    sem_margem(&app.get(rota).with_cookies_from(&vendedor).await.assert_inertia());
    let contadora = entrar_como_contadora(&app, loja).await?;
    sem_margem(&app.get(rota).with_cookies_from(&contadora).await.assert_inertia());
    Ok(())
}

/// Contadora vinculada à loja pelo perfil padrão "contador" (o seeder não cria uma).
async fn entrar_como_contadora(app: &Application, loja: i64) -> laravel::Result<TestResponse> {
    let contadora = comum::criar_usuario_com_senha("Carla Contadora", "contadora@lancheriadoze.test").await?;
    let contadora_id = contadora.id as i64;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({loja}, {contadora_id}, (SELECT id FROM perfis WHERE chave = 'contador'), now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    Ok(app
        .post("/login")
        .form([
            ("email", "contadora@lancheriadoze.test"),
            ("password", "senha-forte-123"),
        ])
        .await)
}

// H90 (RF-21): a Contadora baixa vendas, caixa e contas do período em CSV e vê o estoque (saldo,
// mínimo e movimentos); quem não pode recebe 403 sem nenhum dado.
#[laravel::test]
async fn contadora_exporta_csv_e_ve_estoque(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let preco = vender(&app, &vendedor, loja, "A1B2", &[(2, json!({ "forma": "dinheiro" }))]).await?;
    let lata = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO contas (tenant_id, tipo, origem, valor_centavos, vencimento, grupo, parcela, parcelas,
                                 usuario_id, created_at, updated_at)
             SELECT {loja}, 'pagar', 'Aluguel; sala 2', 150000, '2026-12-08', gen_random_uuid(), 1, 1, id, now(), now()
             FROM users WHERE email = 'proprietario@lancheriadoze.test'"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "INSERT INTO insumos (tenant_id, nome, unidade, custo_medio_centavos, saldo, minimo, created_at, updated_at)
             VALUES ({loja}, 'Lata', 'un', 150, 3, 10, now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .unwrap();
    // Caixa do aparelho fechado no dia, com R$ 0,50 a menos na conferência do dinheiro.
    let registrado = 10_000 + 2 * preco;
    em_loja(loja, async |tx| {
        let caixa = db::query!(
            tx,
            "UPDATE caixas SET fechado_em = '2026-12-08 21:00:00-03', updated_at = now()
             WHERE aparelho = 'A1B2' RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .unwrap();
        db::query!(
            tx,
            "INSERT INTO conferencias_do_caixa (tenant_id, caixa_id, forma, registrado_centavos,
                                               conferido_centavos, diferenca_centavos, created_at, updated_at)
             VALUES ({loja}, {caixa}, 'dinheiro', {registrado}, {registrado} - 50, -50, now(), now())"
        )
        .insert()
        .await
    })
    .await?;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    app.post(&format!("/insumos/{lata}/perdas"))
        .with_cookies_from(&gerente)
        .header("referer", "/insumos")
        .json(&json!({ "quantidade": "1", "motivo": "Amassou" }))
        .await
        .assert_redirect();
    let contadora = entrar_como_contadora(&app, loja).await?;
    let periodo = "?de=2026-12-08&ate=2026-12-08";

    // CA1.
    let vendas = app
        .get(&format!("/relatorios/exportacoes/vendas{periodo}"))
        .with_cookies_from(&contadora)
        .await;
    vendas.assert_ok().assert_download("vendas-2026-12-08-a-2026-12-08.csv");
    let texto = vendas.text();
    let linhas: Vec<&str> = texto.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(linhas[0], "numero;data;canal;situacao;total");
    assert_eq!(linhas.len(), 2);
    let total = 2 * preco;
    assert!(
        linhas[1].starts_with("A1B2-0001;2026-12-08 20:00;balcao;")
            && linhas[1].ends_with(&format!(";{},{:02}", total / 100, total % 100)),
        "{}",
        linhas[1]
    );
    let contas = app
        .get(&format!("/relatorios/exportacoes/contas{periodo}"))
        .with_cookies_from(&contadora)
        .await;
    contas.assert_ok();
    assert!(
        contas
            .text()
            .contains(";pagar;\"Aluguel; sala 2\";1/1;2026-12-08;1500,00;aberta")
    );
    let caixa = app
        .get(&format!("/relatorios/exportacoes/caixa{periodo}"))
        .with_cookies_from(&contadora)
        .await;
    caixa.assert_ok();
    let texto = caixa.text();
    let linhas: Vec<&str> = texto.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(
        linhas[0],
        "caixa;aparelho;operador;aberto_em;fechado_em;forma;registrado;conferido;diferenca"
    );
    let reais = |centavos: i64| format!("{},{:02}", centavos / 100, centavos % 100);
    assert_eq!(linhas.len(), 2, "{texto}");
    assert!(
        linhas[1].contains(";A1B2;Bruno Lima;")
            && linhas[1].ends_with(&format!(
                ";2026-12-08 21:00;dinheiro;{};{};-0,50",
                reais(registrado),
                reais(registrado - 50)
            )),
        "{}",
        linhas[1]
    );
    app.get("/relatorios/vendas")
        .with_cookies_from(&contadora)
        .await
        .assert_inertia()
        .has_count("exportar", 3);

    // CA2.
    app.get("/insumos")
        .with_cookies_from(&contadora)
        .await
        .assert_inertia()
        .equals("insumos.0.saldo_milesimos", 2000)
        .equals("insumos.0.minimo_milesimos", 10000)
        .equals("abaixo_do_minimo.0", lata);
    let insumo = app
        .get(&format!("/insumos/{lata}"))
        .with_cookies_from(&contadora)
        .await
        .assert_inertia();
    insumo
        .equals("insumo.nome", "Lata")
        .equals("movimentos.0.tipo", "perda")
        .equals("movimentos.0.quantidade_milesimos", -1000)
        .equals("movimentos.0.motivo", "Amassou");

    // CA3: o Vendedor não exporta; tipo desconhecido não existe.
    for tipo in ["vendas", "caixa", "contas"] {
        let recusa = app
            .get(&format!("/relatorios/exportacoes/{tipo}{periodo}"))
            .with_cookies_from(&vendedor)
            .await;
        recusa.assert_forbidden();
        assert!(!recusa.text().contains("A1B2-0001") && !recusa.text().contains("Aluguel"));
    }
    app.get("/relatorios/vendas")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("exportar", 0);
    app.get(&format!("/relatorios/exportacoes/clientes{periodo}"))
        .with_cookies_from(&contadora)
        .await
        .assert_not_found();
    Ok(())
}
