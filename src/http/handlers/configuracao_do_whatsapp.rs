//! Modo de WhatsApp da loja (H74, RF-17): o Proprietário escolhe; a tela mostra a mensagem pronta
//! com o link do cardápio, o endereço do webhook da integração e os pedidos que ficaram pendentes.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::http::handlers::conexoes_do_whatsapp::AVISO;
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::servico_whatsapp::WhatsAppPorQrCode;
use crate::tenant::{em_loja, na_plataforma};

#[laravel::input]
pub struct Modo {
    // O modo por QR Code liga por /whatsapp/conexao, com o aviso e o aceite (H97).
    #[validate(required, one_of("desligado", "manual", "link", "api").message("Escolha um modo."))]
    modo: String,
}

impl ValidatesRequest for Modo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn edit(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::Configuracao).await?;
    let loja = loja_ativa()?;
    let public_id = na_plataforma(async |_| Loja::find(loja).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .public_id;
    let (modo, segredo, modulo, mut estado, resposta, pendentes) = em_loja(loja, async |tx| {
        let (modo, segredo, modulo, estado, resposta_ligada, resposta_texto, resposta_fechada) = db::query!(
            tx,
            "SELECT whatsapp_modo, whatsapp_segredo, coalesce((modulos ->> 'whatsapp')::boolean, false),
                    whatsapp_estado, whatsapp_resposta_automatica, whatsapp_resposta_texto,
                    whatsapp_resposta_fechada
             FROM configuracoes_loja"
        )
        .select_as::<(String, String, bool, String, bool, Option<String>, Option<String>)>()
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort(404))?;
        let pendentes = db::query!(
            tx,
            "SELECT coalesce(jsonb_agg(jsonb_build_object(
                        'id', p.id, 'telefone', p.telefone, 'motivo', p.motivo, 'recebido_em', p.created_at,
                        'itens', (SELECT coalesce(jsonb_agg(jsonb_build_object(
                                      'nome', coalesce(pr.nome, 'Produto ' || (i ->> 'produto_id')),
                                      'quantidade', (i ->> 'quantidade')::int)), '[]')
                                  FROM jsonb_array_elements(p.itens) i
                                  LEFT JOIN produtos pr ON pr.id = (i ->> 'produto_id')::bigint))
                    ORDER BY p.id DESC), '[]')
             FROM pedidos_whatsapp p WHERE p.estado = 'pendente'"
        )
        .scalar::<serde_json::Value>()
        .await?;
        let resposta = json!({ "ligada": resposta_ligada, "texto": resposta_texto, "fechada": resposta_fechada });
        Ok((modo, segredo, modulo, estado, resposta, pendentes))
    })
    .await?;
    // Enquanto não conecta, pergunta ao serviço pelo QR Code novo (ele troca a cada poucos segundos).
    let mut qr = None;
    let mut servico_fora = false;
    if modo == "qrcode" && estado != "conectado" {
        match WhatsAppPorQrCode::da_loja(loja)
            .chamar("GET", "estado", json!({}))
            .await
        {
            Ok(resposta) => {
                qr = resposta["qr"].as_str().map(str::to_string);
                if let Some(atual) = resposta["estado"].as_str().filter(|atual| *atual != estado) {
                    crate::whatsapp::mudar_estado(loja, atual).await?;
                    estado = atual.to_string();
                }
            }
            Err(_) => servico_fora = true,
        }
    }
    let base = laravel::config().app.url.trim_end_matches('/').to_string();
    let link = format!("{base}/cardapio/{public_id}?origem=whatsapp");
    Ok(inertia::render(
        "WhatsApp/Edit",
        json!({
            "modo": modo,
            // Escolha do dono e plano juntos (D-115): o plano sem WhatsApp aparece como desligado.
            "modulo_ligado": modulo && crate::acesso::modulos(loja).await?.whatsapp,
            "mensagem": format!("Olá! Faça seu pedido pelo nosso cardápio: {link}"),
            "webhook": format!("{base}/webhooks/whatsapp/{public_id}"),
            "segredo": segredo,
            "pendentes": pendentes,
            "estado": estado,
            "qr": qr,
            "servico_fora": servico_fora,
            "aviso": AVISO,
            "resposta": resposta,
        }),
    ))
}

pub async fn update(Valid(dados): Valid<Modo>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let modo = dados.modo;
    let anterior = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT whatsapp_modo FROM configuracoes_loja")
            .scalar::<String>()
            .await
    })
    .await?;
    // Sair do QR Code encerra a sessão no serviço; fora do ar, a loja troca de modo do mesmo jeito.
    if anterior.as_deref() == Some("qrcode") {
        let _ = WhatsAppPorQrCode::da_loja(loja)
            .chamar("DELETE", "sessao", json!({}))
            .await;
    }
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET whatsapp_modo = {modo}, whatsapp_estado = 'desconectado',
                    updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    Ok(redirect!(edit))
}
