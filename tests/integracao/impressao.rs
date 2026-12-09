//! H12: fila de impressão no servidor e agente com impressora simulada (RF-06, RF-18, RNF-06, INT-05).

use crate::comum;

use std::fs;
use std::path::PathBuf;

use app::impressao::agente::{Agente, Entrega, ImpressoraArquivo};
use app::impressao::{self, DocumentoParaImprimir, Resultado, ResultadoImpressao, escpos};
use comum::*;
use laravel::testing::prelude::*;
use serde_json::json;

fn pasta_de_teste(nome: &str) -> PathBuf {
    let pasta = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("impressao").join(nome);
    let _ = fs::remove_dir_all(&pasta);
    fs::create_dir_all(&pasta).unwrap();
    pasta
}

fn resultado_json(resultado: Resultado, motivo: Option<&str>) -> serde_json::Value {
    // O mesmo tipo que o agente envia, para o teste não divergir do agente.
    serde_json::to_value(ResultadoImpressao {
        resultado,
        motivo: motivo.map(str::to_string),
    })
    .unwrap()
}

// CA1: o documento nasce na fila com UUID, loja, tipo, conteúdo e estado `pendente`.
#[laravel::test]
async fn documento_nasce_pendente_na_fila_da_loja(_app: Application) -> laravel::Result<()> {
    let loja = criar_loja("Lancheria do Zé").await?.id;

    let documento = impressao::enfileirar(loja, "pedido_cozinha", "Pedido 12\n1 X-Salada", None).await?;

    assert!(!documento.id.is_nil());
    assert_eq!(documento.tenant_id, loja);
    assert_eq!(documento.tipo, "pedido_cozinha");
    assert_eq!(documento.conteudo, "Pedido 12\n1 X-Salada");
    assert_eq!(documento.estado, "pendente");
    assert_eq!(documento.tentativas, 0);
    assert_eq!(
        impressao::fila_da_loja(loja).await?,
        vec![DocumentoParaImprimir {
            id: documento.id,
            tipo: "pedido_cozinha".into(),
            conteudo: "Pedido 12\n1 X-Salada".into(),
            saida: None,
        }]
    );

    Ok(())
}

// CA2: o agente autenticado pelo token da loja busca só documentos da própria loja.
#[laravel::test]
async fn agente_busca_so_a_fila_da_propria_loja(app: Application) -> laravel::Result<()> {
    let ze = criar_loja("Lancheria do Zé").await?.id;
    let centro = criar_loja("Hamburgueria Centro").await?.id;
    let do_ze = impressao::enfileirar(ze, "pedido_cozinha", "Pedido do Zé", None).await?;
    impressao::enfileirar(centro, "pedido_cozinha", "Pedido do Centro", None).await?;
    let (_, token_ze) = impressao::criar_agente(ze, "Caixa do Zé").await?;

    let resposta = app.get("/agente/documentos").token(&token_ze).await;
    resposta.assert_ok();
    assert_eq!(
        resposta.json(),
        json!([{ "id": do_ze.id, "tipo": "pedido_cozinha", "conteudo": "Pedido do Zé" }])
    );

    Ok(())
}

// CA2: token ausente, malformado, com segredo errado, apontando outra loja ou de agente revogado não entra.
#[laravel::test]
async fn token_invalido_nao_acessa_a_fila(app: Application) -> laravel::Result<()> {
    let ze = criar_loja("Lancheria do Zé").await?.id;
    let centro = criar_loja("Hamburgueria Centro").await?.id;
    impressao::enfileirar(centro, "pedido_cozinha", "Pedido do Centro", None).await?;
    let (agente, token) = impressao::criar_agente(ze, "Caixa do Zé").await?;
    let segredo = token.rsplit('.').next().unwrap();

    app.get("/agente/documentos").await.assert_unauthorized();
    for invalido in [
        "lixo".to_string(),
        format!("{ze}.{}.segredo-errado", agente.id),
        format!("{centro}.{}.{segredo}", agente.id),
    ] {
        app.get("/agente/documentos")
            .token(&invalido)
            .await
            .assert_unauthorized();
    }

    let agente_id = agente.id;
    app::tenant::em_loja(ze, async |tx| {
        laravel::db::query!(
            tx,
            "UPDATE agentes_impressao SET revogado_em = now() WHERE id = {agente_id}"
        )
        .update()
        .await
    })
    .await?;
    app.get("/agente/documentos").token(&token).await.assert_unauthorized();

    // Sem token, o resultado é recusado antes de o corpo ser validado: 401, não 422 com os campos.
    let documento = impressao::enfileirar(ze, "pedido_cozinha", "Pedido do Zé", None).await?;
    app.post(&format!("/agente/documentos/{}/resultado", documento.id))
        .json(json!({ "resultado": "falha" }))
        .await
        .assert_unauthorized();

    Ok(())
}

