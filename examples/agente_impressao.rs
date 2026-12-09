//! Agente de impressão local (D-08, D-12). Configuração por variáveis de ambiente:
//!
//! - `LANCHEIRO_SERVIDOR`: endereço do sistema, por exemplo `https://lancheiro.exemplo`.
//! - `LANCHEIRO_CODIGO`: código de pareamento gerado na tela Impressoras. Na primeira partida o agente
//!   troca o código pelo token e guarda o token em `LANCHEIRO_DADOS/token`.
//! - `LANCHEIRO_TOKEN`: token do agente, se já estiver pareado (tem preferência sobre o arquivo).
//! - `LANCHEIRO_SAIDA`: para onde vai o ESC/POS: `tcp://IP:9100` (impressora de rede), `/dev/usb/lp0`
//!   (USB no Linux), `COM5` ou `/dev/rfcomm0` (Bluetooth pareado como porta serial),
//!   `\\localhost\Termica` (impressora compartilhada no Windows) ou um arquivo (impressora simulada).
//! - `LANCHEIRO_DADOS`: pasta da fila local e da lista de impressos (padrão `./agente-impressao`).
//! - `LANCHEIRO_PORTA_LOCAL`: porta do caminho sem internet em 127.0.0.1 (padrão 9123).
//! - `LANCHEIRO_SEGREDO_LOCAL` e `LANCHEIRO_ORIGEM`: segredo e origem aceitos no caminho local.

use std::sync::Arc;
use std::time::Duration;

use app::impressao::agente::{Agente, ClienteServidor, ImpressoraArquivo, parear, rotas_locais, sincronizar};

fn variavel(nome: &str) -> String {
    std::env::var(nome).unwrap_or_else(|_| panic!("defina {nome}"))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let impressora = ImpressoraArquivo {
        saida: variavel("LANCHEIRO_SAIDA").into(),
    };
    let pasta = std::env::var("LANCHEIRO_DADOS").unwrap_or_else(|_| "agente-impressao".into());
    let agente = Arc::new(Agente::abrir(impressora, pasta)?);
    let base = variavel("LANCHEIRO_SERVIDOR");
    let arquivo_do_token = agente.pasta().join("token");
    let token = match std::env::var("LANCHEIRO_TOKEN") {
        Ok(token) => token,
        Err(_) => match std::fs::read_to_string(&arquivo_do_token) {
            Ok(token) => token.trim().to_string(),
            Err(_) => {
                let token = parear(&base, &variavel("LANCHEIRO_CODIGO"))
                    .await
                    .map_err(|erro| std::io::Error::other(format!("pareamento recusado: {erro}")))?;
                std::fs::write(&arquivo_do_token, &token)?;
                token
            }
        },
    };
    let servidor = ClienteServidor::new(base, token);

    let porta = std::env::var("LANCHEIRO_PORTA_LOCAL").unwrap_or_else(|_| "9123".into());
    let escuta = tokio::net::TcpListener::bind(format!("127.0.0.1:{porta}")).await?;
    let local = rotas_locais(
        agente.clone(),
        &variavel("LANCHEIRO_SEGREDO_LOCAL"),
        &variavel("LANCHEIRO_ORIGEM"),
    )?;
    tokio::spawn(async move { axum::serve(escuta, local).await });

    loop {
        if let Err(erro) = sincronizar(&agente, &servidor).await {
            eprintln!("sem contato com o servidor: {erro}");
        }
        if let Err(erro) = agente.processar_fila_local() {
            eprintln!("falha ao ler a fila local: {erro}");
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}
