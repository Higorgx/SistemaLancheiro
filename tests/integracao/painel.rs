// H18: painel inicial com o nome da loja ativa e o próximo passo da loja vazia (RF-01).

use crate::comum;

use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn entrar(app: &Application, email: &str) -> TestResponse {
    app.post("/login")
        .form([("email", email), ("password", SENHA_DEMONSTRACAO)])
        .await
}

// CA2: a loja sem produtos recebe a contagem zerada (o painel mostra o próximo passo) e o nome dela.
// A Hamburgueria Centro não tem cardápio de exemplo; a Lancheria do Zé tem (H27).
#[laravel::test]
async fn painel_traz_o_nome_da_loja_e_a_loja_vazia(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let centro = app
        .post("/login")
        .form([
            ("email", "proprietario@hamburgueriacentro.test"),
            ("password", SENHA_DEMONSTRACAO),
        ])
        .await;

    let pagina = app
        .get("/")
        .with_cookies_from(&centro)
        .await
        .assert_ok()
        .assert_inertia();
    pagina
        .component("Painel/Index")
        .equals("auth.loja.nome", "Hamburgueria Centro")
        .equals("hoje.pedidos", 0)
        .missing("situacao")
        .deferred("default", &["situacao"]);
    pagina
        .load_deferred_props()
        .await
        .equals("situacao.produtos", 0)
        .equals("situacao.impressora_configurada", false);

    Ok(())
}

// O resumo de hoje conta o caixa aberto em qualquer aparelho da loja.
#[laravel::test]
async fn painel_mostra_o_caixa_aberto(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let sessao = app
        .post("/login")
        .form([
            ("email", "proprietario@hamburgueriacentro.test"),
            ("password", SENHA_DEMONSTRACAO),
        ])
        .await;
    app.get("/")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("hoje.caixa_aberto", false);

    app.post("/caixas")
        .with_cookies_from(&sessao)
        .json(&serde_json::json!({ "aparelho": "balcao", "valor_inicial_centavos": 10000 }))
        .await;
    app.get("/")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .equals("hoje.caixa_aberto", true)
        .equals("hoje.pedidos", 0)
        .equals("hoje.vendas", 0);

    Ok(())
}

// H110 CA1 e CA2: os últimos pedidos são os de hoje, do mais novo para o mais antigo, e o Vendedor vê
// só os seus; a loja que já vendeu, em qualquer dia, sai dos primeiros passos. Quem não vende não
// recebe a lista.
#[laravel::test]
async fn painel_lista_os_pedidos_de_hoje(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja");
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    app.get("/")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("hoje.ja_vendeu", false)
        .has_count("ultimos", 0);

    let vendas = [
        (
            &vendedor,
            "0195f4a0-0000-7000-8000-0000000005a1",
            "A1B2-0031",
            "2 minutes",
        ),
        (
            &gerente,
            "0195f4a0-0000-7000-8000-0000000005a2",
            "C3D4-0031",
            "1 minute",
        ),
        (&gerente, "0195f4a0-0000-7000-8000-0000000005a3", "C3D4-0030", ""),
    ];
    for (sessao, uuid, numero, _) in &vendas {
        assert_eq!(
            comum::vender(&app, sessao, ze, uuid, numero, None).await["estado"],
            "confirmado"
        );
    }
    // O evento traz a hora do aparelho de ontem; duas passam para hoje, a terceira fica em ontem.
    for (_, _, numero, atras) in vendas.iter().filter(|venda| !venda.3.is_empty()) {
        let (numero, atras) = (numero.to_string(), atras.to_string());
        em_loja(ze, async move |tx| {
            db::query!(
                tx,
                "UPDATE vendas SET criada_no_aparelho_em = now() - {atras}::interval WHERE numero = {numero}"
            )
            .statement()
            .await
        })
        .await?;
    }

    app.get("/")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("hoje.ja_vendeu", true)
        .has_count("ultimos", 2)
        .equals("ultimos.0.numero", "C3D4-0031")
        .equals("ultimos.1.numero", "A1B2-0031");
    app.get("/")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("ultimos", 1)
        .equals("ultimos.0.numero", "A1B2-0031");

    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/")
        .with_cookies_from(&contador)
        .await
        .assert_inertia()
        .equals("ultimos", serde_json::Value::Null);

    Ok(())
}

// H112 CA1: o painel traz o mesmo dia da semana passada até a mesma hora de agora; venda mais tarde
// naquele dia, cancelada ou de outro dia fica fora.
#[laravel::test]
async fn painel_compara_com_a_semana_passada(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja");
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let vendas = [
        ("0195f4a0-0000-7000-8000-0000000005b1", "A1B2-0041", "7 days 1 minute"),
        ("0195f4a0-0000-7000-8000-0000000005b2", "A1B2-0042", "7 days 2 minutes"),
        (
            "0195f4a0-0000-7000-8000-0000000005b3",
            "A1B2-0043",
            "6 days 23 hours 59 minutes",
        ),
        ("0195f4a0-0000-7000-8000-0000000005b4", "A1B2-0044", "8 days"),
        ("0195f4a0-0000-7000-8000-0000000005b5", "A1B2-0045", "7 days 3 minutes"),
    ];
    for (uuid, numero, atras) in vendas {
        assert_eq!(
            comum::vender(&app, &dono, ze, uuid, numero, None).await["estado"],
            "confirmado"
        );
        let (numero, atras) = (numero.to_string(), atras.to_string());
        em_loja(ze, async move |tx| {
            db::query!(
                tx,
                "UPDATE vendas SET criada_no_aparelho_em = now() - {atras}::interval WHERE numero = {numero}"
            )
            .statement()
            .await
        })
        .await?;
    }
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE vendas SET situacao = 'cancelada' WHERE numero = 'A1B2-0045'"
        )
        .statement()
        .await
    })
    .await?;

    app.get("/")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("hoje.pedidos_semana_passada", 2)
        .equals("hoje.vendas_semana_passada", 1400)
        .equals("hoje.pedidos", 0);

    Ok(())
}
