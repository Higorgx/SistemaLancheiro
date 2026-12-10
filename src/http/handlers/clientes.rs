//! Clientes da loja (H47 a H50, RF-25, RNF-10). Quem vende cadastra e consulta (Proprietário, Gerente e
//! Vendedor, D-42); o contador não vê dado pessoal de cliente.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, modulos, perfil_na_loja};
use crate::clientes::{validar_documento, validar_telefone};
use crate::http::handlers::{enderecos_de_cliente, reimpressoes};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct Cliente {
    pub id: i64,
    pub nome: String,
    pub telefone: String,
    /// Até dois além do principal (H170).
    #[db(json)]
    pub telefones_extras: Vec<String>,
    pub documento: Option<String>,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct Endereco {
    pub id: i64,
    pub logradouro: String,
    pub numero: String,
    pub bairro: String,
    pub cidade: String,
    pub referencia: Option<String>,
}

/// Compra do cliente no histórico: sem saldo, prazo ou situação de pagamento, porque fiado fica fora
/// do MVP (RN-10).
#[derive(Debug, Serialize, db::FromRow)]
pub struct Compra {
    pub id: i64,
    pub numero: String,
    pub total_centavos: i64,
    pub criada_no_aparelho_em: Timestamp,
}

#[laravel::input]
pub struct DadosDoCliente {
    #[validate(required.message("Informe o nome."), max_length(120).message("Use no máximo 120 caracteres."))]
    nome: String,
    #[validate(required.message("Informe o telefone com DDD."))]
    telefone: String,
    documento: Option<String>,
    /// Cadastro rápido do PDV (H116): o endereço da entrega junto, na mesma transação.
    endereco: Option<enderecos_de_cliente::DadosDoEndereco>,
}

impl ValidatesRequest for DadosDoCliente {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendasCriar).await
    }
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let clientes = em_loja(loja_ativa()?, async |tx| {
        db::query!(
            tx,
            "SELECT id, nome, telefone, to_jsonb(telefones_extras) AS telefones_extras, documento FROM clientes WHERE anonimizado_em IS NULL ORDER BY nome, id"
        )
        .select_as::<Cliente>()
        .await
    })
    .await?;
    Ok(inertia::render("Clientes/Index", props! { clientes }))
}

/// Cliente com os endereços e as compras; cliente de outra loja responde 404. Quem não vê todas as
/// vendas (o vendedor) vê só as compras que ele mesmo registrou (H49 CA3).
pub async fn show(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let so_proprias = reimpressoes::so_proprios(loja, usuario_id).await?;
    let pode_gerir_dados = e_proprietario(loja, usuario_id).await?;
    let whatsapp = modulos(loja).await?.whatsapp;
    let encontrado = em_loja(loja, async |tx| {
        let cliente = db::query!(
            tx,
            "SELECT id, nome, telefone, to_jsonb(telefones_extras) AS telefones_extras, documento FROM clientes WHERE id = {id} AND anonimizado_em IS NULL"
        )
        .select_as::<Cliente>()
        .await?
        .into_iter()
        .next();
        let Some(cliente) = cliente else {
            return Ok(None);
        };
        let enderecos = db::query!(
            tx,
            "SELECT id, logradouro, numero, bairro, cidade, referencia
             FROM enderecos_de_cliente WHERE cliente_id = {id} ORDER BY id"
        )
        .select_as::<Endereco>()
        .await?;
        let compras = db::query!(
            tx,
            "SELECT id, numero, total_centavos, criada_no_aparelho_em FROM vendas
             WHERE cliente_id = {id} AND (NOT {so_proprias} OR usuario_id = {usuario_id})
             ORDER BY criada_no_aparelho_em DESC, id DESC"
        )
        .select_as::<Compra>()
        .await?;
        Ok(Some((cliente, enderecos, compras)))
    })
    .await?;
    let Some((cliente, enderecos, compras)) = encontrado else {
        laravel::abort!(404);
    };
    Ok(inertia::render(
        "Clientes/Show",
        props! { cliente, enderecos, compras, pode_gerir_dados, whatsapp },
    ))
}

