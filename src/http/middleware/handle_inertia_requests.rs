use laravel::db;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::acesso::{SESSAO_LOJA, lojas_do_usuario, perfil_na_loja};
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let sessao = request.session().ok();
        let status = sessao.and_then(|session| session.get::<String>("status"));

        let usuario: Option<User> = request.user().await?;
        let Some(usuario) = usuario else {
            return Ok(props! {
                auth => json!({ "usuario": null, "loja": null, "logo": null, "lojas": [], "perfil": null, "permissoes": [], "caixa": null, "modulos": null, "whatsapp": null, "plataforma": null, "funcionamento": null, "assinatura": null, "suporte": null, "comunicados": [] }),
                status => status,
            });
        };

        let lojas = lojas_do_usuario(usuario.id).await?;
        let escolhida: Option<i64> = sessao.and_then(|session| session.get(SESSAO_LOJA));
        // Na sessão de suporte (H155), a loja é a da sessão, sem vínculo da pessoa.
        let suporte = match sessao.and_then(|session| session.get::<i64>(crate::plataforma::suporte::SESSAO_SUPORTE)) {
            Some(id) => crate::plataforma::suporte::vigente(id, usuario.id).await?,
            None => None,
        };
        if let Some(suporte) = &suporte {
            crate::plataforma::suporte::definir(suporte);
        }
        let loja = match &suporte {
            Some(suporte) => Some(&suporte.loja),
            None => escolhida.and_then(|id| lojas.iter().find(|loja| loja.id == id)),
        };
        let perfil = match loja {
            Some(loja) => perfil_na_loja(loja.id, usuario.id as i64).await?,
            None => None,
        };

        let caixa = match loja {
            Some(loja) => crate::http::handlers::caixas::do_usuario(loja.id, usuario.id as i64).await?,
            None => None,
        };

        // Só para esconder do menu as telas de módulo desligado; a rota confere de novo.
        let modulos = match loja {
            Some(loja) => Some(crate::acesso::modulos(loja.id).await?),
            None => None,
        };

        // Loja aberta, fechada ou pausada para o cardápio, no topo de toda tela (pedido do usuário:
        // a pausa e os horários ficavam escondidos no Cardápio digital). Nulo sem o módulo.
        let funcionamento = match (loja, &modulos) {
            (Some(loja), Some(modulos)) if modulos.cardapio => Some(
                crate::tenant::em_loja(loja.id, async |tx| {
                    let agora = crate::funcionamento::agora(tx).await?;
                    let (pausado, modo) = db::query!(
                        tx,
                        "SELECT coalesce(pausado_ate > now(), false), abertura FROM configuracoes_loja"
                    )
                    .select_as::<(bool, String)>()
                    .await?
                    .pop()
                    .unwrap_or((false, "automatica".to_string()));
                    Ok(json!({ "aberto": agora.aberto, "texto": agora.texto, "pausado": pausado, "modo": modo }))
                })
                .await?,
            ),
            _ => None,
        };

        // Estado do WhatsApp por QR Code no trilho (H97 CA3); nulo nos outros modos.
        let whatsapp = match loja {
            Some(loja) => crate::whatsapp::estado_no_trilho(loja.id).await?,
            None => None,
        };

        let logo = match loja {
            Some(loja) => crate::http::handlers::configuracoes::imagens(loja.id).await?["logo"].take(),
            None => serde_json::Value::Null,
        };

        // Faixa da assinatura no topo (H154): teste, atraso, restrita ou suspensa.
        let assinatura = match loja {
            Some(loja) => crate::plataforma::assinaturas::situacao(loja.id).await?,
            None => None,
        };

        // Comunicados da plataforma no ar para a loja (H158).
        let comunicados = match loja {
            Some(loja) => crate::plataforma::comunicados::da_loja(loja.id).await?,
            None => Vec::new(),
        };

        // Papel na equipe da plataforma (H150): mostra o painel no menu; as rotas conferem de novo.
        let plataforma = crate::plataforma::papel(usuario.id).await?;

        Ok(props! {
            auth => json!({
                "usuario": { "id": usuario.id, "nome": usuario.name, "email": usuario.email },
                "loja": loja,
                "logo": logo,
                "lojas": lojas,
                // Só para esconder botões (H19 CA3); o servidor confere de novo em cada rota.
                "permissoes": perfil.as_ref().map(|perfil| perfil.permissoes()).unwrap_or_default(),
                "perfil": perfil,
                "caixa": caixa,
                "modulos": modulos,
                "whatsapp": whatsapp,
                "plataforma": plataforma,
                "funcionamento": funcionamento,
                "assinatura": assinatura,
                "comunicados": comunicados,
                "suporte": suporte.map(|suporte| json!({ "loja": suporte.loja.nome, "ate": suporte.ate })),
            }),
            status => status,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
