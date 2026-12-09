//! Pagamento da conta da mesa por partes (H73 CA3, RF-10): no caixa aberto deste aparelho.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{PerfilNaLoja, autorizar, loja_ativa, perfil_na_loja};
use crate::http::handlers::mesas;
use crate::mesas::{exigir_modulo, pagar};
use crate::models::User;
use crate::pagamentos::Parte;
use crate::permissoes::Permissao;

#[laravel::input]
pub struct ParteDaConta {
    #[validate(required, max_length(80))]
    aparelho: String,
    /// Só a comanda desta pessoa; sem ela, a mesa inteira.
    comanda_id: Option<i64>,
    #[validate(required.message("Escolha a forma de pagamento."))]
    forma: String,
    #[validate(min_value(1).message("Informe o valor."))]
    valor_centavos: i64,
    recebido_centavos: Option<i64>,
    cartao_tipo: Option<String>,
    bandeira: Option<String>,
}

impl ValidatesRequest for ParteDaConta {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::CaixaOperar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(mesa): Params<i64>,
    Valid(dados): Valid<ParteDaConta>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let qualquer_caixa = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| PerfilNaLoja::opera_qualquer_caixa(&perfil));
    let parte = Parte {
        forma: dados.forma,
        valor_centavos: dados.valor_centavos,
        recebido_centavos: dados.recebido_centavos,
        cartao_tipo: dados.cartao_tipo,
        bandeira: dados.bandeira,
        confirmado: None,
    };
    let livre = pagar(
        loja,
        mesa,
        dados.comanda_id,
        usuario.id as i64,
        qualquer_caixa,
        &dados.aparelho,
        parte,
    )
    .await?;
    if livre {
        inertia::flash("aviso", "Conta paga. A mesa está livre.")?;
        Ok(redirect!(mesas::index))
    } else {
        inertia::flash("aviso", "Pagamento registrado.")?;
        Ok(redirect!(mesas::show, mesa))
    }
}
