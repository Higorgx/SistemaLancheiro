use crate::comum;

use std::fs;
use std::path::Path;

use app::events::PedidoConfirmado;
use comum::*;
use laravel::broadcast;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

fn app_com_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "lancheiro-teste"),
            ("REVERB_APP_KEY", "chave-teste"),
            ("REVERB_APP_SECRET", "segredo-teste"),
        ])
        .create()
}

async fn pedir_canal(app: &Application, usuario: &app::models::User, loja: i64) -> TestResponse {
    app.post("/broadcasting/auth")
        .acting_as(usuario)
        .form([
            ("socket_id", "1234.5678".to_string()),
            ("channel_name", format!("private-loja.{loja}.cozinha")),
        ])
        .await
}

// CA1 e CA2: quem tem vínculo com a loja A assina a cozinha de A e não a de B.
#[laravel::test(app = app_com_reverb)]
async fn so_quem_tem_vinculo_assina_a_cozinha_da_loja(app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario().await?;
    let ze = criar_loja("Lancheria do Zé").await?;
    let centro = criar_loja("Hamburgueria Centro").await?;
    vincular(&usuario, ze.id, "Cozinheiro").await?;

    let autorizado = pedir_canal(&app, &usuario, ze.id).await;
    autorizado.assert_ok();
    assert!(autorizado.json()["auth"].as_str().unwrap().starts_with("chave-teste:"));

    pedir_canal(&app, &usuario, centro.id).await.assert_forbidden();

    app.post("/broadcasting/auth")
        .form([
            ("socket_id", "1234.5678".to_string()),
            ("channel_name", format!("private-loja.{}.cozinha", ze.id)),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

// CA3: pedido confirmado vai só para o canal da própria loja, com payload mínimo.
#[laravel::test]
async fn pedido_confirmado_vai_so_para_a_cozinha_da_loja(_app: Application) -> laravel::Result<()> {
    let transmissoes = broadcast::fake();
    let pedido = Uuid::parse_str("0193a6f0-1b2c-7d3e-8f40-123456789abc").unwrap();

    PedidoConfirmado::new(7, pedido, "A-0123").dispatch().await?;

    transmissoes.assert_broadcasted_times::<PedidoConfirmado>(1);
    transmissoes.assert_broadcasted_where::<PedidoConfirmado>(|evento| {
        let chaves: Vec<&String> = evento.payload.as_object().unwrap().keys().collect();
        evento.channels == ["private-loja.7.cozinha"]
            && evento.payload["numero"] == "A-0123"
            && evento.payload["pedido_id"] == pedido.to_string()
            && chaves.len() == 2
    });

    Ok(())
}

// CA4: só resources/js/tempo-real.ts conversa com Echo ou Pusher.
#[test]
fn o_frontend_usa_uma_camada_unica_de_tempo_real() {
    fn arquivos(pasta: &Path, saida: &mut Vec<std::path::PathBuf>) {
        for entrada in fs::read_dir(pasta).unwrap() {
            let caminho = entrada.unwrap().path();
            if caminho.is_dir() {
                arquivos(&caminho, saida);
            } else {
                saida.push(caminho);
            }
        }
    }

    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let camada = raiz.join("resources/js/tempo-real.ts");
    let mut todos = Vec::new();
    arquivos(&raiz.join("resources/js"), &mut todos);

    assert!(fs::read_to_string(&camada).unwrap().contains("@laravel/echo-react"));
    let fora: Vec<_> = todos
        .iter()
        .filter(|caminho| **caminho != camada)
        .filter(|caminho| {
            let texto = fs::read_to_string(caminho).unwrap_or_default();
            ["laravel-echo", "@laravel/echo-react", "pusher-js"]
                .iter()
                .any(|pacote| texto.contains(pacote))
        })
        .collect();

    assert!(fora.is_empty(), "Echo/Pusher fora da camada única: {fora:?}");
}
