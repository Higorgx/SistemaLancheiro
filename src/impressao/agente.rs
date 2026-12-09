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
use serde::Deserialize;

use super::{DocumentoParaImprimir, Resultado, ResultadoImpressao, escpos};

/// Para onde o agente manda o ESC/POS. `saida` é:
/// - `tcp://IP:PORTA`: impressora de rede, em geral na porta 9100 (RAW);
/// - um caminho: arquivo (impressora simulada, testes), dispositivo USB no Linux (`/dev/usb/lp0`),
///   Bluetooth pareado como porta serial (`/dev/rfcomm0`, `COM5` no Windows) ou impressora
///   compartilhada no Windows (`\\localhost\Termica`).
pub struct ImpressoraArquivo {
    pub saida: PathBuf,
}

/// Tempo para conectar e enviar à impressora de rede: desligada, a impressão falha e vai para a fila.
const TEMPO_DA_REDE: std::time::Duration = std::time::Duration::from_secs(5);

impl ImpressoraArquivo {
    fn imprimir(&self, bytes: &[u8]) -> io::Result<()> {
        let saida = self.saida.to_string_lossy();
        if let Some(endereco) = saida.strip_prefix("tcp://") {
            use std::net::{TcpStream, ToSocketAddrs};
            let endereco = endereco
                .to_socket_addrs()?
                .next()
                .ok_or_else(|| io::Error::other(format!("endereço inválido: {endereco}")))?;
            let mut conexao = TcpStream::connect_timeout(&endereco, TEMPO_DA_REDE)?;
            conexao.set_write_timeout(Some(TEMPO_DA_REDE))?;
            conexao.write_all(bytes)?;
            return conexao.flush();
        }
        // Porta COM e impressora compartilhada não aceitam abrir em modo de acréscimo.
        let dispositivo = saida.starts_with("COM") || saida.starts_with("\\\\") || saida.starts_with("/dev/");
        OpenOptions::new()
            .create(!dispositivo)
            .append(!dispositivo)
            .write(true)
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

        let bytes = escpos::renderizar(&documento.conteudo);
        match &documento.saida {
            Some(saida) => ImpressoraArquivo { saida: saida.into() }.imprimir(&bytes)?,
            None => self.impressora.imprimir(&bytes)?,
        }

        // Já saiu no papel: daqui em diante é Impresso mesmo se o registro em disco falhar,
        // senão a falha viraria "tente de novo" e o documento sairia duas vezes.
        impressos.insert(documento.id);
        let registro = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.pasta.join("impressos.txt"))
            .and_then(|mut arquivo| arquivo.write_all(format!("{}\n", documento.id).as_bytes()));
        if let Err(erro) = registro {
            // ponytail: a lista em memória segura até o agente reiniciar; se o disco seguir falhando
            // e o agente reiniciar, o documento pode sair de novo.
            eprintln!(
                "impresso {}, mas não foi possível registrar em impressos.txt: {erro}",
                documento.id
            );
        }
        Ok(Entrega::Impresso)
    }

    fn arquivo_na_fila(&self, id: Uuid) -> PathBuf {
        self.pasta.join("fila").join(format!("{id}.json"))
    }

    /// Caminho local: guarda em disco antes de imprimir, para tentar de novo depois de uma falha.
    /// Grava num arquivo temporário e renomeia: uma queda de energia não deixa JSON pela metade na fila.
    pub fn guardar_local(&self, documento: &DocumentoParaImprimir) -> io::Result<()> {
        let destino = self.arquivo_na_fila(documento.id);
        let temporario = destino.with_extension("tmp");
        fs::write(&temporario, serde_json::to_vec(documento)?)?;
        fs::rename(temporario, destino)
    }

    fn documentos_na_fila(&self) -> io::Result<Vec<PathBuf>> {
        let mut caminhos = Vec::new();
        for entrada in fs::read_dir(self.pasta.join("fila"))? {
            let caminho = entrada?.path();
            if caminho.extension().is_some_and(|extensao| extensao == "json") {
                caminhos.push(caminho);
            }
        }
        Ok(caminhos)
    }

    /// Tenta imprimir tudo o que está na fila local; o que imprime sai da fila, o que falha fica.
    /// Arquivo ilegível vai para `fila/invalidos/` e não trava os outros.
    pub fn processar_fila_local(&self) -> io::Result<Vec<(Uuid, io::Result<Entrega>)>> {
        let mut resultados = Vec::new();
        for caminho in self.documentos_na_fila()? {
            let lido =
                fs::read(&caminho).and_then(|bytes| Ok(serde_json::from_slice::<DocumentoParaImprimir>(&bytes)?));
            let documento = match lido {
                Ok(documento) => documento,
                Err(erro) => {
                    eprintln!(
                        "documento ilegível na fila local, separado: {}: {erro}",
                        caminho.display()
                    );
                    let invalidos = self.pasta.join("fila").join("invalidos");
                    fs::create_dir_all(&invalidos)?;
                    fs::rename(&caminho, invalidos.join(caminho.file_name().unwrap_or_default()))?;
                    continue;
                }
            };
            let resultado = self.imprimir(&documento);
            if resultado.is_ok() {
                fs::remove_file(&caminho)?;
            }
            resultados.push((documento.id, resultado));
        }
        Ok(resultados)
    }

    pub fn fila_local(&self) -> io::Result<usize> {
        Ok(self.documentos_na_fila()?.len())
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

/// Pareamento (H44): troca o código de uso único gerado na tela Impressoras pelo token do agente.
pub async fn parear(base: &str, codigo: &str) -> reqwest::Result<String> {
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    #[derive(Deserialize)]
    struct Token {
        token: String,
    }
    let resposta: Token = reqwest::Client::new()
        .post(format!("{}/agente/pareamento", base.trim_end_matches('/')))
        .header("accept", "application/json")
        .json(&serde_json::json!({ "codigo": codigo }))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(resposta.token)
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
/// Origem inválida recusa a partida: cair em `null` liberaria páginas em iframe isolado.
pub fn rotas_locais(agente: Arc<Agente>, segredo: &str, origem: &str) -> io::Result<Router> {
    let origem = Some(origem)
        .filter(|origem| origem.starts_with("https://") || origem.starts_with("http://"))
        .and_then(|origem| HeaderValue::from_str(origem).ok())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("LANCHEIRO_ORIGEM inválida: {origem:?} (ex.: https://app.lancheiro.com.br)"),
            )
        })?;
    let estado = Local {
        agente,
        segredo: segredo.into(),
        origem,
    };
    Ok(Router::new()
        .route("/imprimir", post(imprimir_local).options(preflight))
        .with_state(estado))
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
