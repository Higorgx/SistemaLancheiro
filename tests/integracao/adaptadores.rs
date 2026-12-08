//! H13: adaptadores fiscal e de pagamento com provedor falso (RF-11, RF-14, D-06, RT-07).
//! Os contratos são genéricos: o provedor real da Fase 12 ou 13 roda as mesmas funções.

use std::fs;

use app::adapters::fiscal::{self, EstadoFiscal, FiscalFalso, ItemNota, NotaParaEmitir, ProvedorFiscal};
use app::adapters::pagamentos::{
    self, EstadoCobranca, FormaCobranca, PagamentoFalso, PedidoCobranca, ProvedorPagamento,
};
use app::config::services::Provedores;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

fn uuid(final_do_id: u8) -> Uuid {
    Uuid::parse_str(&format!("0195f4a0-0000-7000-8000-0000000000{final_do_id:02}")).unwrap()
}

fn nota(final_do_id: u8, itens: usize) -> NotaParaEmitir {
    NotaParaEmitir {
        id: uuid(final_do_id),
        loja: 1,
        itens: (0..itens)
            .map(|_| ItemNota {
                descricao: "X-Salada".into(),
                quantidade: 1,
                valor_unitario_centavos: 2_500,
            })
            .collect(),
    }
}

fn pedido(final_do_id: u8, valor_centavos: i64) -> PedidoCobranca {
    PedidoCobranca {
        chave_idempotencia: uuid(final_do_id),
        forma: FormaCobranca::Pix,
        valor_centavos,
        descricao: "Pedido 12".into(),
    }
}

// CA1: contrato fiscal (autorizar, consultar, cancelar, inutilizar).
async fn contrato_fiscal(provedor: &impl ProvedorFiscal) {
    let autorizada = provedor.autorizar(&nota(1, 2)).await.unwrap();
    assert_eq!(autorizada.estado, EstadoFiscal::Autorizada);
    assert_eq!(autorizada.chave.len(), 44);
    assert!(autorizada.chave.bytes().all(|byte| byte.is_ascii_digit()));
    assert_eq!(
        provedor.autorizar(&nota(1, 2)).await.unwrap(),
        autorizada,
        "emissão repetida"
    );
    assert_eq!(provedor.consultar(&autorizada.chave).await.unwrap(), autorizada);

    let cancelada = provedor.cancelar(&autorizada.chave, "Cliente desistiu").await.unwrap();
    assert_eq!(cancelada.estado, EstadoFiscal::Cancelada);
    assert_eq!(cancelada.chave, autorizada.chave);
    assert_eq!(
        provedor.consultar(&autorizada.chave).await.unwrap().estado,
        EstadoFiscal::Cancelada
    );

    let rejeitada = provedor.autorizar(&nota(2, 0)).await.unwrap();
    assert!(matches!(rejeitada.estado, EstadoFiscal::Rejeitada { .. }));
    assert!(provedor.cancelar(&rejeitada.chave, "teste").await.is_err());
    assert!(provedor.consultar("0".repeat(44).as_str()).await.is_err());

    let faixa = provedor.inutilizar(1, 10, 12, "Numeração pulada").await.unwrap();
    assert_eq!((faixa.serie, faixa.inicio, faixa.fim), (1, 10, 12));
    assert!(!faixa.protocolo.is_empty());
    assert!(provedor.inutilizar(1, 12, 10, "faixa invertida").await.is_err());
}

// CA1 e CA3: contrato de pagamento (criar, consultar, cancelar, webhook) e idempotência.
async fn contrato_pagamento(provedor: &impl ProvedorPagamento, assinatura_valida: impl Fn(&[u8], &str) -> String) {
    let cobranca = provedor.criar_cobranca(&pedido(1, 3_000)).await.unwrap();
    assert_eq!(cobranca.estado, EstadoCobranca::Pendente);
    assert_eq!(cobranca.pedido, pedido(1, 3_000));
    assert!(!cobranca.codigo.is_empty());

    assert_eq!(
        provedor.criar_cobranca(&pedido(1, 3_000)).await.unwrap(),
        cobranca,
        "CA3"
    );
    assert!(
        provedor.criar_cobranca(&pedido(1, 9_999)).await.is_err(),
        "mesma chave, outro valor"
    );
    assert_ne!(
        provedor.criar_cobranca(&pedido(2, 3_000)).await.unwrap().id_externo,
        cobranca.id_externo
    );
    assert!(provedor.criar_cobranca(&pedido(3, 0)).await.is_err());

    assert_eq!(provedor.consultar(&cobranca.id_externo).await.unwrap(), cobranca);
    assert_eq!(
        provedor.cancelar(&cobranca.id_externo).await.unwrap().estado,
        EstadoCobranca::Cancelada
    );
    assert_eq!(
        provedor.consultar(&cobranca.id_externo).await.unwrap().estado,
        EstadoCobranca::Cancelada
    );
    assert!(provedor.consultar("nao-existe").await.is_err());

    let corpo = br#"{"id":"evento-1","estado":"paga"}"#;
    let assinatura = assinatura_valida(corpo, "segredo-da-loja");
    assert!(provedor.verificar_webhook(corpo, &assinatura, "segredo-da-loja"));
    assert!(!provedor.verificar_webhook(corpo, &assinatura, "segredo-de-outra-loja"));
    assert!(!provedor.verificar_webhook(
        br#"{"id":"evento-1","estado":"cancelada"}"#,
        &assinatura,
        "segredo-da-loja"
    ));
    assert!(!provedor.verificar_webhook(corpo, &assinatura, ""));
    assert!(!provedor.verificar_webhook(corpo, &assinatura[1..], "segredo-da-loja"));
}

