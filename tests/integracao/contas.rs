// H84: contas a pagar e a receber (RF-20 CA1). Conta com tipo, origem, valor, vencimento e status;
// parcelas viram uma conta por vencimento. Vendedor não acessa; contador só lê (D-90).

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

async fn loja(nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    Ok(na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn lancar(app: &Application, sessao: &TestResponse, dados: Value) -> TestResponse {
    app.post("/contas")
        .with_cookies_from(sessao)
        .header("referer", "/contas")
        .json(&dados)
        .await
}

type Linha = (String, String, i64, String, String, i16, i16);

async fn contas(loja: i64) -> laravel::Result<Vec<Linha>> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT tipo, origem, valor_centavos, vencimento::text, status, parcela, parcelas
             FROM contas ORDER BY vencimento, id"
        )
        .select_as::<Linha>()
        .await
    })
    .await
}

fn linha(tipo: &str, origem: &str, valor: i64, vencimento: &str, parcela: i16, parcelas: i16) -> Linha {
    (
        tipo.into(),
        origem.into(),
        valor,
        vencimento.into(),
        "aberta".into(),
        parcela,
        parcelas,
    )
}

// CA1: conta com tipo, origem, valor, vencimento e status; três parcelas viram três contas, uma por
// mês, com o resto dos centavos na primeira. O vencimento do dia 31 fica no último dia do mês curto.
#[laravel::test]
async fn conta_tem_tipo_origem_valor_vencimento_e_status_e_parcelas_viram_contas(
    app: Application,
) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let gerente = entrar(&app, "gerente@lancheriadoze.test").await;

    lancar(
        &app,
        &dono,
        json!({ "tipo": "pagar", "origem": " Aluguel de dezembro ", "valor_centavos": 250000,
                "vencimento": "2026-12-10", "parcelas": 1 }),
    )
    .await
    .assert_redirect_to("/contas");
    lancar(
        &app,
        &gerente,
        json!({ "tipo": "receber", "origem": "Buffet da escola", "valor_centavos": 10000,
                "vencimento": "2027-01-31", "parcelas": 3 }),
    )
    .await
    .assert_redirect_to("/contas");

    assert_eq!(
        contas(ze).await?,
        [
            linha("pagar", "Aluguel de dezembro", 250000, "2026-12-10", 1, 1),
            linha("receber", "Buffet da escola", 3334, "2027-01-31", 1, 3),
            linha("receber", "Buffet da escola", 3333, "2027-02-28", 2, 3),
            linha("receber", "Buffet da escola", 3333, "2027-03-31", 3, 3),
        ]
    );
    let grupos = em_loja(ze, async |tx| {
        db::query!(tx, "SELECT count(DISTINCT grupo) FROM contas WHERE parcelas = 3")
            .scalar::<i64>()
            .await
    })
    .await?;
    assert_eq!(grupos, Some(1));

    app.get("/contas")
        .with_cookies_from(&gerente)
        .await
        .assert_inertia()
        .component("Contas/Index")
        .has_count("contas", 4)
        .equals("contas.0.origem", "Aluguel de dezembro")
        .equals("contas.0.vencimento", "2026-12-10")
        .equals("contas.0.status", "aberta")
        .equals("contas.2.parcela", 2)
        .equals("pode_lancar", true);

    // Recusas: tipo fora da lista, sem origem, valor zero, data inválida, parcelas fora de 1 a 60 e
    // parcela que ficaria sem centavo.
    for (dados, campo) in [
        (
            json!({ "tipo": "trocar", "origem": "X", "valor_centavos": 100, "vencimento": "2026-12-10", "parcelas": 1 }),
            "tipo",
        ),
        (
            json!({ "tipo": "pagar", "origem": " ", "valor_centavos": 100, "vencimento": "2026-12-10", "parcelas": 1 }),
            "origem",
        ),
        (
            json!({ "tipo": "pagar", "origem": "X", "valor_centavos": 0, "vencimento": "2026-12-10", "parcelas": 1 }),
            "valor_centavos",
        ),
        (
            json!({ "tipo": "pagar", "origem": "X", "valor_centavos": 100, "vencimento": "2026-02-30", "parcelas": 1 }),
            "vencimento",
        ),
        (
            json!({ "tipo": "pagar", "origem": "X", "valor_centavos": 100, "vencimento": "2026-12-10", "parcelas": 61 }),
            "parcelas",
        ),
        (
            json!({ "tipo": "pagar", "origem": "X", "valor_centavos": 2, "vencimento": "2026-12-10", "parcelas": 3 }),
            "valor_centavos",
        ),
    ] {
        lancar(&app, &dono, dados).await.assert_invalid(&[campo]);
    }
    assert_eq!(contas(ze).await?.len(), 4);
    Ok(())
}

// CA2: vendedor não vê nem lança; contador vê a lista e não lança. A outra loja não vê as contas.
#[laravel::test]
async fn vendedor_nao_acessa_e_contador_so_le(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = loja("Lancheria do Zé").await?;
    let dono = entrar(&app, "proprietario@lancheriadoze.test").await;
    let conta = json!({ "tipo": "pagar", "origem": "Gás", "valor_centavos": 12000,
                        "vencimento": "2026-12-15", "parcelas": 1 });
    lancar(&app, &dono, conta.clone()).await.assert_redirect_to("/contas");

    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    app.get("/contas").with_cookies_from(&vendedor).await.assert_forbidden();
    lancar(&app, &vendedor, conta.clone()).await.assert_forbidden();

    let contador = entrar(&app, "contador@lancheiro.test").await;
    let contador = app
        .post("/lojas/ativa")
        .with_cookies_from(&contador)
        .form([("loja_id", ze.to_string())])
        .await;
    app.get("/contas")
        .with_cookies_from(&contador)
        .await
        .assert_inertia()
        .has_count("contas", 1)
        .equals("contas.0.origem", "Gás")
        .equals("pode_lancar", false);
    lancar(&app, &contador, conta).await.assert_forbidden();
    assert_eq!(contas(ze).await?.len(), 1);

    let centro = entrar(&app, "proprietario@hamburgueriacentro.test").await;
    app.get("/contas")
        .with_cookies_from(&centro)
        .await
        .assert_inertia()
        .has_count("contas", 0);
    Ok(())
}