// CA2: o agente não altera documento de outra loja, nem sabendo o UUID.
#[laravel::test]
async fn agente_nao_informa_resultado_de_documento_de_outra_loja(app: Application) -> laravel::Result<()> {
    let ze = criar_loja("Lancheria do Zé").await?.id;
    let centro = criar_loja("Hamburgueria Centro").await?.id;
    let do_centro = impressao::enfileirar(centro, "pedido_cozinha", "Pedido do Centro", None).await?;
    let (_, token_ze) = impressao::criar_agente(ze, "Caixa do Zé").await?;

    app.post(&format!("/agente/documentos/{}/resultado", do_centro.id))
        .token(&token_ze)
        .json(resultado_json(Resultado::Impresso, None))
        .await
        .assert_not_found();
    assert_eq!(impressao::fila_da_loja(centro).await?.len(), 1);

    Ok(())
}

// CA3: a impressora simulada grava o ESC/POS em arquivo; o sucesso marca `impresso`.
#[laravel::test]
async fn impressao_simulada_grava_escpos_e_marca_impresso(app: Application) -> laravel::Result<()> {
    let loja = criar_loja("Lancheria do Zé").await?.id;
    let documento = impressao::enfileirar(loja, "pedido_cozinha", "Pedido 7\nPão de queijo", None).await?;
    let (_, token) = impressao::criar_agente(loja, "Caixa").await?;
    let pasta = pasta_de_teste("sucesso");
    let saida = pasta.join("impressora.bin");
    let agente = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados"))?;

    let fila: Vec<DocumentoParaImprimir> =
        serde_json::from_value(app.get("/agente/documentos").token(&token).await.json()).unwrap();
    assert_eq!(agente.imprimir(&fila[0])?, Entrega::Impresso);
    assert_eq!(fs::read(&saida)?, escpos::renderizar("Pedido 7\nPão de queijo"));
    assert!(fs::read(&saida)?.starts_with(&[0x1B, 0x40]));

    app.post(&format!("/agente/documentos/{}/resultado", documento.id))
        .token(&token)
        .json(resultado_json(Resultado::Impresso, None))
        .await
        .assert_no_content();

    let salvo = app::tenant::em_loja(loja, async |_| impressao::DocumentoImpressao::find(documento.id).await)
        .await?
        .expect("documento");
    assert_eq!(salvo.estado, "impresso");
    assert!(salvo.impresso_em.is_some());
    assert!(impressao::fila_da_loja(loja).await?.is_empty());

    Ok(())
}

// CA4: falha marca `falha`, mantém o documento na fila para nova tentativa e conta tentativas.
#[laravel::test]
async fn falha_mantem_na_fila_e_conta_tentativas(app: Application) -> laravel::Result<()> {
    let loja = criar_loja("Lancheria do Zé").await?.id;
    let documento = impressao::enfileirar(loja, "pedido_cozinha", "Pedido 9", None).await?;
    let (_, token) = impressao::criar_agente(loja, "Caixa").await?;
    let rota = format!("/agente/documentos/{}/resultado", documento.id);

    for _ in 0..2 {
        app.post(&rota)
            .token(&token)
            .json(resultado_json(Resultado::Falha, Some("Impressora sem papel")))
            .await
            .assert_no_content();
    }
    app.post(&rota)
        .token(&token)
        .json(resultado_json(Resultado::Falha, None))
        .await
        .assert_unprocessable();

    let salvo = app::tenant::em_loja(loja, async |_| impressao::DocumentoImpressao::find(documento.id).await)
        .await?
        .expect("documento");
    assert_eq!(salvo.estado, "falha");
    assert_eq!(salvo.tentativas, 2);
    assert_eq!(salvo.ultimo_erro.as_deref(), Some("Impressora sem papel"));
    assert_eq!(impressao::fila_da_loja(loja).await?.len(), 1);

    Ok(())
}

// CA4 no agente: o que falha no caminho local fica na fila em disco e sai quando imprime.
#[test]
fn falha_no_caminho_local_fica_na_fila_do_agente() {
    let pasta = pasta_de_teste("falha-local");
    let saida = pasta.join("ainda-nao-existe").join("impressora.bin");
    let agente = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap();
    let documento = DocumentoParaImprimir {
        id: laravel::str::Uuid::parse_str("0195f4a0-0000-7000-8000-000000000001").unwrap(),
        tipo: "pedido_cozinha".into(),
        conteudo: "Pedido 3".into(),
        saida: None,
    };

    agente.guardar_local(&documento).unwrap();
    let primeira = agente.processar_fila_local().unwrap();
    assert!(primeira[0].1.is_err());
    assert_eq!(agente.fila_local().unwrap(), 1);

    fs::create_dir_all(saida.parent().unwrap()).unwrap();
    let segunda = agente.processar_fila_local().unwrap();
    assert_eq!(segunda[0].1.as_ref().unwrap(), &Entrega::Impresso);
    assert_eq!(agente.fila_local().unwrap(), 0);
    assert_eq!(fs::read(&saida).unwrap(), escpos::renderizar("Pedido 3"));
}