pub async fn store(Valid(dados): Valid<DadosDoCliente>) -> laravel::Result<Redirect> {
    let telefone = match validar_telefone(&dados.telefone) {
        Ok(telefone) => telefone,
        Err(erro) => invalid!(telefone => erro),
    };
    let documento = match validar_documento(dados.documento.as_deref()) {
        Ok(documento) => documento,
        Err(erro) => invalid!(documento => erro),
    };
    let nome = dados.nome.trim().to_string();
    let loja = loja_ativa()?;
    em_loja(loja, async |tx| {
        let cliente = db::query!(
            tx,
            "INSERT INTO clientes (tenant_id, nome, telefone, documento, created_at, updated_at)
             VALUES ({loja}, {nome}, {telefone}, {documento}, now(), now())
             RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .expect("INSERT ... RETURNING devolve o id");
        if let Some(endereco) = &dados.endereco {
            enderecos_de_cliente::gravar(tx, loja, cliente, endereco).await?;
        }
        // As mensagens que o número já mandou ao WhatsApp passam a ser do cliente (H105 CA3), com a
        // mesma regra da chegada: o WhatsApp manda com o 55, o cadastro só com DDD e número.
        db::query!(
            tx,
            "UPDATE mensagens_whatsapp SET cliente_id = {cliente}, updated_at = now()
             WHERE cliente_id IS NULL AND telefone LIKE '%' || {telefone}"
        )
        .update()
        .await
    })
    .await?;
    inertia::flash("aviso", format!("Cliente {nome} cadastrado."))?;
    // Volta para onde o cadastro foi feito: a lista de clientes ou a conversa do WhatsApp.
    Ok(Redirect::back())
}

/// Exportar e excluir dados de cliente é só do Proprietário (H50, RNF-10, D-44).
pub async fn e_proprietario(loja: i64, usuario_id: i64) -> laravel::Result<bool> {
    Ok(perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.chave.as_deref() == Some("proprietario")))
}

/// Exclui os dados pessoais (H50 CA2): nome, telefone, documento e endereços somem; as vendas ficam,
/// ligadas ao cliente anonimizado; a auditoria registra quem, quando e qual cliente, sem os dados.
pub async fn destroy(usuario: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    if !e_proprietario(loja, usuario_id).await? {
        laravel::abort!(403);
    }
    let anonimizados = em_loja(loja, async |tx| {
        let anonimizados = db::query!(
            tx,
            "UPDATE clientes SET nome = 'Cliente excluído', telefone = NULL, telefones_extras = '{{}}', documento = NULL,
                                 anonimizado_em = now(), updated_at = now()
             WHERE id = {id} AND anonimizado_em IS NULL"
        )
        .update()
        .await?;
        if anonimizados == 0 {
            return Ok(0);
        }
        db::query!(tx, "DELETE FROM enderecos_de_cliente WHERE cliente_id = {id}")
            .delete()
            .await?;
        // A conversa do número deixa de apontar para o cliente excluído e pode virar cadastro novo.
        db::query!(tx, "UPDATE mensagens_whatsapp SET cliente_id = NULL WHERE cliente_id = {id}")
            .update()
            .await?;
        let motivo = format!("Dados pessoais do cliente {id} excluídos (LGPD); as vendas continuam sem eles.");
        db::query!(
            tx,
            "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
             VALUES ({loja}, 'cliente_dados_excluidos', {usuario_id}, {usuario_id}, {motivo}, now(), now())"
        )
        .insert()
        .await?;
        Ok(anonimizados)
    })
    .await?;
    if anonimizados == 0 {
        laravel::abort!(404);
    }
    inertia::flash(
        "aviso",
        "Dados do cliente excluídos. As vendas continuam, sem os dados pessoais.",
    )?;
    Ok(redirect!(index))
}
