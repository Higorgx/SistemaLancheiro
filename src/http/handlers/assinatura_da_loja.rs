//! Assinatura vista pela loja (H154): plano, situação, cobranças e escolha do plano. Abre mesmo com
//! a loja suspensa, para o dono poder voltar. Só quem tem a permissão de assinatura.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::plataforma::assinaturas;
use crate::tenant::na_plataforma;

pub async fn show(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::Assinatura).await?;
    let loja = loja_ativa()?;
    let dados = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT jsonb_build_object(
                 'plano_id', a.plano_id, 'plano', p.nome, 'preco_centavos', p.preco_centavos,
                 'teste_ate', to_char(a.teste_ate AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY'),
                 'vencimento', to_char(a.vencimento, 'DD/MM/YYYY'),
                 'cobrancas', (SELECT coalesce(jsonb_agg(jsonb_build_object(
                                   'vencimento', to_char(c.vencimento, 'DD/MM/YYYY'),
                                   'valor_centavos', c.valor_centavos, 'estado', c.estado,
                                   'pago_em', to_char(c.pago_em AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY'))
                                   ORDER BY c.vencimento DESC), jsonb_build_array())
                               FROM cobrancas_da_assinatura c WHERE c.loja_id = a.loja_id),
                 'planos', (SELECT jsonb_agg(jsonb_build_object(
                                'id', o.id, 'nome', o.nome, 'preco_centavos', o.preco_centavos,
                                'funcionalidades', o.funcionalidades, 'limites', o.limites)
                                ORDER BY o.preco_centavos)
                            FROM planos o WHERE o.ativo OR o.id = a.plano_id)
             )::text
             FROM assinaturas a JOIN planos p ON p.id = a.plano_id WHERE a.loja_id = {loja}"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    let assinatura: Option<serde_json::Value> = dados.as_deref().map(serde_json::from_str).transpose()?;
    let nomes = crate::plataforma::funcionalidades::FUNCIONALIDADES
        .iter()
        .map(|(chave, nome)| (chave.to_string(), json!(nome)))
        .collect::<serde_json::Map<_, _>>();
    let situacao = assinaturas::situacao(loja).await?;
    Ok(inertia::render(
        "Assinatura/Show",
        props! { assinatura, situacao, funcionalidades => nomes },
    ))
}

#[laravel::input]
pub struct EscolhaDePlano {
    #[validate(required.message("Escolha o plano."))]
    plano_id: i64,
}

impl ValidatesRequest for EscolhaDePlano {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Assinatura).await
    }
}

pub async fn update(usuario: Authenticated<User>, Valid(dados): Valid<EscolhaDePlano>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    if let Err(motivo) = assinaturas::trocar_plano(usuario.id, loja, dados.plano_id, "Escolhido pela loja").await? {
        invalid!(plano_id => motivo);
    }
    inertia::flash(
        "aviso",
        "Plano escolhido. A cobrança chega no e-mail do dono da loja; paga, a loja fica ativa na hora.",
    )?;
    Ok(Redirect::to("/assinatura"))
}
