// H101 CA4: o QR Code e o copia e cola do Pix vão para a fila de impressão (RF-10 CA7).

use crate::comum;

use app::impressao::escpos;
use app::pix::{decodificar, txid_da_venda};
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn entrar(app: &Application, email: &str, senha: &str) -> TestResponse {
    app.post("/login").form([("email", email), ("password", senha)]).await
}

async fn loja_do_ze() -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja do Zé"))
}

async fn cadastrar_chave(loja: i64) -> laravel::Result<()> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO chaves_pix (tenant_id, modo, tipo, chave, recebedor, cidade, created_at, updated_at)
             VALUES ({loja}, 'chave', 'email', 'loja@ze.com.br', 'Lancheria do Zé', 'São Paulo', now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
}

#[laravel::test]
async fn pix_vai_para_a_fila_de_impressao_com_qr_code(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    let vendedor = entrar(&app, "vendedor@lancheriadoze.test", SENHA_DEMONSTRACAO).await;
    let venda = Uuid::parse_str("0d7c8f3e-1a2b-4c5d-8e9f-001122334455").unwrap();
    let pedido = json!({ "venda": venda, "valor_centavos": 4300 });

    // Loja sem chave: nada vai para a fila.
    app.post("/pix/impressoes")
        .with_cookies_from(&vendedor)
        .json(&pedido)
        .await
        .assert_invalid_messages(&[("venda", "A loja não tem chave Pix cadastrada.")]);

    cadastrar_chave(loja).await?;
    app.post("/pix/impressoes")
        .with_cookies_from(&vendedor)
        .json(&pedido)
        .await
        .assert_status(201);

    let documentos = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT tipo, conteudo, estado FROM documentos_impressao WHERE tipo = 'pix'"
        )
        .select_as::<(String, String, String)>()
        .await
    })
    .await?;
    assert_eq!(documentos.len(), 1);
    let (_, conteudo, estado) = &documentos[0];
    assert_eq!(estado, "pendente");
    let qr = conteudo
        .lines()
        .find_map(|linha| linha.strip_prefix(escpos::QR))
        .expect("linha do QR Code");
    assert!(conteudo.contains(&format!("Copia e cola:\n{qr}")), "{conteudo}");
    assert!(conteudo.contains("Valor: R$ 43,00"), "{conteudo}");

    let campos = decodificar(qr).expect("BR Code válido");
    assert_eq!(campos["26.01"], "loja@ze.com.br");
    assert_eq!(campos["54"], "43.00");
    assert_eq!(campos["59"], "Lancheria do Ze");
    assert_eq!(campos["60"], "Sao Paulo");
    assert_eq!(campos["62.05"], txid_da_venda(venda));

    // A impressora recebe o comando de QR Code com o mesmo código.
    let bytes = escpos::renderizar(conteudo);
    assert!(bytes.windows(qr.len()).any(|janela| janela == qr.as_bytes()));
    assert!(!bytes.windows(4).any(|janela| janela == b"[qr]"));
    Ok(())
}

#[laravel::test]
async fn quem_nao_vende_nao_imprime_pix(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let loja = loja_do_ze().await?;
    cadastrar_chave(loja).await?;
    let contador = comum::criar_usuario_com_senha("Carla Contadora", "contadora@lancheriadoze.test").await?;
    let contador_id = contador.id as i64;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({loja}, {contador_id}, (SELECT id FROM perfis WHERE chave = 'contador'), now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    let sessao = entrar(&app, "contadora@lancheriadoze.test", "senha-forte-123").await;
    app.post("/pix/impressoes")
        .with_cookies_from(&sessao)
        .json(&json!({ "venda": "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee", "valor_centavos": 100 }))
        .await
        .assert_forbidden();
    Ok(())
}
