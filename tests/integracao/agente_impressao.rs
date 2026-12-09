//! H12: os dois caminhos de entrega do agente de impressão. O servidor aqui é um dublê que
//! responde como as rotas `/agente/*` (testadas de verdade em `tests/integracao/impressao.rs`).

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use app::impressao::agente::{Agente, ClienteServidor, ImpressoraArquivo, parear, rotas_locais, sincronizar};
use app::impressao::{DocumentoParaImprimir, escpos};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use laravel::str::Uuid;
use serde_json::{Value, json};

const TOKEN: &str = "1.1.segredo-do-agente";

fn pasta_de_teste(nome: &str) -> PathBuf {
    let pasta = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("agente").join(nome);
    let _ = fs::remove_dir_all(&pasta);
    fs::create_dir_all(&pasta).unwrap();
    pasta
}

fn documento(final_do_id: u8, conteudo: &str) -> DocumentoParaImprimir {
    DocumentoParaImprimir {
        id: Uuid::parse_str(&format!("0195f4a0-0000-7000-8000-0000000000{final_do_id:02}")).unwrap(),
        tipo: "pedido_cozinha".into(),
        conteudo: conteudo.into(),
        saida: None,
    }
}

async fn servir(rotas: Router) -> String {
    let escuta = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endereco = escuta.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(escuta, rotas).await });
    format!("http://{endereco}")
}

type Recebidos = Arc<Mutex<Vec<(String, Value)>>>;

fn autorizado(cabecalhos: &HeaderMap) -> bool {
    cabecalhos.get("authorization").and_then(|v| v.to_str().ok()) == Some(&format!("Bearer {TOKEN}"))
}

fn servidor_falso(fila: Vec<DocumentoParaImprimir>, recebidos: Recebidos) -> Router {
    Router::new()
        .route(
            "/agente/documentos",
            get(async move |cabecalhos: HeaderMap| {
                if !autorizado(&cabecalhos) {
                    return Err(StatusCode::UNAUTHORIZED);
                }
                Ok(Json(fila.clone()))
            }),
        )
        .route(
            "/agente/documentos/{id}/resultado",
            post(
                async |State(recebidos): State<Recebidos>,
                       Path(id): Path<String>,
                       cabecalhos: HeaderMap,
                       Json(corpo): Json<Value>| {
                    if !autorizado(&cabecalhos) {
                        return StatusCode::UNAUTHORIZED;
                    }
                    recebidos.lock().unwrap().push((id, corpo));
                    StatusCode::NO_CONTENT
                },
            ),
        )
        .with_state(recebidos)
}

// Caminho com internet: busca a fila, imprime e informa cada resultado; falha vai com o motivo.
#[tokio::test]
async fn sincronizar_imprime_a_fila_do_servidor_e_informa_os_resultados() {
    let pasta = pasta_de_teste("sincronizar");
    let saida = pasta.join("impressora.bin");
    let agente = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap();
    let recebidos = Recebidos::default();
    let base = servir(servidor_falso(vec![documento(1, "Pedido 1")], recebidos.clone())).await;

    assert_eq!(
        sincronizar(&agente, &ClienteServidor::new(&base, TOKEN)).await.unwrap(),
        1
    );
    assert_eq!(fs::read(&saida).unwrap(), escpos::renderizar("Pedido 1"));
    assert_eq!(
        recebidos.lock().unwrap().clone(),
        vec![(
            documento(1, "").id.to_string(),
            json!({ "resultado": "impresso", "motivo": null })
        )]
    );

    // Já impresso: na próxima busca não imprime de novo, mas confirma ao servidor.
    sincronizar(&agente, &ClienteServidor::new(&base, TOKEN)).await.unwrap();
    assert_eq!(fs::read(&saida).unwrap(), escpos::renderizar("Pedido 1"));
    assert_eq!(recebidos.lock().unwrap().len(), 2);

    let sem_impressora = Agente::abrir(
        ImpressoraArquivo {
            saida: pasta.join("nao-existe").join("impressora.bin"),
        },
        pasta.join("outros-dados"),
    )
    .unwrap();
    sincronizar(&sem_impressora, &ClienteServidor::new(&base, TOKEN))
        .await
        .unwrap();
    let (_, corpo) = recebidos.lock().unwrap().last().cloned().unwrap();
    assert_eq!(corpo["resultado"], "falha");
    assert!(corpo["motivo"].as_str().is_some_and(|motivo| !motivo.is_empty()));

    let token_errado = ClienteServidor::new(&base, "1.1.outro");
    assert!(sincronizar(&agente, &token_errado).await.is_err());
}

