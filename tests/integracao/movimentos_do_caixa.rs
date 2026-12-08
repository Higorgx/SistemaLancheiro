// H37: sangria e suprimento (RF-09 CA2 e CA3, RF-23 CA3). As regras do movimento têm teste de
// unidade em src/caixa.rs.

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

async fn plataforma(sql_loja: &str, valor: &str) -> laravel::Result<i64> {
    let valor = valor.to_string();
    let consulta = sql_loja.to_string();
    Ok(na_plataforma(async |tx| {
        if consulta == "loja" {
            db::query!(tx, "SELECT id FROM lojas WHERE nome = {valor}")
                .scalar::<i64>()
                .await
        } else {
            db::query!(tx, "SELECT id FROM users WHERE email = {valor}")
                .scalar::<i64>()
                .await
        }
    })
    .await?
    .expect("registro"))
}

fn movimento(id: &str, loja: i64, aparelho: &str, sequencia: i64, dados: Value) -> Value {
    json!({
        "id": id,
        "loja": loja,
        "tipo": "movimento_caixa",
        "aparelho": aparelho,
        "sequencia": sequencia,
        "criado_em": "2026-12-08T15:00:00-03:00",
        "dados": dados,
    })
}

async fn enviar(app: &Application, sessao: &TestResponse, eventos: Vec<Value>) -> Vec<Value> {
    let resposta = app
        .post("/sync/eventos")
        .with_cookies_from(sessao)
        .json(&json!({ "eventos": eventos }))
        .await;
    resposta.assert_ok();
    resposta.json().as_array().unwrap().clone()
}

/// (tipo, valor, motivo, usuário) dos movimentos da loja.
async fn movimentos(loja: i64) -> laravel::Result<Vec<(String, i64, String, i64)>> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT tipo, valor_centavos, motivo, usuario_id FROM movimentos_do_caixa ORDER BY id"
        )
        .select()
        .await?;
        linhas
            .iter()
            .map(|linha| {
                Ok((
                    linha.try_get("tipo")?,
                    linha.try_get("valor_centavos")?,
                    linha.try_get("motivo")?,
                    linha.try_get("usuario_id")?,
                ))
            })
            .collect()
    })
    .await
}

async fn abrir(app: &Application, sessao: &TestResponse, aparelho: &str) {
    app.post("/caixas")
        .with_cookies_from(sessao)
        .json(&json!({ "aparelho": aparelho, "valor_inicial_centavos": 10000 }))
        .await
        .assert_redirect_to("/caixa");
}

const UM: &str = "0195f4a0-0000-7000-8000-0000000000f1";
const DOIS: &str = "0195f4a0-0000-7000-8000-0000000000f2";
const TRES: &str = "0195f4a0-0000-7000-8000-0000000000f3";
const QUATRO: &str = "0195f4a0-0000-7000-8000-0000000000f4";

// CA1: sangria e suprimento exigem valor positivo e motivo e registram o usuário.
#[laravel::test]
async fn sangria_e_suprimento_exigem_valor_e_motivo_e_registram_usuario(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = plataforma("loja", "Lancheria do Zé").await?;
    let bruno = plataforma("usuario", "vendedor@lancheriadoze.test").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    abrir(&app, &vendedor, "A1B2").await;

    let resultado = enviar(
        &app,
        &vendedor,
        vec![
            movimento(
                UM,
                ze,
                "A1B2",
                1,
                json!({ "tipo": "sangria", "valor_centavos": 5000, "motivo": "Depósito no banco" }),
            ),
            movimento(
                DOIS,
                ze,
                "A1B2",
                2,
                json!({ "tipo": "suprimento", "valor_centavos": 2000, "motivo": "Troco" }),
            ),
            movimento(
                TRES,
                ze,
                "A1B2",
                3,
                json!({ "tipo": "sangria", "valor_centavos": 0, "motivo": "Depósito" }),
            ),
            movimento(
                QUATRO,
                ze,
                "A1B2",
                4,
                json!({ "tipo": "suprimento", "valor_centavos": 1000, "motivo": "" }),
            ),
        ],
    )
    .await;
    let estados: Vec<&str> = resultado.iter().map(|r| r["estado"].as_str().unwrap()).collect();
    assert_eq!(
        estados,
        ["confirmado", "confirmado", "rejeitado", "rejeitado"],
        "{resultado:?}"
    );
    assert_eq!(resultado[2]["motivo"], "O valor precisa ser maior que zero.");
    assert_eq!(resultado[3]["motivo"], "Informe o motivo.");
    assert_eq!(
        movimentos(ze).await?,
        [
            ("sangria".to_string(), 5000, "Depósito no banco".to_string(), bruno),
            ("suprimento".to_string(), 2000, "Troco".to_string(), bruno),
        ]
    );

    app.get("/caixa")
        .with_cookies_from(&vendedor)
        .await
        .assert_inertia()
        .has_count("movimentos", 2)
        .equals("movimentos.0.tipo", "sangria")
        .equals("movimentos.0.motivo", "Depósito no banco")
        .equals("movimentos.0.operador", "Bruno Lima");

    Ok(())
}

