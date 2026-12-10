//! Endereço da loja: obrigatório ao criar a loja e editável nas configurações. A localização vem
//! do próprio navegador (CEP e mapa), e sem ela o tempo de entrega usa a faixa do meio.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::http::handlers::configuracoes;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct EnderecoDaLoja {
    #[validate(required.message("Informe o CEP."), max_length(9).message("CEP com 8 números."))]
    pub cep: String,
    #[validate(required.message("Informe a rua."), max_length(120).message("Use no máximo 120 caracteres."))]
    pub logradouro: String,
    #[validate(required.message("Informe o número."), max_length(20).message("Use no máximo 20 caracteres."))]
    pub numero: String,
    #[validate(required.message("Informe o bairro."), max_length(80).message("Use no máximo 80 caracteres."))]
    pub bairro: String,
    #[validate(required.message("Informe a cidade."), max_length(80).message("Use no máximo 80 caracteres."))]
    pub cidade: String,
    #[validate(required.message("Informe a UF."), max_length(2).message("UF com 2 letras."))]
    pub uf: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

impl EnderecoDaLoja {
    /// Campo com erro e a mensagem, além do que as regras já conferem.
    pub fn conferir(&self) -> Option<(&'static str, &'static str)> {
        let cep: String = self.cep.chars().filter(char::is_ascii_digit).collect();
        if cep.len() != 8 {
            return Some(("cep", "CEP com 8 números."));
        }
        if self.uf.trim().len() != 2 || !self.uf.trim().chars().all(|letra| letra.is_ascii_alphabetic()) {
            return Some(("uf", "UF com 2 letras."));
        }
        if self.latitude.is_some_and(|valor| !(-90.0..=90.0).contains(&valor))
            || self.longitude.is_some_and(|valor| !(-180.0..=180.0).contains(&valor))
        {
            return Some(("cep", "Localização inválida. Confira o endereço."));
        }
        None
    }
}

/// Grava o endereço; a localização só muda quando veio uma nova.
pub async fn guardar(loja: i64, endereco: &EnderecoDaLoja) -> laravel::Result<()> {
    let cep: String = endereco.cep.chars().filter(char::is_ascii_digit).collect();
    let (logradouro, numero, bairro, cidade) = (
        endereco.logradouro.trim(),
        endereco.numero.trim(),
        endereco.bairro.trim(),
        endereco.cidade.trim(),
    );
    let uf = endereco.uf.trim().to_uppercase();
    let (latitude, longitude) = (endereco.latitude, endereco.longitude);
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "UPDATE configuracoes_loja SET
                 endereco = jsonb_build_object('cep', {cep}::text, 'logradouro', {logradouro}::text,
                                               'numero', {numero}::text, 'bairro', {bairro}::text,
                                               'cidade', {cidade}::text, 'uf', {uf}::text),
                 latitude = coalesce({latitude}::float8, latitude::float8),
                 longitude = coalesce({longitude}::float8, longitude::float8),
                 updated_at = now()"
        )
        .update()
        .await
    })
    .await?;
    Ok(())
}

#[laravel::input]
pub struct NovoEndereco {
    endereco: EnderecoDaLoja,
}

impl ValidatesRequest for NovoEndereco {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::Configuracao).await
    }
}

pub async fn update(Valid(novo): Valid<NovoEndereco>) -> laravel::Result<Redirect> {
    if let Some((campo, mensagem)) = novo.endereco.conferir() {
        invalid!(format!("endereco.{campo}") => mensagem);
    }
    guardar(loja_ativa()?, &novo.endereco).await?;
    inertia::flash("aviso", "Endereço salvo.")?;
    Ok(redirect!(configuracoes::edit))
}
