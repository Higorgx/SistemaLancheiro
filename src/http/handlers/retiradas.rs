//! Retirada no Caixa (D-125, D-126): o operador recebe o que falta do pedido e marca "Retirado";
//! o pedido sai do painel de senhas.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{PerfilNaLoja, autorizar, loja_ativa, perfil_na_loja};
use crate::http::handlers::caixas;
use crate::models::User;
use crate::pagamentos::{Parte, receber_o_que_falta};
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

/// Como o cliente pagou o que faltava; pedido já pago não pede forma.
#[laravel::input]
pub struct Recebimento {
    #[validate(required, max_length(80))]
    pub aparelho: String,
    #[validate(one_of("dinheiro", "cartao", "pix_chave").message("Escolha como o cliente pagou."))]
    pub forma: Option<String>,
    pub recebido_centavos: Option<i64>,
    pub cartao_tipo: Option<String>,
    pub bandeira: Option<String>,
}

impl ValidatesRequest for Recebimento {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::CaixaOperar).await
    }
}

impl Recebimento {
    /// A parte do pagamento; o valor é o que falta, preenchido ao receber.
    pub fn parte(self) -> Option<Parte> {
        Some(Parte {
            forma: self.forma?,
            valor_centavos: 0,
            recebido_centavos: self.recebido_centavos,
            cartao_tipo: self.cartao_tipo,
            bandeira: self.bandeira,
            confirmado: None,
        })
    }
}

pub async fn opera_qualquer_caixa(loja: i64, usuario: i64) -> laravel::Result<bool> {
    Ok(perfil_na_loja(loja, usuario)
        .await?
        .is_some_and(|perfil| PerfilNaLoja::opera_qualquer_caixa(&perfil)))
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(venda): Params<i64>,
    Valid(dados): Valid<Recebimento>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let usuario = usuario.id as i64;
    let qualquer_caixa = opera_qualquer_caixa(loja, usuario).await?;
    let aparelho = dados.aparelho.clone();
    let (numero, na_mesa) = em_loja(loja, async |tx| {
        let Some((numero, situacao, na_mesa)) = db::query!(
            tx,
            "SELECT numero, situacao, levar_na_mesa IS NOT NULL FROM vendas
             WHERE id = {venda} AND tipo_de_entrega = 'retirada'
               AND (status_entrega <> 'retirado' OR levar_na_mesa IS NOT NULL)
             FOR UPDATE"
        )
        .select_as::<(String, String, bool)>()
        .await?
        .into_iter()
        .next() else {
            return Err(laravel::abort(404));
        };
        match situacao.as_str() {
            "paga" => {}
            "pendente" => {
                let Some(parte) = dados.parte() else {
                    invalid!(forma => "Escolha como o cliente pagou.");
                };
                if let Err(motivo) =
                    receber_o_que_falta(tx, loja, venda, usuario, qualquer_caixa, &aparelho, parte).await?
                {
                    invalid!(forma => motivo);
                }
            }
            _ => invalid!(forma => format!("O pedido {numero} foi {situacao}.")),
        }
        // Levar na mesa: o Caixa só recebe; o garçom marca "Entregue na mesa" (D-128).
        if !na_mesa {
            db::query!(
                tx,
                "UPDATE vendas SET status_entrega = 'retirado', updated_at = now() WHERE id = {venda}"
            )
            .update()
            .await?;
        }
        Ok((numero, na_mesa))
    })
    .await?;
    let aviso = if na_mesa {
        format!("Pedido {numero} recebido.")
    } else {
        format!("Pedido {numero} retirado.")
    };
    inertia::flash("aviso", aviso)?;
    Ok(redirect!(caixas::index))
}
