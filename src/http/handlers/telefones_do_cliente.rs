//! Telefones do cliente (H170): até 3, um deles o principal. O principal fica em `clientes.telefone`,
//! que o resto do sistema usa (entrega, WhatsApp, cupom); os outros ficam em `telefones_extras`.

use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::clientes::validar_telefone;
use crate::http::handlers::clientes;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct Telefones {
    #[validate(required.message("Informe o telefone com DDD."))]
    telefone: String,
    telefone_2: Option<String>,
    telefone_3: Option<String>,
    /// Qual dos três é o principal: "1", "2" ou "3". Sem ele, o primeiro.
    principal: Option<String>,
}

impl ValidatesRequest for Telefones {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn update(Params(cliente_id): Params<i64>, Valid(dados): Valid<Telefones>) -> laravel::Result<Redirect> {
    let mut telefones = Vec::new();
    for (campo, valor) in [
        ("telefone", Some(dados.telefone.as_str())),
        ("telefone_2", dados.telefone_2.as_deref()),
        ("telefone_3", dados.telefone_3.as_deref()),
    ] {
        let valor = valor.map(str::trim).unwrap_or_default();
        if valor.is_empty() {
            continue;
        }
        let numero = match validar_telefone(valor) {
            Ok(numero) => numero,
            Err(erro) => invalid!(campo.to_string() => erro),
        };
        if telefones.iter().any(|(_, outro)| *outro == numero) {
            invalid!(campo.to_string() => "Este número já está na ficha do cliente.");
        }
        telefones.push((campo, numero));
    }
    let principal = match dados.principal.as_deref() {
        Some("2") => "telefone_2",
        Some("3") => "telefone_3",
        _ => "telefone",
    };
    let Some(posicao) = telefones.iter().position(|(campo, _)| *campo == principal) else {
        invalid!(principal.to_string() => "O telefone principal não pode ficar em branco.");
    };
    let (_, telefone) = telefones.remove(posicao);
    let extras: Vec<String> = telefones.into_iter().map(|(_, numero)| numero).collect();

    let loja = loja_ativa()?;
    let gravado = em_loja(loja, async |tx| {
        let gravado = db::query!(
            tx,
            "UPDATE clientes SET telefone = {telefone}, telefones_extras = ARRAY(SELECT jsonb_array_elements_text({extras})), updated_at = now()
             WHERE id = {cliente_id} AND anonimizado_em IS NULL"
        )
        .update()
        .await?;
        // As mensagens que um número novo já mandou ao WhatsApp passam a ser do cliente, como no cadastro.
        if gravado > 0 {
            db::query!(
                tx,
                "UPDATE mensagens_whatsapp m SET cliente_id = {cliente_id}, updated_at = now()
                 FROM clientes c, unnest(c.telefone || c.telefones_extras) t
                 WHERE c.id = {cliente_id} AND m.cliente_id IS NULL AND m.telefone LIKE '%' || t"
            )
            .update()
            .await?;
        }
        Ok(gravado)
    })
    .await?;
    if gravado == 0 {
        laravel::abort!(404);
    }
    inertia::flash("aviso", "Telefones salvos.")?;
    Ok(redirect!(clientes::show, cliente_id))
}