// CA2: pela fila do aparelho, o reenvio do mesmo movimento não duplica.
#[laravel::test]
async fn movimento_pela_fila_nao_duplica(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = plataforma("loja", "Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    abrir(&app, &vendedor, "A1B2").await;
    let sangria = movimento(
        UM,
        ze,
        "A1B2",
        1,
        json!({ "tipo": "sangria", "valor_centavos": 3000, "motivo": "Pagamento do gás" }),
    );

    let primeiro = enviar(&app, &vendedor, vec![sangria.clone()]).await;
    let segundo = enviar(&app, &vendedor, vec![sangria.clone(), sangria]).await;
    assert_eq!(primeiro[0]["estado"], "confirmado");
    assert_eq!(segundo[0], primeiro[0]);
    assert_eq!(segundo[1], primeiro[0]);
    assert_eq!(movimentos(ze).await?.len(), 1);

    Ok(())
}

// CA3: caixa fechado recusa movimento, e o aparelho sem caixa aberto também.
#[laravel::test]
async fn caixa_fechado_recusa_movimento(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = plataforma("loja", "Lancheria do Zé").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    let dados = json!({ "tipo": "suprimento", "valor_centavos": 1000, "motivo": "Troco" });

    // Nenhum caixa aberto neste aparelho.
    let sem_caixa = enviar(&app, &vendedor, vec![movimento(UM, ze, "A1B2", 1, dados.clone())]).await;
    assert_eq!(sem_caixa[0]["estado"], "rejeitado");
    assert!(sem_caixa[0]["motivo"].as_str().unwrap().starts_with("Caixa fechado"));

    // Caixa aberto em outro aparelho não serve para este.
    abrir(&app, &vendedor, "C3D4").await;
    let outro = enviar(&app, &vendedor, vec![movimento(DOIS, ze, "A1B2", 2, dados.clone())]).await;
    assert_eq!(outro[0]["estado"], "rejeitado");

    // Caixa que foi fechado também recusa (o fechamento pela tela entra na H39).
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE caixas SET fechado_em = now(), updated_at = now() WHERE aparelho = 'C3D4'"
        )
        .update()
        .await
    })
    .await?;
    let fechado = enviar(&app, &vendedor, vec![movimento(TRES, ze, "C3D4", 1, dados)]).await;
    assert_eq!(fechado[0]["estado"], "rejeitado");
    assert!(fechado[0]["motivo"].as_str().unwrap().starts_with("Caixa fechado"));
    assert!(movimentos(ze).await?.is_empty());

    Ok(())
}

// O lote exige quem vende; o movimento exige também quem opera caixa. Perfil próprio que só vende
// não movimenta caixa.
#[laravel::test]
async fn perfil_que_so_vende_nao_movimenta_caixa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = plataforma("loja", "Lancheria do Zé").await?;
    let bruno = plataforma("usuario", "vendedor@lancheriadoze.test").await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test").await;
    abrir(&app, &vendedor, "A1B2").await;
    em_loja(ze, async |tx| {
        let perfil = db::query!(
            tx,
            "INSERT INTO perfis (tenant_id, nome, permissoes, created_at, updated_at)
             VALUES ({ze}, 'Só vende', '[\"vendas_criar\"]', now(), now()) RETURNING id"
        )
        .scalar::<i64>()
        .await?;
        db::query!(
            tx,
            "UPDATE vinculos_loja_usuario SET perfil_id = {perfil}, updated_at = now() WHERE usuario_id = {bruno}"
        )
        .update()
        .await
    })
    .await?;

    let resultado = enviar(
        &app,
        &vendedor,
        vec![movimento(
            UM,
            ze,
            "A1B2",
            1,
            json!({ "tipo": "sangria", "valor_centavos": 1000, "motivo": "Teste" }),
        )],
    )
    .await;
    // Recusa por permissão fica em conflito, para Gerente e Proprietário verem (H61).
    assert_eq!(resultado[0]["estado"], "conflito");
    assert_eq!(resultado[0]["motivo"], "Sem permissão para operar caixa.");
    assert!(movimentos(ze).await?.is_empty());

    Ok(())
}
