//! H15: dados de demonstração (RF-19 CA1, RF-01).

use app::seeders::{self, SENHA_DEMONSTRACAO};
use app::tenant::em_loja;
use laravel::db;
use laravel::testing::prelude::*;

async fn lojas() -> laravel::Result<Vec<(i64, String)>> {
    app::tenant::na_plataforma(async |tx| {
        let linhas = db::query!(tx, "SELECT id, nome FROM lojas ORDER BY nome")
            .select()
            .await?;
        linhas
            .iter()
            .map(|linha| Ok((linha.try_get("id")?, linha.try_get("nome")?)))
            .collect()
    })
    .await
}

/// (loja, e-mail, perfil) de cada vínculo ativo, lidos loja por loja com o papel de loja.
async fn vinculos() -> laravel::Result<Vec<(String, String, String)>> {
    let mut todos = Vec::new();
    for (id, nome) in lojas().await? {
        let linhas = em_loja(id, async |tx| {
            db::query!(
                tx,
                "SELECT u.email, p.nome AS perfil
                 FROM vinculos_loja_usuario v
                 JOIN users u ON u.id = v.usuario_id
                 JOIN perfis p ON p.id = v.perfil_id
                 WHERE v.ativo
                 ORDER BY p.nome"
            )
            .select()
            .await
        })
        .await?;
        for linha in &linhas {
            todos.push((nome.clone(), linha.try_get("email")?, linha.try_get("perfil")?));
        }
    }
    Ok(todos)
}

async fn contagens() -> laravel::Result<(usize, i64, i64, i64)> {
    let lojas = lojas().await?;
    let usuarios = app::tenant::na_plataforma(async |tx| {
        Ok(db::query!(tx, "SELECT count(*) FROM users")
            .scalar::<i64>()
            .await?
            .unwrap_or(0))
    })
    .await?;
    let (mut perfis, mut vinculos) = (0, 0);
    for (id, _) in &lojas {
        let (p, v) = em_loja(*id, async |tx| {
            let p = db::query!(tx, "SELECT count(*) FROM perfis")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
            let v = db::query!(tx, "SELECT count(*) FROM vinculos_loja_usuario")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
            Ok((p, v))
        })
        .await?;
        perfis += p;
        vinculos += v;
    }
    Ok((lojas.len(), perfis, usuarios, vinculos))
}

fn par(loja: &str, email: &str, perfil: &str) -> (String, String, String) {
    (loja.into(), email.into(), perfil.into())
}

// CA1: duas lojas com proprietário, gerente, vendedor e contador; o contador é o mesmo login nas duas.
#[laravel::test]
async fn seeder_cria_duas_lojas_com_um_usuario_por_perfil(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    assert_eq!(
        vinculos().await?,
        vec![
            par("Hamburgueria Centro", "contador@lancheiro.test", "Contador"),
            par("Hamburgueria Centro", "gerente@hamburgueriacentro.test", "Gerente"),
            par(
                "Hamburgueria Centro",
                "proprietario@hamburgueriacentro.test",
                "Proprietário"
            ),
            par("Hamburgueria Centro", "vendedor@hamburgueriacentro.test", "Vendedor"),
            par("Lancheria do Zé", "contador@lancheiro.test", "Contador"),
            par("Lancheria do Zé", "gerente@lancheriadoze.test", "Gerente"),
            par("Lancheria do Zé", "proprietario@lancheriadoze.test", "Proprietário"),
            par("Lancheria do Zé", "vendedor@lancheriadoze.test", "Vendedor"),
        ]
    );

    // Os usuários entram com a senha de demonstração.
    app.post("/login")
        .form([("email", "contador@lancheiro.test"), ("password", SENHA_DEMONSTRACAO)])
        .await
        .assert_redirect_to("/lojas");

    Ok(())
}

// CA2: rodar duas vezes não duplica lojas, perfis, usuários nem vínculos.
#[laravel::test]
async fn seeder_roda_duas_vezes_sem_duplicar(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let antes = contagens().await?;

    app.seed(seeders::database).await;

    let depois = contagens().await?;
    assert_eq!(antes, (2, 8, 7, 8));
    assert_eq!(depois, antes);

    Ok(())
}

// Os dados de demonstração (senha pública) nunca entram num banco de produção.
#[test]
fn seeder_de_demonstracao_recusa_producao() {
    use laravel::config::app::Environment;

    let erro = seeders::recusar_em_producao(&Environment::Production).expect_err("o seeder não roda em produção");
    assert!(erro.to_string().contains("produção"), "{erro}");
    seeders::recusar_em_producao(&Environment::Local).unwrap();
}
