//! Cardápio digital aberto ao cliente, sem login (H64, RF-15 CA1, CA2), com a regra de entrega da
//! loja para o cliente ver a taxa antes de confirmar (H67).

use laravel::db;
use laravel::head::{self, Head, OgImage};
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde_json::json;

use crate::cardapio::{catalogo_publico, loja_publicada, mesa_pelo_codigo};
use crate::tenant::em_loja;

#[laravel::query]
pub struct NaMesa {
    /// Código do QR Code da mesa: o pedido vai para a comanda dela.
    mesa: Option<String>,
    /// QR do balcão: quem pede dentro da loja pode receber na mesa. O link do delivery não traz.
    no_local: Option<String>,
}

pub async fn show(Params(loja): Params<String>, Query(na): Query<NaMesa>, session: Session) -> laravel::Result<Page> {
    let loja = loja_publicada(&loja).await?.ok_or_else(|| laravel::abort(404))?;
    let catalogo = catalogo_publico(loja.id).await?;
    let tem_mesas = crate::acesso::modulos(loja.id).await?.mesa;
    // Cliente que entrou na conta (D-124): nome, celular e endereços salvos.
    let cliente = match session.get::<i64>(&crate::conta_do_cardapio::chave_do_cliente(loja.id)) {
        Some(cliente) => em_loja(loja.id, async |tx| crate::conta_do_cardapio::dados(tx, cliente).await).await?,
        None => None,
    };
    let mesas_para_levar = if tem_mesas && na.no_local.is_some() && na.mesa.is_none() {
        em_loja(loja.id, async |tx| {
            db::query!(tx, "SELECT nome FROM mesas ORDER BY length(nome), lower(nome)")
                .select_as::<(String,)>()
                .await
                .map(|linhas| linhas.into_iter().map(|(nome,)| nome).collect::<Vec<_>>())
        })
        .await?
    } else {
        Vec::new()
    };
    let mesa = match na.mesa {
        Some(codigo) if tem_mesas => {
            em_loja(loja.id, async |tx| {
                let Some((id, nome)) = mesa_pelo_codigo(tx, &codigo).await? else {
                    return Ok(None);
                };
                // Garçom já chamado (H122): o cliente vê que o pedido chegou e não chama de novo.
                let chamado = crate::http::handlers::chamados_da_mesa::aberto(tx, id).await?;
                Ok(Some(json!({ "codigo": codigo, "nome": nome, "chamado": chamado })))
            })
            .await?
        }
        _ => None,
    };
    let (regra, minimo, tempo, bairros, pix, funcionamento) = em_loja(loja.id, async |tx| {
        let (regra, minimo) = db::query!(
            tx,
            "SELECT regra_de_entrega, pedido_minimo_centavos::int8 FROM configuracoes_loja"
        )
        .select_as::<(Option<String>, i64)>()
        .await?
        .into_iter()
        .next()
        .unwrap_or((None, 0));
        // Antes do endereço: retirada é o preparo; entrega, o preparo mais a faixa do meio.
        let retirada = crate::entrega::estimativa(tx, "retirada", None).await?.ok();
        let entrega = crate::entrega::estimativa(tx, "entrega", None).await?.ok();
        let tempo = json!({ "retirada": retirada.map(|(minimo, _)| minimo), "entrega": entrega });
        let bairros = db::query!(tx, "SELECT bairro FROM taxas_por_bairro ORDER BY lower(bairro)")
            .select_as::<(String,)>()
            .await?
            .into_iter()
            .map(|(bairro,)| bairro)
            .collect::<Vec<_>>();
        let pix = db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM chaves_pix WHERE modo = 'chave' AND chave IS NOT NULL)"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        let funcionamento = crate::funcionamento::agora(tx).await?;
        Ok((regra, minimo, tempo, bairros, pix, funcionamento))
    })
    .await?;
    let imagens = crate::http::handlers::configuracoes::imagens(loja.id).await?;
    // Prévia do link no WhatsApp e nas redes (H123): nome, situação agora e a melhor imagem que houver.
    let imagem = [&imagens["banner"], &imagens["logo"]]
        .into_iter()
        .find_map(|imagem| imagem.as_str().map(str::to_string))
        .or_else(|| catalogo.produtos.iter().find_map(|produto| produto.foto_url.clone()));
    let mut previa = Head::new()
        .title(format!("Cardápio — {}", loja.nome))
        .og_title(&loja.nome)
        .description(format!(
            "Cardápio digital de {}: peça pelo link. {}.",
            loja.nome, funcionamento.texto
        ));
    if let Some(imagem) = imagem {
        previa = previa.og_image(OgImage::new(&imagem).alt(&loja.nome));
    }
    head::merge(previa);
    Ok(inertia::render(
        "Cardapio/Show",
        json!({
            "loja": loja.nome,
            "catalogo": catalogo,
            "entrega": { "regra": regra, "bairros": bairros, "minutos": tempo, "minimo_centavos": minimo },
            // A loja recebe Pix pela chave: o cliente pode escolher e vê o QR Code depois de confirmar.
            "recebe_pix": pix,
            "mesa": mesa,
            // Só pelo QR do balcão: na retirada, o cliente pode pedir para a loja levar na mesa.
            "mesas_para_levar": mesas_para_levar,
            "cliente": cliente,
            // A mesa é aberta pelo garçom: o horário e a pausa não valem para ela (H120).
            "funcionamento": funcionamento,
            "imagens": imagens,
        }),
    ))
}