#[tokio::test]
async fn provedor_fiscal_falso_cumpre_o_contrato() {
    contrato_fiscal(&FiscalFalso::default()).await;
}

#[tokio::test]
async fn provedor_de_pagamento_falso_cumpre_o_contrato() {
    contrato_pagamento(&PagamentoFalso::default(), PagamentoFalso::assinar).await;
}

// CA2: determinístico; duas instâncias independentes dão o mesmo resultado.
#[tokio::test]
async fn provedores_falsos_sao_deterministicos() {
    let fiscal = FiscalFalso::default().autorizar(&nota(5, 1)).await.unwrap();
    assert_eq!(FiscalFalso::default().autorizar(&nota(5, 1)).await.unwrap(), fiscal);

    let cobranca = PagamentoFalso::default()
        .criar_cobranca(&pedido(5, 1_000))
        .await
        .unwrap();
    assert_eq!(
        PagamentoFalso::default()
            .criar_cobranca(&pedido(5, 1_000))
            .await
            .unwrap(),
        cobranca
    );
}

// CA2 e CA4: o código dos adaptadores não usa rede nem lê variável de ambiente ou credencial.
#[test]
fn adaptadores_nao_usam_rede_nem_leem_credencial() {
    let proibidos = [
        "reqwest",
        "http::client",
        "client::",
        "TcpStream",
        "std::env",
        "env::var",
        "env!(",
        "Section<",
    ];
    for entrada in fs::read_dir("src/adapters").unwrap() {
        let caminho = entrada.unwrap().path();
        let codigo = fs::read_to_string(&caminho).unwrap();
        for proibido in proibidos {
            assert!(!codigo.contains(proibido), "{} usa {proibido}", caminho.display());
        }
    }
}

// CA4: sem configuração o provedor é o falso.
#[laravel::test]
async fn provedor_padrao_e_o_falso(_app: Application) -> laravel::Result<()> {
    let provedores = laravel::config().section::<Provedores>().clone();
    assert_eq!(
        (provedores.fiscal.as_str(), provedores.pagamento.as_str()),
        ("falso", "falso")
    );
    fiscal::provedor_configurado(&provedores)?;
    pagamentos::provedor_configurado(&provedores)?;
    Ok(())
}

fn app_com_provedor_real() -> Application {
    app::testing::configure()
        .with_envs([("FISCAL_PROVEDOR", "focus_nfe"), ("PAGAMENTO_PROVEDOR", "mercado_pago")])
        .create()
}

// CA4: provedor real ainda não existe; a configuração que pede um falha em vez de usar outro.
#[laravel::test(app = app_com_provedor_real)]
async fn provedor_real_ainda_nao_e_aceito(_app: Application) -> laravel::Result<()> {
    let provedores = laravel::config().section::<Provedores>().clone();
    let erro = fiscal::provedor_configurado(&provedores)
        .err()
        .expect("fiscal real recusado");
    assert!(erro.to_string().contains("focus_nfe"));
    assert!(pagamentos::provedor_configurado(&provedores).is_err());
    Ok(())
}

// Corpos binários diferentes (não UTF-8) não compartilham assinatura.
#[test]
fn assinatura_do_falso_cobre_os_bytes_do_corpo() {
    let primeiro = PagamentoFalso::assinar(&[0xff, 0x01], "segredo-da-loja");
    let segundo = PagamentoFalso::assinar(&[0xfe, 0x01], "segredo-da-loja");
    assert_ne!(primeiro, segundo);
    assert!(!PagamentoFalso::default().verificar_webhook(&[0xfe, 0x01], &primeiro, "segredo-da-loja"));
}
