// H24: autorização sensível na hora com registro do autorizador (RF-19 CA4, RN-03, RNF-04).

mod comum;

use app::autorizacao::{self, AcaoSensivel, Pedido, Recusa};
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::testing::prelude::*;

async fn id_da_loja(nome: &'static str) -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM lojas WHERE nome = {nome}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("loja"))
}

async fn id_do_usuario(email: &'static str) -> laravel::Result<i64> {
    Ok(na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM users WHERE email = {email}")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("usuário"))
}

async fn pedir(loja: i64, solicitante: i64, email: &str, senha: &str) -> laravel::Result<Result<i64, Recusa>> {
    autorizacao::sensivel(Pedido {
        loja,
        solicitante_id: solicitante,
        acao: AcaoSensivel::Cancelamento,
        email,
        senha,
        motivo: "Cliente desistiu do pedido",
    })
    .await
}

async fn auditorias(loja: i64) -> laravel::Result<i64> {
    Ok(em_loja(loja, async |tx| {
        db::query!(tx, "SELECT count(*) FROM auditorias").scalar::<i64>().await
    })
    .await?
    .unwrap_or(0))
}

// CA1 e CA2: Gerente ou Proprietário ativo da loja autoriza na hora; a auditoria guarda ação,
// quem pediu, quem autorizou, motivo e data/hora.
#[laravel::test]
async fn gerente_ou_proprietario_autoriza_e_fica_na_auditoria(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = id_da_loja("Lancheria do Zé").await?;
    let vendedor = id_do_usuario("vendedor@lancheriadoze.test").await?;
    let gerente = id_do_usuario("gerente@lancheriadoze.test").await?;

    let auditoria = pedir(ze, vendedor, "Gerente@LancheriaDoZe.test", SENHA_DEMONSTRACAO)
        .await?
        .expect("autorização aceita");
    pedir(ze, vendedor, "proprietario@lancheriadoze.test", SENHA_DEMONSTRACAO)
        .await?
        .expect("proprietário também autoriza");

    let (acao, usuario, autorizador, motivo, recente) = em_loja(ze, async |tx| {
        db::query!(
            tx,
            "SELECT acao, usuario_id, autorizador_id, motivo, created_at > now() - interval '1 minute'
             FROM auditorias WHERE id = {auditoria}"
        )
        .select_as::<(String, i64, i64, String, bool)>()
        .await
    })
    .await?
    .into_iter()
    .next()
    .expect("auditoria gravada");
    assert_eq!(acao, "cancelamento");
    assert_eq!(usuario, vendedor);
    assert_eq!(autorizador, gerente);
    assert_eq!(motivo, "Cliente desistiu do pedido");
    assert!(recente, "data/hora da autorização");
    assert_eq!(auditorias(ze).await?, 2);

    Ok(())
}

// CA3: sem perfil adequado, de outra loja, inativo ou com senha errada: recusa e nenhuma auditoria.
#[laravel::test]
async fn autorizador_inadequado_e_recusado_sem_auditoria(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = id_da_loja("Lancheria do Zé").await?;
    let vendedor = id_do_usuario("vendedor@lancheriadoze.test").await?;

    // Perfil sem poder de autorizar: o contador e o próprio vendedor.
    for email in ["contador@lancheiro.test", "vendedor@lancheriadoze.test"] {
        assert_eq!(
            pedir(ze, vendedor, email, SENHA_DEMONSTRACAO).await?,
            Err(Recusa::SemPerfilParaAutorizar)
        );
    }
    // Proprietária de outra loja, senha errada e e-mail sem conta.
    for (email, senha) in [
        ("proprietario@hamburgueriacentro.test", SENHA_DEMONSTRACAO),
        ("gerente@lancheriadoze.test", "senha-errada"),
        ("ninguem@lugar.test", SENHA_DEMONSTRACAO),
    ] {
        assert_eq!(
            pedir(ze, vendedor, email, senha).await?,
            Err(Recusa::CredenciaisInvalidas)
        );
    }
    // Gerente com vínculo desativado.
    let gerente = id_do_usuario("gerente@lancheriadoze.test").await?;
    em_loja(ze, async |tx| {
        db::query!(
            tx,
            "UPDATE vinculos_loja_usuario SET ativo = false WHERE usuario_id = {gerente}"
        )
        .update()
        .await
    })
    .await?;
    assert_eq!(
        pedir(ze, vendedor, "gerente@lancheriadoze.test", SENHA_DEMONSTRACAO).await?,
        Err(Recusa::CredenciaisInvalidas)
    );
    assert_eq!(auditorias(ze).await?, 0);

    Ok(())
}

// Senha de quem autoriza não pode ser testada sem fim: a sexta tentativa no minuto é recusada.
#[laravel::test]
async fn tentativas_de_senha_tem_limite(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let ze = id_da_loja("Lancheria do Zé").await?;
    let vendedor = id_do_usuario("vendedor@lancheriadoze.test").await?;

    for _ in 0..5 {
        pedir(ze, vendedor, "gerente@lancheriadoze.test", "senha-errada")
            .await?
            .unwrap_err();
    }
    assert_eq!(
        pedir(ze, vendedor, "gerente@lancheriadoze.test", SENHA_DEMONSTRACAO).await?,
        Err(Recusa::MuitasTentativas)
    );
    assert_eq!(auditorias(ze).await?, 0);

    Ok(())
}
