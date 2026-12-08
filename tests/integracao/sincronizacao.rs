//! H14: sincronização idempotente dos eventos do aparelho (RF-23 CA3 e CA5, D-07, D-09).

use crate::comum;

use app::models::User;
use app::tenant::em_loja;
use comum::*;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn evento(id: &str, loja: i64, tipo: &str, sequencia: i64) -> Value {
    json!({
        "id": id,
        "loja": loja,
        "tipo": tipo,
        "aparelho": "caixa-1",
        "sequencia": sequencia,
        "criado_em": "2026-12-07T21:00:00-03:00",
        "dados": { "numero": "A-0001", "itens": [{ "produto": 1, "quantidade": 2 }] },
    })
}

const UM: &str = "0195f4a0-0000-7000-8000-000000000001";
const DOIS: &str = "0195f4a0-0000-7000-8000-000000000002";

async fn enviar(app: &Application, usuario: &User, loja: i64, eventos: Vec<Value>) -> TestResponse {
    app.post("/sync/eventos")
        .acting_as(usuario)
        .with_session(json!({ "loja_id": loja }))
        .json(json!({ "eventos": eventos }))
        .await
}

async fn eventos_gravados(loja: i64) -> laravel::Result<Vec<(String, String, Option<String>, Value)>> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "SELECT id::text AS id, estado, motivo, dados FROM eventos_sincronizacao ORDER BY sequencia"
        )
        .select()
        .await?;
        linhas
            .iter()
            .map(|linha| {
                Ok((
                    linha.try_get::<String>("id")?,
                    linha.try_get::<String>("estado")?,
                    linha.try_get::<Option<String>>("motivo")?,
                    linha.try_get::<Value>("dados")?,
                ))
            })
            .collect()
    })
    .await
}

async fn vendedor_da_loja() -> laravel::Result<(User, i64)> {
    let usuario = criar_usuario().await?;
    let loja = criar_loja("Lancheria do Zé").await?.id;
    vincular(&usuario, loja, "Vendedor").await?;
    Ok((usuario, loja))
}

// CA1 e CA3: o lote volta com o estado de cada evento, na ordem do aparelho; tipo desconhecido
// fica `rejeitado` com motivo e gravado, nunca descartado em silêncio.
#[laravel::test]
async fn lote_responde_o_estado_de_cada_evento_e_guarda_os_rejeitados(app: Application) -> laravel::Result<()> {
    let (usuario, loja) = vendedor_da_loja().await?;

    let resposta = enviar(
        &app,
        &usuario,
        loja,
        vec![
            evento(DOIS, loja, "tipo_inexistente", 2),
            evento(UM, loja, "venda_futura", 1),
        ],
    )
    .await;
    resposta.assert_ok();
    assert_eq!(
        resposta.json(),
        json!([
            { "id": UM, "estado": "rejeitado", "motivo": "Tipo de evento desconhecido: venda_futura" },
            { "id": DOIS, "estado": "rejeitado", "motivo": "Tipo de evento desconhecido: tipo_inexistente" },
        ])
    );

    let gravados = eventos_gravados(loja).await?;
    assert_eq!(gravados.len(), 2);
    assert_eq!(gravados[0].0, UM);
    assert_eq!(gravados[0].1, "rejeitado");
    assert_eq!(gravados[0].3["numero"], "A-0001");

    Ok(())
}

// CA2: UUID repetido devolve o resultado anterior sem novo efeito, mesmo com dados diferentes.
#[laravel::test]
async fn evento_repetido_devolve_o_resultado_anterior_sem_novo_efeito(app: Application) -> laravel::Result<()> {
    let (usuario, loja) = vendedor_da_loja().await?;
    let primeiro = enviar(&app, &usuario, loja, vec![evento(UM, loja, "venda_futura", 1)]).await;
    primeiro.assert_ok();

    let mut alterado = evento(UM, loja, "outro_tipo", 7);
    alterado["dados"] = json!({ "numero": "A-9999" });
    let repetido = enviar(&app, &usuario, loja, vec![alterado]).await;

    repetido.assert_ok();
    assert_eq!(repetido.json(), primeiro.json());
    let gravados = eventos_gravados(loja).await?;
    assert_eq!(gravados.len(), 1);
    assert_eq!(gravados[0].3["numero"], "A-0001");

    Ok(())
}

// CA4: sem sessão, sem loja ativa ou com evento de outra loja, o lote é recusado e nada é gravado.
#[laravel::test]
async fn lote_sem_sessao_ou_de_outra_loja_e_recusado(app: Application) -> laravel::Result<()> {
    let (usuario, loja) = vendedor_da_loja().await?;
    let outra = criar_loja("Hamburgueria Centro").await?.id;

    app.post("/sync/eventos")
        .json(json!({ "eventos": [evento(UM, loja, "venda_futura", 1)] }))
        .await
        .assert_unauthorized();

    app.post("/sync/eventos")
        .acting_as(&usuario)
        .json(json!({ "eventos": [evento(UM, loja, "venda_futura", 1)] }))
        .await
        .assert_status(409);

    enviar(&app, &usuario, outra, vec![evento(UM, outra, "venda_futura", 1)])
        .await
        .assert_status(409);

    enviar(
        &app,
        &usuario,
        loja,
        vec![
            evento(UM, loja, "venda_futura", 1),
            evento(DOIS, outra, "venda_futura", 2),
        ],
    )
    .await
    .assert_forbidden();

    assert!(eventos_gravados(loja).await?.is_empty());
    assert!(eventos_gravados(outra).await?.is_empty());

    Ok(())
}

// CA4: o mesmo UUID em duas lojas são eventos diferentes; uma loja não vê nem bloqueia a outra.
#[laravel::test]
async fn mesmo_uuid_em_outra_loja_nao_colide(app: Application) -> laravel::Result<()> {
    let (usuario, ze) = vendedor_da_loja().await?;
    let centro = criar_loja("Hamburgueria Centro").await?.id;
    vincular(&usuario, centro, "Vendedor").await?;

    enviar(&app, &usuario, ze, vec![evento(UM, ze, "venda_futura", 1)])
        .await
        .assert_ok();
    let no_centro = enviar(&app, &usuario, centro, vec![evento(UM, centro, "outro_tipo", 1)]).await;

    no_centro.assert_ok();
    assert_eq!(no_centro.json()[0]["motivo"], "Tipo de evento desconhecido: outro_tipo");
    assert_eq!(eventos_gravados(ze).await?.len(), 1);
    assert_eq!(eventos_gravados(centro).await?.len(), 1);

    Ok(())
}

// Lote inválido responde 422 com o campo.
#[laravel::test]
async fn lote_invalido_e_recusado_com_o_campo(app: Application) -> laravel::Result<()> {
    let (usuario, loja) = vendedor_da_loja().await?;
    let mut sem_aparelho = evento(UM, loja, "venda_futura", 1);
    sem_aparelho["aparelho"] = json!("");

    enviar(&app, &usuario, loja, vec![sem_aparelho])
        .await
        .assert_unprocessable();
    enviar(&app, &usuario, loja, vec![]).await.assert_unprocessable();

    Ok(())
}
