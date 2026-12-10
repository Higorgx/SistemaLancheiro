//! Mapa de mesas (H70, RF-16 CA1): livre ou ocupada, escrito. Proprietário e Gerente cadastram.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::mesas::exigir_modulo;
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::tenant::{em_loja, na_plataforma};

#[derive(Debug, Serialize, db::FromRow)]
struct Mesa {
    id: i64,
    nome: String,
    ocupada: bool,
    /// Soma das vendas da mesa ainda não pagas.
    aberto_centavos: i64,
    /// Vai no QR Code da mesa: o cliente pede sentado pelo cardápio.
    codigo: String,
    /// Chamado aberto pelo QR (H122): "garcom" ou "conta".
    chamado: Option<String>,
    /// Pedidos do QR do balcão para levar nesta mesa (D-128), ainda não entregues.
    #[db(json)]
    para_levar: serde_json::Value,
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let mesas = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT m.id, m.nome,
                    EXISTS (SELECT 1 FROM comandas c WHERE c.mesa_id = m.id AND c.fechada_em IS NULL) AS ocupada,
                    coalesce((SELECT sum(v.total_centavos + v.taxa_servico_centavos) FROM vendas v
                              JOIN comandas c ON c.id = v.comanda_id
                              WHERE c.mesa_id = m.id AND c.fechada_em IS NULL AND v.situacao = 'pendente'), 0)::int8
                        AS aberto_centavos,
                    m.codigo::text AS codigo,
                    (SELECT ch.tipo FROM chamados_da_mesa ch
                     WHERE ch.mesa_id = m.id AND ch.atendido_em IS NULL) AS chamado,
                    coalesce((SELECT jsonb_agg(jsonb_build_object('id', v.id, 'numero', v.numero,
                                                                  'pronto', v.pronta_em IS NOT NULL)
                                               ORDER BY v.id)
                              FROM vendas v
                              WHERE lower(btrim(v.levar_na_mesa)) = lower(btrim(m.nome))
                                AND v.status_entrega <> 'retirado'
                                AND v.situacao NOT IN ('cancelada', 'estornada')
                                AND v.criada_no_aparelho_em > now() - interval '12 hours'), '[]') AS para_levar
             FROM mesas m ORDER BY length(m.nome), m.nome"
        )
        .select_as::<Mesa>()
        .await
    })
    .await?;
    let pode_cadastrar = exigir(usuario.id, Permissao::VendedoresGerenciar).await.is_ok();
    let public_id = na_plataforma(async |_| Loja::find(loja).await)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .public_id;
    let cardapio_publicado = em_loja(loja, async |tx| {
        db::query!(tx, "SELECT cardapio_publicado FROM configuracoes_loja")
            .scalar::<bool>()
            .await
    })
    .await?
    .unwrap_or(false);
    let cardapio = format!(
        "{}/cardapio/{public_id}",
        laravel::config().app.url.trim_end_matches('/')
    );
    Ok(inertia::render(
        "Mesas/Index",
        json!({
            "mesas": mesas,
            "pode_cadastrar": pode_cadastrar,
            "cardapio": cardapio,
            "cardapio_publicado": cardapio_publicado,
        }),
    ))
}

#[laravel::input]
pub struct NovaMesa {
    #[validate(required.message("Informe o nome ou número da mesa."), max_length(20).message("Use no máximo 20 caracteres."))]
    nome: String,
}

impl ValidatesRequest for NovaMesa {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::VendedoresGerenciar).await
    }
}

pub async fn store(Valid(dados): Valid<NovaMesa>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let nome = dados.nome.trim().to_string();
    let gravado = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO mesas (tenant_id, nome, created_at, updated_at) VALUES ({loja}, {nome}, now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match gravado {
        Err(erro) if db::is_unique_violation(&erro) => invalid!(nome => "Já existe uma mesa com esse nome."),
        resultado => resultado?,
    };
    inertia::flash("aviso", "Mesa cadastrada.")?;
    Ok(redirect!(index))
}

#[derive(Debug, Serialize, db::FromRow)]
struct Comanda {
    id: i64,
    pessoa: Option<String>,
    /// Itens das vendas ainda não pagas nem desfeitas, com a venda de cada um.
    #[db(json)]
    itens: serde_json::Value,
    /// Itens mais a taxa de serviço.
    total_centavos: i64,
    pago_centavos: i64,
    taxa_servico_centavos: i64,
    sem_taxa_de_servico: bool,
}

/// Mesa aberta (H71 a H73): comandas da mesa e das pessoas, itens lançados e o que falta pagar.
pub async fn show(usuario: Authenticated<User>, Params(mesa): Params<i64>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let (nome, comandas, percentual) = em_loja(loja, async |tx| {
        let nome = db::query!(tx, "SELECT nome FROM mesas WHERE id = {mesa}")
            .scalar::<String>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let comandas = db::query!(
            tx,
            "SELECT c.id, c.pessoa,
                    coalesce((SELECT jsonb_agg(jsonb_build_object('id', i.id, 'venda', v.numero, 'nome', i.nome,
                                  'quantidade', i.quantidade, 'preco_centavos', i.preco_centavos, 'opcoes', i.opcoes,
                                  'observacao', i.observacao) ORDER BY v.id, i.ordem)
                              FROM vendas v JOIN itens_da_venda i ON i.venda_id = v.id
                              WHERE v.comanda_id = c.id AND v.situacao IN ('pendente', 'paga')), '[]') AS itens,
                    coalesce((SELECT sum(v.total_centavos + v.taxa_servico_centavos) FROM vendas v
                              WHERE v.comanda_id = c.id AND v.situacao IN ('pendente', 'paga')), 0)::int8
                        AS total_centavos,
                    coalesce((SELECT sum(p.valor_centavos) FROM pagamentos p JOIN vendas v ON v.id = p.venda_id
                              WHERE v.comanda_id = c.id AND p.revertido_em IS NULL), 0)::int8 AS pago_centavos,
                    coalesce((SELECT sum(v.taxa_servico_centavos) FROM vendas v
                              WHERE v.comanda_id = c.id AND v.situacao IN ('pendente', 'paga')), 0)::int8
                        AS taxa_servico_centavos,
                    c.sem_taxa_de_servico
             FROM comandas c WHERE c.mesa_id = {mesa} AND c.fechada_em IS NULL
             ORDER BY c.pessoa IS NOT NULL, c.id"
        )
        .select_as::<Comanda>()
        .await?;
        let percentual = db::query!(tx, "SELECT taxa_de_servico_percentual::float8 FROM configuracoes_loja")
            .scalar::<f64>()
            .await?
            .unwrap_or_default();
        Ok((nome, comandas, percentual))
    })
    .await?;
    if comandas.is_empty() {
        return Err(laravel::abort(404));
    }
    let catalogo = crate::cardapio::catalogo_publico(loja).await?;
    Ok(inertia::render(
        "Mesas/Show",
        json!({
            "mesa": { "id": mesa, "nome": nome },
            "comandas": comandas,
            "catalogo": catalogo,
            "taxa_de_servico_percentual": percentual,
        }),
    ))
}
