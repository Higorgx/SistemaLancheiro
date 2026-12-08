//! Agente de impressão da loja (arquitetura, seção 10). Recebe documentos por dois caminhos:
//! do servidor, quando há internet, e direto do PDV na mesma máquina, quando não há.
//! O mesmo documento pode chegar pelos dois: o agente imprime uma vez só (pelo UUID).

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Json, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use laravel::str::Uuid;

use super::{DocumentoParaImprimir, Resultado, ResultadoImpressao, escpos};

/// Impressora simulada: grava o ESC/POS no fim de um arquivo. Usada nos testes e sem impressora física.
pub struct ImpressoraArquivo {
    pub saida: PathBuf,
}

impl ImpressoraArquivo {
    fn imprimir(&self, bytes: &[u8]) -> io::Result<()> {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.saida)?
            .write_all(bytes)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Entrega {
    Impresso,
    /// Já tinha sido impresso antes (chegou de novo pelo outro caminho ou numa nova tentativa).
    Repetido,
}

pub struct Agente {
    impressora: ImpressoraArquivo,
    pasta: PathBuf,
    impressos: Mutex<HashSet<Uuid>>,
}

impl Agente {
    /// `pasta` guarda a fila local e a lista do que já foi impresso, para sobreviver a reinício.
    pub fn abrir(impressora: ImpressoraArquivo, pasta: impl Into<PathBuf>) -> io::Result<Self> {
        let pasta = pasta.into();
        fs::create_dir_all(pasta.join("fila"))?;
        let impressos = match fs::read_to_string(pasta.join("impressos.txt")) {
            Ok(texto) => texto.lines().filter_map(|linha| Uuid::parse_str(linha).ok()).collect(),
            Err(erro) if erro.kind() == io::ErrorKind::NotFound => HashSet::new(),
            Err(erro) => return Err(erro),
        };
        Ok(Self {
            impressora,
            pasta,
            impressos: Mutex::new(impressos),
        })
    }

    pub fn imprimir(&self, documento: &DocumentoParaImprimir) -> io::Result<Entrega> {
        // A trava cobre a impressão: os dois caminhos não imprimem o mesmo documento ao mesmo tempo.
        let mut impressos = self
            .impressos
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner());
        if impressos.contains(&documento.id) {
            return Ok(Entrega::Repetido);
        }

        self.impressora.imprimir(&escpos::renderizar(&documento.conteudo))?;

        OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.pasta.join("impressos.txt"))?
            .write_all(format!("{}\n", documento.id).as_bytes())?;
        impressos.insert(documento.id);
        Ok(Entrega::Impresso)
    }

    fn arquivo_na_fila(&self, id: Uuid) -> PathBuf {
        self.pasta.join("fila").join(format!("{id}.json"))
    }

    /// Caminho local: guarda em disco antes de imprimir, para tentar de novo depois de uma falha.
    pub fn guardar_local(&self, documento: &DocumentoParaImprimir) -> io::Result<()> {
        fs::write(self.arquivo_na_fila(documento.id), serde_json::to_vec(documento)?)
    }

    /// Tenta imprimir tudo o que está na fila local; o que imprime sai da fila, o que falha fica.
    pub fn processar_fila_local(&self) -> io::Result<Vec<(Uuid, io::Result<Entrega>)>> {
        let mut resultados = Vec::new();
        for entrada in fs::read_dir(self.pasta.join("fila"))? {
            let caminho = entrada?.path();
            let documento: DocumentoParaImprimir = serde_json::from_slice(&fs::read(&caminho)?)?;
            let resultado = self.imprimir(&documento);
            if resultado.is_ok() {
                fs::remove_file(&caminho)?;
            }
            resultados.push((documento.id, resultado));
        }
        Ok(resultados)
    }

    pub fn fila_local(&self) -> io::Result<usize> {
        Ok(fs::read_dir(self.pasta.join("fila"))?.count())
    }

    pub fn pasta(&self) -> &Path {
        &self.pasta
    }
}

/// Conversa com o servidor pelas rotas `/agente/*`, autenticado pelo token da loja.
pub struct ClienteServidor {
    http: reqwest::Client,
    base: String,
    token: String,
}

