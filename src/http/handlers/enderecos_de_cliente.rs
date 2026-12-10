//! Endereços do cliente (H48, RF-25 CA3). Cliente de outra loja não aparece: responde 404.

use laravel::db::{self, AnyTransaction};
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::clientes;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct DadosDoEndereco {
    #[validate(required.message("Informe a rua ou avenida."), max_length(160).message("Use no máximo 160 caracteres."))]
    logradouro: String,
    #[validate(required.message("Informe o número (ou s/n)."), max_length(20).message("Use no máximo 20 caracteres."))]
    numero: String,
    #[validate(required.message("Informe o bairro."), max_length(80).message("Use no máximo 80 caracteres."))]
    bairro: String,
    #[validate(required.message("Informe a cidade."), max_length(80).message("Use no máximo 80 caracteres."))]
    cidade: String,
    #[validate(max_length(160).message("Use no máximo 160 caracteres."))]
    referencia: Option<String>,
}

impl ValidatesRequest for DadosDoEndereco {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

/// Grava o endereço do cliente da loja; devolve 0 se o cliente não é desta loja. Também usado pelo
/// cadastro rápido do PDV, na mesma transação do cliente (H116).
pub async fn gravar(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    cliente_id: i64,
    dados: &DadosDoEndereco,
) -> laravel::Result<u64> {
    let [logradouro, numero, bairro, cidade] =
        [&dados.logradouro, &dados.numero, &dados.bairro, &dados.cidade].map(|campo| campo.trim().to_string());
    let referencia = dados
        .referencia
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty());
    db::query!(
        tx,
        "INSERT INTO enderecos_de_cliente
             (tenant_id, cliente_id, logradouro, numero, bairro, cidade, referencia, created_at, updated_at)
         SELECT {loja}, id, {logradouro}, {numero}, {bairro}, {cidade}, {referencia}, now(), now()
         FROM clientes WHERE id = {cliente_id}"
    )
    .update()
    .await
}

pub async fn store(Params(cliente_id): Params<i64>, Valid(dados): Valid<DadosDoEndereco>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let gravado = em_loja(loja, async |tx| gravar(tx, loja, cliente_id, &dados).await).await?;
    if gravado == 0 {
        laravel::abort!(404);
    }
    inertia::flash("aviso", "Endereço adicionado.")?;
    Ok(redirect!(clientes::show, cliente_id))
}