// Caminho sem internet: o PDV manda direto ao agente com o segredo local.
#[tokio::test]
async fn caminho_local_exige_o_segredo_e_imprime() {
    let pasta = pasta_de_teste("local");
    let saida = pasta.join("impressora.bin");
    let agente = Arc::new(Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap());
    let base = servir(rotas_locais(agente.clone(), "segredo-local", "https://lancheiro.test").unwrap()).await;
    // O cliente do teste não passa por ClienteServidor::new, que instala o provedor TLS; sem isto o
    // teste só passava quando outro teste do arquivo rodava antes.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let http = reqwest::Client::new();
    let pedido = documento(9, "Pedido 9");

    let sem_segredo = http
        .post(format!("{base}/imprimir"))
        .json(&pedido)
        .send()
        .await
        .unwrap();
    assert_eq!(sem_segredo.status(), 401);
    assert!(!saida.exists());

    let preflight = http
        .request(reqwest::Method::OPTIONS, format!("{base}/imprimir"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        preflight.headers()["access-control-allow-origin"],
        "https://lancheiro.test"
    );
    assert_eq!(preflight.headers()["access-control-allow-private-network"], "true");

    for _ in 0..2 {
        let resposta = http
            .post(format!("{base}/imprimir"))
            .header("x-lancheiro-segredo", "segredo-local")
            .json(&pedido)
            .send()
            .await
            .unwrap();
        assert_eq!(resposta.status(), 202);
        assert_eq!(resposta.json::<Value>().await.unwrap(), json!({ "estado": "impresso" }));
    }
    assert_eq!(fs::read(&saida).unwrap(), escpos::renderizar("Pedido 9"));
    assert_eq!(agente.fila_local().unwrap(), 0);
}

// Origem inválida não vira `null` (que liberaria iframes isolados): o agente não sobe.
#[test]
fn origem_invalida_impede_a_partida_do_caminho_local() {
    let pasta = pasta_de_teste("origem-invalida");
    let agente = Arc::new(
        Agente::abrir(
            ImpressoraArquivo {
                saida: pasta.join("impressora.bin"),
            },
            pasta.join("dados"),
        )
        .unwrap(),
    );

    for origem in ["", "null", "lancheiro.test", "https://lancheiro.test\n"] {
        assert!(
            rotas_locais(agente.clone(), "segredo-local", origem).is_err(),
            "{origem:?} deveria ser recusada"
        );
    }
}

// H44 CA3: o mesmo documento chega pelo caminho local (sem internet) e depois pelo servidor; sai no
// papel uma vez só, e o servidor fica sabendo que foi impresso.
#[tokio::test]
async fn documento_pelos_dois_caminhos_imprime_uma_vez() {
    let pasta = pasta_de_teste("dois-caminhos");
    let saida = pasta.join("impressora.bin");
    let agente = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap();
    let comanda = documento(7, "Pedido 7");

    agente.guardar_local(&comanda).unwrap();
    agente.processar_fila_local().unwrap();
    let recebidos = Recebidos::default();
    let base = servir(servidor_falso(vec![comanda.clone()], recebidos.clone())).await;
    sincronizar(&agente, &ClienteServidor::new(&base, TOKEN)).await.unwrap();

    assert_eq!(
        fs::read(&saida).unwrap(),
        escpos::renderizar("Pedido 7"),
        "uma impressão só"
    );
    assert_eq!(
        recebidos.lock().unwrap().clone(),
        vec![(
            comanda.id.to_string(),
            json!({ "resultado": "impresso", "motivo": null })
        )]
    );

    // A ordem inversa também: primeiro o servidor, depois o caminho local.
    let outra = documento(8, "Pedido 8");
    let base = servir(servidor_falso(vec![outra.clone()], Recebidos::default())).await;
    sincronizar(&agente, &ClienteServidor::new(&base, TOKEN)).await.unwrap();
    agente.guardar_local(&outra).unwrap();
    agente.processar_fila_local().unwrap();
    let mut esperado = escpos::renderizar("Pedido 7");
    esperado.extend(escpos::renderizar("Pedido 8"));
    assert_eq!(fs::read(&saida).unwrap(), esperado);
    assert_eq!(agente.fila_local().unwrap(), 0);
}

// H44: o agente troca o código pelo token; código recusado vira erro.
#[tokio::test]
async fn agente_troca_o_codigo_pelo_token() {
    let rotas = Router::new().route(
        "/agente/pareamento",
        post(async |Json(corpo): Json<Value>| {
            if corpo["codigo"] == "1-certo" {
                (StatusCode::CREATED, Json(json!({ "token": TOKEN })))
            } else {
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "errors": { "codigo": ["inválido"] } })),
                )
            }
        }),
    );
    let base = servir(rotas).await;
    assert_eq!(parear(&base, "1-certo").await.unwrap(), TOKEN);
    assert!(parear(&base, "1-errado").await.is_err());
}