impl ClienteServidor {
    pub fn new(base: impl Into<String>, token: impl Into<String>) -> Self {
        // ring já está na árvore de dependências; aws-lc-rs exigiria compilar C (D-15).
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        Self {
            http: reqwest::Client::new(),
            base: base.into().trim_end_matches('/').to_string(),
            token: token.into(),
        }
    }

    async fn consultar(&self) -> reqwest::Result<Vec<DocumentoParaImprimir>> {
        self.http
            .get(format!("{}/agente/documentos", self.base))
            .bearer_auth(&self.token)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    async fn informar(&self, id: Uuid, resultado: &ResultadoImpressao) -> reqwest::Result<()> {
        self.http
            .post(format!("{}/agente/documentos/{id}/resultado", self.base))
            .bearer_auth(&self.token)
            .json(resultado)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}

/// Caminho com internet: busca a fila da loja, imprime e informa cada resultado ao servidor.
pub async fn sincronizar(agente: &Agente, servidor: &ClienteServidor) -> reqwest::Result<usize> {
    let documentos = servidor.consultar().await?;
    for documento in &documentos {
        let resultado = match agente.imprimir(documento) {
            Ok(_) => ResultadoImpressao {
                resultado: Resultado::Impresso,
                motivo: None,
            },
            Err(erro) => ResultadoImpressao {
                resultado: Resultado::Falha,
                motivo: Some(erro.to_string()),
            },
        };
        servidor.informar(documento.id, &resultado).await?;
    }
    Ok(documentos.len())
}

#[derive(Clone)]
struct Local {
    agente: Arc<Agente>,
    segredo: Arc<str>,
    origem: HeaderValue,
}

/// Caminho sem internet: o PDV na mesma máquina manda o documento para `POST /imprimir`
/// com o segredo no cabeçalho `x-lancheiro-segredo`. Só a origem do sistema pode chamar.
pub fn rotas_locais(agente: Arc<Agente>, segredo: &str, origem: &str) -> Router {
    let estado = Local {
        agente,
        segredo: segredo.into(),
        origem: HeaderValue::from_str(origem).unwrap_or(HeaderValue::from_static("null")),
    };
    Router::new()
        .route("/imprimir", post(imprimir_local).options(preflight))
        .with_state(estado)
}

fn cors(local: &Local, mut resposta: Response) -> Response {
    let cabecalhos = resposta.headers_mut();
    cabecalhos.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, local.origem.clone());
    cabecalhos.insert(header::VARY, HeaderValue::from_static("origin"));
    resposta
}

async fn preflight(State(local): State<Local>) -> Response {
    let mut resposta = StatusCode::NO_CONTENT.into_response();
    let cabecalhos = resposta.headers_mut();
    cabecalhos.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static(Method::POST.as_str()),
    );
    cabecalhos.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("content-type, x-lancheiro-segredo"),
    );
    // Página em HTTPS chamando 127.0.0.1 (Private Network Access do Chrome).
    cabecalhos.insert("access-control-allow-private-network", HeaderValue::from_static("true"));
    cors(&local, resposta)
}

async fn imprimir_local(
    State(local): State<Local>,
    cabecalhos: HeaderMap,
    Json(documento): Json<DocumentoParaImprimir>,
) -> Response {
    let segredo_ok = cabecalhos
        .get("x-lancheiro-segredo")
        .and_then(|valor| valor.to_str().ok())
        .is_some_and(|valor| valor == &*local.segredo);
    if !segredo_ok {
        return cors(&local, StatusCode::UNAUTHORIZED.into_response());
    }

    let resposta = match local.agente.guardar_local(&documento) {
        Err(erro) => (StatusCode::INTERNAL_SERVER_ERROR, erro.to_string()).into_response(),
        Ok(()) => {
            let impresso = local
                .agente
                .processar_fila_local()
                .map(|resultados| {
                    resultados
                        .iter()
                        .any(|(id, resultado)| *id == documento.id && resultado.is_ok())
                })
                .unwrap_or(false);
            let estado = if impresso { "impresso" } else { "na_fila" };
            (
                StatusCode::ACCEPTED,
                axum::Json(serde_json::json!({ "estado": estado })),
            )
                .into_response()
        }
    };
    cors(&local, resposta)
}