// CA5: o mesmo UUID pelos dois caminhos (e depois de reiniciar o agente) imprime uma vez só.
#[test]
fn mesmo_documento_nao_imprime_duas_vezes() {
    let pasta = pasta_de_teste("repetido");
    let saida = pasta.join("impressora.bin");
    let documento = DocumentoParaImprimir {
        id: laravel::str::Uuid::parse_str("0195f4a0-0000-7000-8000-000000000002").unwrap(),
        tipo: "pedido_cozinha".into(),
        conteudo: "Pedido 5".into(),
        saida: None,
    };

    let agente = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap();
    agente.guardar_local(&documento).unwrap();
    assert_eq!(
        agente.processar_fila_local().unwrap()[0].1.as_ref().unwrap(),
        &Entrega::Impresso
    );
    assert_eq!(agente.imprimir(&documento).unwrap(), Entrega::Repetido);
    drop(agente);

    let reiniciado = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap();
    assert_eq!(reiniciado.imprimir(&documento).unwrap(), Entrega::Repetido);
    assert_eq!(fs::read(&saida).unwrap(), escpos::renderizar("Pedido 5"));
}

// CA4 no agente: um arquivo corrompido (queda de energia no meio da gravação) não trava a fila.
#[test]
fn arquivo_corrompido_nao_trava_a_fila_local() {
    let pasta = pasta_de_teste("corrompido");
    let saida = pasta.join("impressora.bin");
    let agente = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap();
    fs::write(
        pasta.join("dados/fila/0195f4a0-0000-7000-8000-00000000000a.json"),
        b"{\"id\": \"0195",
    )
    .unwrap();
    let documento = DocumentoParaImprimir {
        id: laravel::str::Uuid::parse_str("0195f4a0-0000-7000-8000-00000000000b").unwrap(),
        tipo: "pedido_cozinha".into(),
        conteudo: "Pedido 8".into(),
        saida: None,
    };
    agente.guardar_local(&documento).unwrap();

    let resultados = agente.processar_fila_local().unwrap();

    assert_eq!(resultados.len(), 1);
    assert_eq!(resultados[0].1.as_ref().unwrap(), &Entrega::Impresso);
    assert_eq!(fs::read(&saida).unwrap(), escpos::renderizar("Pedido 8"));
    assert_eq!(agente.fila_local().unwrap(), 0);
    assert!(
        pasta
            .join("dados/fila/invalidos/0195f4a0-0000-7000-8000-00000000000a.json")
            .exists()
    );
    assert!(
        !pasta
            .join("dados/fila/0195f4a0-0000-7000-8000-00000000000b.tmp")
            .exists()
    );
}

// CA5: se o registro do que foi impresso falhar, o documento não é impresso de novo.
#[test]
fn falha_ao_registrar_o_impresso_nao_imprime_de_novo() {
    let pasta = pasta_de_teste("registro-falha");
    let saida = pasta.join("impressora.bin");
    let agente = Agente::abrir(ImpressoraArquivo { saida: saida.clone() }, pasta.join("dados")).unwrap();
    // Um diretório no lugar do arquivo faz a gravação de impressos.txt falhar.
    fs::create_dir_all(pasta.join("dados/impressos.txt")).unwrap();
    let documento = DocumentoParaImprimir {
        id: laravel::str::Uuid::parse_str("0195f4a0-0000-7000-8000-00000000000c").unwrap(),
        tipo: "pedido_cozinha".into(),
        conteudo: "Pedido 9".into(),
        saida: None,
    };

    assert_eq!(agente.imprimir(&documento).unwrap(), Entrega::Impresso);
    assert_eq!(agente.imprimir(&documento).unwrap(), Entrega::Repetido);
    assert_eq!(fs::read(&saida).unwrap(), escpos::renderizar("Pedido 9"));
}

// O mesmo UUID de documento em duas lojas não colide (a chave inclui a loja).
#[laravel::test]
async fn mesmo_uuid_de_documento_em_outra_loja_nao_colide(_app: Application) -> laravel::Result<()> {
    let ze = criar_loja("Lancheria do Zé").await?.id;
    let centro = criar_loja("Hamburgueria Centro").await?.id;
    let id = laravel::str::Uuid::parse_str("0195f4a0-0000-7000-8000-00000000000d").unwrap();

    for loja in [ze, centro] {
        let linhas = app::tenant::em_loja(loja, async |tx| {
            Ok(tx
                .query(
                    "INSERT INTO documentos_impressao (id, tenant_id, tipo, conteudo, created_at, updated_at)
                     VALUES ($1, $2, 'pedido_cozinha', 'Pedido 1', now(), now())",
                )
                .bind(id)
                .bind(loja)
                .insert()
                .await?
                .rows_affected())
        })
        .await?;
        assert_eq!(linhas, 1);
    }

    Ok(())
}

