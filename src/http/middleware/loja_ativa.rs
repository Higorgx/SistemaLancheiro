use laravel::auth::Authenticated;
use laravel::http::{Next, middleware};
use laravel::inertia;
use laravel::prelude::*;

use crate::acesso::{SESSAO_LOJA, definir_loja_ativa, lojas_do_usuario};
use crate::http::handlers::lojas_ativas;
use crate::models::User;
use crate::plataforma::assinaturas::Situacao;
use crate::plataforma::suporte::{self, SESSAO_SUPORTE};

/// Rotas de loja: confere a cada requisição que a loja da sessão tem vínculo ativo com o usuário.
#[middleware]
pub async fn exigir_loja(
    usuario: Authenticated<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let escolhida: Option<i64> = session.get(SESSAO_LOJA);

    // Sessão de suporte (H155): a loja vem da sessão aberta no painel, não de vínculo; só leitura.
    if let Some(id) = session.get::<i64>(SESSAO_SUPORTE) {
        let Some(suporte) = suporte::vigente(id, usuario.id).await? else {
            session.forget(SESSAO_SUPORTE);
            session.forget(SESSAO_LOJA);
            inertia::flash("aviso", "A sessão de suporte terminou. Abra outra pela ficha da loja.")?;
            return Ok(Redirect::to("/plataforma").into_response());
        };
        definir_loja_ativa(&suporte.loja);
        suporte::definir(&suporte);
        let caminho = request.uri().path().to_string();
        if request.method().as_str() != "GET" {
            if request.wants_json() {
                return Err(laravel::abort(403));
            }
            inertia::flash("aviso", "Sessão de suporte é só leitura: nada foi alterado.")?;
            return Ok(Redirect::back().into_response());
        }
        if suporte::SEM_DADO_DE_CLIENTE
            .iter()
            .any(|prefixo| caminho.starts_with(prefixo))
        {
            inertia::flash("aviso", "Dado de cliente da loja fica fora da sessão de suporte.")?;
            return Ok(Redirect::to("/").into_response());
        }
        if !request.wants_json() {
            suporte::registrar_tela(&suporte, &caminho).await?;
        }
        return Ok(next.run(request).await);
    }

    let lojas = lojas_do_usuario(usuario.id).await?;

    let Some(loja) = escolhida.and_then(|id| lojas.iter().find(|loja| loja.id == id)) else {
        session.forget(SESSAO_LOJA);
        // Rotas JSON (sincronização) não seguem redirecionamento: recusam.
        if request.wants_json() {
            return Err(laravel::abort(409));
        }
        return Ok(redirect!(lojas_ativas::index).into_response());
    };

    definir_loja_ativa(loja);

    if let Some(situacao) = crate::plataforma::assinaturas::situacao(loja.id).await?
        && let Some(recusa) = recusa(&situacao, request.method().as_str(), request.uri().path())
    {
        if request.wants_json() {
            return Err(laravel::abort(423));
        }
        return Ok(match recusa {
            Recusa::ForaDoAr => Redirect::to("/assinatura").into_response(),
            Recusa::SoLeitura => {
                inertia::flash(
                    "aviso",
                    "A retaguarda está só leitura até a mensalidade ser paga. PDV, cozinha, mesas e cardápio continuam.",
                )?;
                Redirect::back().into_response()
            }
        });
    }

    Ok(next.run(request).await)
}

#[derive(Debug, PartialEq)]
enum Recusa {
    ForaDoAr,
    SoLeitura,
}

/// Escritas que continuam na loja restrita: vender, cobrar, preparar, imprimir e atender (o PDV
/// nunca trava no meio do expediente). O resto da retaguarda só lê.
const OPERACAO: [&str; 15] = [
    "/caixas",
    "/estoque/conferencia",
    "/cozinha/",
    "/pix/impressoes",
    "/impressoes/",
    "/codigos-de-pareamento",
    "/sync/",
    "/vendas/",
    "/clientes",
    "/mesas/",
    "/comandas/",
    "/entregas/",
    "/abertura",
    "/cardapio-digital/pausa",
    "/assinatura",
];

/// Na suspensa e na cancelada, só a assinatura e a exportação dos dados (H154 CA3).
const FORA_DO_AR: [&str; 2] = ["/assinatura", "/relatorios/exportacoes/"];

fn recusa(situacao: &Situacao, metodo: &str, caminho: &str) -> Option<Recusa> {
    let comeca = |lista: &[&str]| lista.iter().any(|prefixo| caminho.starts_with(prefixo));
    if situacao.fora_do_ar() && !comeca(&FORA_DO_AR) {
        return Some(Recusa::ForaDoAr);
    }
    if situacao.somente_leitura() && metodo != "GET" && !comeca(&OPERACAO) {
        return Some(Recusa::SoLeitura);
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    fn em(estado: &str) -> Situacao {
        Situacao {
            estado: estado.into(),
            faixa: None,
        }
    }

    #[test]
    fn restrita_vende_e_nao_muda_cadastro() {
        let restrita = em("restrita");
        assert_eq!(recusa(&restrita, "POST", "/sync/eventos"), None);
        assert_eq!(recusa(&restrita, "POST", "/estoque/conferencia"), None);
        assert_eq!(recusa(&restrita, "POST", "/mesas/3/pagamentos"), None);
        assert_eq!(recusa(&restrita, "GET", "/produtos"), None);
        assert_eq!(recusa(&restrita, "PUT", "/configuracoes"), Some(Recusa::SoLeitura));
        assert_eq!(recusa(&restrita, "POST", "/mesas"), Some(Recusa::SoLeitura));
    }

    #[test]
    fn suspensa_so_abre_assinatura_e_exportacao() {
        let suspensa = em("suspensa");
        assert_eq!(recusa(&suspensa, "GET", "/pdv"), Some(Recusa::ForaDoAr));
        assert_eq!(recusa(&suspensa, "GET", "/assinatura"), None);
        assert_eq!(recusa(&suspensa, "GET", "/relatorios/exportacoes/vendas"), None);
        assert_eq!(recusa(&em("ativa"), "PUT", "/configuracoes"), None);
    }
}
