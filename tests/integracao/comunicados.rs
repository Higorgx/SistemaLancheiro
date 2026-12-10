//! Comunicados da plataforma (H158, D-114).

use crate::plataforma::da_equipe;

use app::plataforma::Papel;
use app::seeders::SENHA_DEMONSTRACAO;
use app::tenant::na_plataforma;
use laravel::db;
use laravel::testing::prelude::*;

// H158 CA1: o dono da plataforma publica para todas as lojas ou por plano, com início e fim; a
// faixa aparece só na loja certa e só no período; tirar do ar some na hora.
#[laravel::test]
async fn comunicado_aparece_para_a_loja_certa_no_periodo(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let (_, dono) = da_equipe(&app, "Ana", "ana@lancheiro.test", Papel::Dono).await;
    let (_, suporte) = da_equipe(&app, "Bia", "bia@lancheiro.test", Papel::Suporte).await;
    let loja = app
        .post("/login")
        .form([
            ("email", "proprietario@lancheriadoze.test"),
            ("password", SENHA_DEMONSTRACAO),
        ])
        .await;
    let (ze, balcao) = na_plataforma(async |tx| {
        let ze = db::query!(tx, "SELECT id FROM lojas WHERE nome = 'Lancheria do Zé'")
            .scalar::<i64>()
            .await?
            .expect("loja");
        let balcao = db::query!(tx, "SELECT id FROM planos WHERE nome = 'Balcão'")
            .scalar::<i64>()
            .await?
            .expect("plano");
        db::query!(
            tx,
            "INSERT INTO assinaturas (loja_id, plano_id, estado) SELECT {ze}, id, 'ativa' FROM planos WHERE nome = 'Delivery'"
        )
        .statement()
        .await?;
        Ok((ze, balcao))
    })
    .await?;
    let _ = ze;
    let horas = db::query!(
        "SELECT jsonb_object_agg(h, to_char((now() AT TIME ZONE 'America/Sao_Paulo') + make_interval(hours => h),
                                             'YYYY-MM-DD\"T\"HH24:MI'))::text
         FROM unnest(ARRAY[-1, 1, 2, 20, 30]) h"
    )
    .scalar::<String>()
    .await?
    .unwrap_or_default();
    let horas: std::collections::HashMap<String, String> = serde_json::from_str(&horas)?;
    let quando = |h: i64| horas[&h.to_string()].clone();
    let publicar = |texto: &str, plano: Option<i64>, de: i64, ate: i64| {
        let mut campos = vec![
            ("texto", texto.to_string()),
            ("inicio", quando(de)),
            ("fim", quando(ate)),
        ];
        if let Some(plano) = plano {
            campos.push(("plano_id", plano.to_string()));
        }
        campos
    };

    app.post("/plataforma/comunicados")
        .with_cookies_from(&suporte)
        .form(publicar("Manutenção", None, -1, 2))
        .await
        .assert_forbidden();
    app.post("/plataforma/comunicados")
        .with_cookies_from(&dono)
        .form(publicar("Ao contrário", None, 2, 1))
        .await
        .assert_invalid(&["fim"]);
    for (texto, plano, de, ate) in [
        ("Manutenção hoje às 23 h", None, -1, 2),
        ("Só para o Balcão", Some(balcao), -1, 2),
        ("Amanhã tem novidade", None, 20, 30),
    ] {
        app.post("/plataforma/comunicados")
            .with_cookies_from(&dono)
            .form(publicar(texto, plano, de, ate))
            .await
            .assert_redirect_to("/plataforma/comunicados");
    }

    let na_loja = app.get("/produtos").with_cookies_from(&loja).await;
    na_loja
        .assert_inertia()
        .equals("auth.comunicados.0.texto", "Manutenção hoje às 23 h");
    let vistos = na_loja
        .assert_inertia()
        .prop("auth.comunicados")
        .and_then(|lista| lista.as_array().map(Vec::len));
    assert_eq!(vistos, Some(1), "nem o do outro plano nem o agendado");

    let id = na_plataforma(async |tx| {
        db::query!(tx, "SELECT id FROM comunicados WHERE texto = 'Manutenção hoje às 23 h'")
            .scalar::<i64>()
            .await
    })
    .await?
    .expect("comunicado");
    app.delete(format!("/plataforma/comunicados/{id}"))
        .with_cookies_from(&dono)
        .await
        .assert_redirect_to("/plataforma/comunicados");
    app.get("/produtos")
        .with_cookies_from(&loja)
        .await
        .assert_inertia()
        .equals("auth.comunicados", serde_json::json!([]));
    app.get("/plataforma/comunicados")
        .with_cookies_from(&dono)
        .await
        .assert_inertia()
        .equals("comunicados.0.situacao", "agendado");
    Ok(())
}