// Impressora de rede (porta RAW, em geral 9100): o agente manda o ESC/POS pela conexão TCP; com a
// impressora desligada, falha e o documento fica na fila até ela voltar.
#[test]
fn impressora_de_rede_recebe_o_esc_pos_pela_conexao() {
    use std::io::Read;
    use std::net::TcpListener;

    let pasta = pasta_de_teste("rede");
    let impressora = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = impressora.local_addr().unwrap();
    let agente = Agente::abrir(
        ImpressoraArquivo {
            saida: format!("tcp://{endereco}").into(),
        },
        pasta.join("dados"),
    )
    .unwrap();
    let documento = |id: &str, conteudo: &str| DocumentoParaImprimir {
        id: laravel::str::Uuid::parse_str(id).unwrap(),
        tipo: "pedido_cozinha".into(),
        conteudo: conteudo.into(),
        saida: None,
    };
    let recebido = std::thread::spawn(move || {
        let (mut conexao, _) = impressora.accept().unwrap();
        let mut bytes = Vec::new();
        conexao.read_to_end(&mut bytes).unwrap();
        bytes
    });
    assert_eq!(
        agente
            .imprimir(&documento("0195f4a0-0000-7000-8000-0000000000c1", "Pedido 7"))
            .unwrap(),
        Entrega::Impresso
    );
    assert_eq!(recebido.join().unwrap(), escpos::renderizar("Pedido 7"));

    // Desligada: ninguém escuta na porta.
    let desligada = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let sem_rede = Agente::abrir(
        ImpressoraArquivo {
            saida: format!("tcp://{desligada}").into(),
        },
        pasta.join("dados-desligada"),
    )
    .unwrap();
    let pedido = documento("0195f4a0-0000-7000-8000-0000000000c2", "Pedido 8");
    sem_rede.guardar_local(&pedido).unwrap();
    assert!(sem_rede.processar_fila_local().unwrap()[0].1.is_err());
    assert_eq!(sem_rede.fila_local().unwrap(), 1);
}

// Cada documento vai para a impressora do ponto dele (caixa, balcão, cozinha): rede vira
// `tcp://IP:9100` e USB é o caminho do dispositivo. Ponto sem impressora usa a saída padrão do agente.
#[laravel::test]
async fn documento_leva_a_impressora_do_ponto(_app: Application) -> laravel::Result<()> {
    let loja = criar_loja("Lancheria do Zé").await?.id;
    app::tenant::em_loja(loja, async |tx| {
        laravel::db::query!(
            tx,
            "WITH cozinha AS (
                 INSERT INTO impressoras (tenant_id, nome, conexao, endereco, largura_mm, created_at, updated_at)
                 VALUES ({loja}, 'Cozinha', 'rede', '192.168.0.50', 80, now(), now()) RETURNING id),
             caixa AS (
                 INSERT INTO impressoras (tenant_id, nome, conexao, endereco, largura_mm, created_at, updated_at)
                 VALUES ({loja}, 'Caixa', 'usb', '/dev/usb/lp0', 58, now(), now()) RETURNING id)
             INSERT INTO pontos_de_impressao (tenant_id, ponto, impressora_id, created_at, updated_at)
             SELECT {loja}, 'cozinha', id, now(), now() FROM cozinha
             UNION ALL SELECT {loja}, 'caixa', id, now(), now() FROM caixa"
        )
        .statement()
        .await
    })
    .await?;
    impressao::enfileirar(loja, "comanda_cozinha", "Pedido 1", None).await?;
    impressao::enfileirar(loja, "pagamento", "Pago", None).await?;
    impressao::enfileirar(loja, "ficha", "Ficha", None).await?;

    let saidas: Vec<(String, Option<String>)> = impressao::fila_da_loja(loja)
        .await?
        .into_iter()
        .map(|documento| (documento.tipo, documento.saida))
        .collect();
    assert!(saidas.contains(&("comanda_cozinha".into(), Some("tcp://192.168.0.50:9100".into()))));
    assert!(saidas.contains(&("pagamento".into(), Some("/dev/usb/lp0".into()))));
    assert!(
        saidas.contains(&("ficha".into(), None)),
        "balcão sem impressora: {saidas:?}"
    );
    assert_eq!(
        impressao::saida_da_impressora("rede", "10.0.0.9:9101"),
        "tcp://10.0.0.9:9101"
    );
    Ok(())
}
