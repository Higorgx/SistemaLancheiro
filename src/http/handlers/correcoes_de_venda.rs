//! Cancelar, estornar, devolver e reabrir venda (H51, RF-24 CA1, CA2, CA3, CA6, RN-03). Motivo sempre;
//! quem não é Gerente nem Proprietário informa no painel o e-mail e a senha de quem autoriza na hora.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa, perfil_na_loja};
use crate::autorizacao::{self, Recusa};
use crate::correcoes::{self, Acao, Devolvido, Pedido};
use crate::http::handlers::{reimpressoes, vendas};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;
use laravel::db;

#[laravel::input]
pub struct Correcao {
    #[validate(required.message("Escolha a correção."))]
    acao: String,
    #[validate(
        required.message("Informe o motivo."),
        max_length(200).message("Use no máximo 200 caracteres.")
    )]
    motivo: String,
    email: Option<String>,
    senha: Option<String>,
    #[validate(max_items(99).message("Itens demais."))]
    itens: Option<Vec<ItemDevolvido>>,
}

#[laravel::input]
pub struct ItemDevolvido {
    #[validate(required.message("Escolha o item."))]
    item_id: i64,
    #[validate(
        min_value(0).message("Quantidade inválida."),
        max_value(99).message("Quantidade inválida.")
    )]
    quantidade: i32,
}

impl ValidatesRequest for Correcao {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(venda_id): Params<i64>,
    Valid(dados): Valid<Correcao>,
) -> laravel::Result<Redirect> {
    let acao = match dados.acao.as_str() {
        "cancelamento" => Acao::Cancelamento,
        "estorno" => Acao::Estorno,
        "devolucao" => Acao::Devolucao,
        "reabertura" => Acao::Reabertura,
        _ => invalid!(acao => "Correção desconhecida."),
    };
    let motivo = dados.motivo.trim();
    if motivo.is_empty() {
        invalid!(motivo => "Informe o motivo.");
    }
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let so_proprias = reimpressoes::so_proprios(loja, usuario_id).await?;
    let visivel = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM vendas WHERE id = {venda_id}
                            AND (NOT {so_proprias} OR usuario_id = {usuario_id}))"
        )
        .scalar::<bool>()
        .await
    })
    .await?
    .unwrap_or(false);
    if !visivel {
        laravel::abort!(404);
    }

    let autoriza_sozinho = perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.opera_qualquer_caixa());
    let autorizador_id = if autoriza_sozinho {
        usuario_id
    } else {
        let email = dados.email.as_deref().unwrap_or("").trim();
        let senha = dados.senha.as_deref().unwrap_or("");
        if email.is_empty() {
            invalid!(email => "Informe o e-mail de quem autoriza.");
        }
        if senha.is_empty() {
            invalid!(senha => "Informe a senha de quem autoriza.");
        }
        match autorizacao::quem_autoriza(loja, email, senha).await? {
            Ok(autorizador_id) => autorizador_id,
            Err(
                recusa @ (Recusa::CredenciaisInvalidas | Recusa::SemPerfilParaAutorizar | Recusa::MuitasTentativas),
            ) => {
                invalid!(email => recusa.mensagem())
            }
        }
    };

    let itens: Vec<Devolvido> = dados
        .itens
        .unwrap_or_default()
        .into_iter()
        .map(|item| Devolvido {
            item_id: item.item_id,
            quantidade: item.quantidade,
        })
        .collect();
    let resultado = correcoes::corrigir(Pedido {
        loja,
        venda_id,
        acao,
        motivo,
        usuario_id,
        autorizador_id,
        itens: &itens,
    })
    .await?;
    if let Err(motivo) = resultado {
        invalid!(acao => motivo);
    }
    let aviso = match acao {
        Acao::Cancelamento => "Venda cancelada. A saída do caixa e a auditoria ficaram registradas.",
        Acao::Estorno => "Venda estornada. A saída do caixa e a auditoria ficaram registradas.",
        Acao::Devolucao => "Devolução registrada. A saída do caixa e a auditoria ficaram registradas.",
        Acao::Reabertura => "Venda reaberta: receba de novo no PDV. A auditoria ficou registrada.",
    };
    inertia::flash("aviso", aviso)?;
    Ok(redirect!(vendas::show, venda_id))
}
