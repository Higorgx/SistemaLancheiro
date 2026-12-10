//! Pedido feito pelo cliente no cardápio digital (H65, H66, RF-15 CA2 a CA4). O servidor confere
//! como a venda do PDV: produto disponível, opções obrigatórias completas e preço.

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, ValidatesRequest, invalid};
use serde_json::json;

use crate::cardapio::{PedidoDoCliente, confirmar, loja_publicada};
use crate::entrega::{Destino, Endereco};
use crate::tenant::em_loja;

/// Teto por IP na rota, antes de ler a loja: o maior limite que a loja pode escolher (H147).
pub const TETO_POR_IP_POR_MINUTO: u32 = 30;

#[laravel::input]
pub struct Pedido {
    catalogo_versao: i64,
    total_centavos: i64,
    #[validate(min_items(1).message("O pedido está vazio."), max_items(100).message("Use no máximo 100 itens."))]
    itens: Vec<ItemDoPedido>,
    #[validate(required.message("Escolha entrega ou retirada."))]
    tipo_de_entrega: String,
    endereco: Option<EnderecoDoPedido>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    #[serde(default)]
    taxa_centavos: i64,
    /// "whatsapp" quando o cliente veio pelo link mandado na conversa (H74 CA3).
    origem: Option<String>,
    #[validate(
        required_unless(tipo_de_entrega, "mesa").message("Escolha como vai pagar."),
        one_of("pix_chave", "dinheiro", "cartao").message("Escolha como vai pagar.")
    )]
    pagamento: Option<String>,
    troco_para_centavos: Option<i64>,
    /// Código do QR Code da mesa (pedido feito sentado).
    #[validate(max_length(40))]
    mesa: Option<String>,
    /// Celular com DDD para o status pelo WhatsApp (H149).
    #[validate(max_length(20))]
    celular: Option<String>,
    /// Na retirada, a mesa onde a loja leva o pedido.
    #[validate(max_length(20).message("Escolha uma mesa da lista."))]
    levar_na_mesa: Option<String>,
    /// Cardápio aberto pelo QR do balcão (`?no_local=1`): só ele pode pedir para levar na mesa.
    #[serde(default)]
    no_local: bool,
    /// Na retirada, o nome para o painel de senhas.
    #[validate(max_length(80).message("Use até 80 caracteres no nome."))]
    nome: Option<String>,
    /// Cliente com conta: guarda o endereço da entrega (D-124).
    #[serde(default)]
    salvar_endereco: bool,
}

// Cliente sem login: qualquer um pede; o limite de pedidos segura o abuso (H66 CA3).
impl ValidatesRequest for Pedido {
    async fn authorize(_: &laravel::http::Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

#[laravel::input]
pub struct EnderecoDoPedido {
    #[validate(max_length(80))]
    nome: Option<String>,
    #[validate(max_length(20))]
    telefone: Option<String>,
    #[validate(max_length(160))]
    logradouro: Option<String>,
    #[validate(max_length(20))]
    numero: Option<String>,
    #[validate(max_length(80))]
    bairro: Option<String>,
    #[validate(max_length(80))]
    cidade: Option<String>,
    #[validate(max_length(160))]
    referencia: Option<String>,
    #[validate(max_length(9))]
    cep: Option<String>,
}

#[laravel::input]
pub struct ItemDoPedido {
    produto_id: i64,
    quantidade: i32,
    preco_centavos: i64,
    observacao: Option<String>,
    #[serde(default)]
    opcoes: Vec<i64>,
}

pub async fn store(
    Params(loja): Params<String>,
    session: Session,
    entrada: ValidRequest<Pedido>,
) -> laravel::Result<Redirect> {
    let (pedido, request) = entrada.into_parts();
    let public_id = loja;
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    // Limites que a loja escolhe dentro da faixa (H147 CA2): por IP e somando todos os clientes.
    let (por_ip, por_loja) = em_loja(loja.id, async |tx| {
        laravel::db::query!(
            tx,
            "SELECT pedidos_por_ip_por_minuto, pedidos_por_loja_por_minuto FROM configuracoes_loja"
        )
        .select_as::<(i32, i32)>()
        .await
        .map(|linhas| linhas.into_iter().next().unwrap_or((10, 30)))
    })
    .await?;
    let limites = [
        (format!("cardapio:{}:{}", loja.id, request.ip()), por_ip),
        (format!("cardapio:{}", loja.id), por_loja),
    ];
    for (chave, maximo) in &limites {
        if rate_limit::check(chave, Limit::per_minute(*maximo as u32))
            .await?
            .is_err()
        {
            invalid!(itens => "Muitos pedidos agora. Espere um minuto e tente de novo.");
        }
    }
    for (chave, maximo) in &limites {
        rate_limit::hit(chave, Limit::per_minute(*maximo as u32)).await?;
    }

    let itens = pedido
        .itens
        .iter()
        .map(|item| {
            json!({
                "produto_id": item.produto_id,
                "quantidade": item.quantidade,
                "preco_centavos": item.preco_centavos,
                "observacao": item.observacao,
                "opcoes": item.opcoes,
            })
        })
        .collect();
    let pedido = PedidoDoCliente {
        catalogo_versao: pedido.catalogo_versao,
        total_centavos: pedido.total_centavos,
        itens,
        tipo_de_entrega: pedido.tipo_de_entrega,
        endereco: pedido.endereco.map(|endereco| Endereco {
            nome: endereco.nome.unwrap_or_default().trim().to_string(),
            telefone: endereco.telefone.unwrap_or_default().trim().to_string(),
            logradouro: endereco.logradouro.unwrap_or_default().trim().to_string(),
            numero: endereco.numero.unwrap_or_default().trim().to_string(),
            bairro: endereco.bairro.unwrap_or_default().trim().to_string(),
            cidade: endereco.cidade.unwrap_or_default().trim().to_string(),
            referencia: endereco.referencia,
            cep: endereco
                .cep
                .map(|cep| cep.chars().filter(char::is_ascii_digit).collect::<String>())
                .filter(|cep| !cep.is_empty()),
        }),
        destino: Destino {
            bairro: None,
            latitude: pedido.latitude,
            longitude: pedido.longitude,
        },
        taxa_centavos: pedido.taxa_centavos,
        pelo_whatsapp: pedido.origem.as_deref() == Some("whatsapp"),
        pagamento: pedido.pagamento,
        troco_para_centavos: pedido.troco_para_centavos,
        mesa: pedido.mesa,
        celular: pedido.celular,
        levar_na_mesa: pedido.levar_na_mesa,
        no_local: pedido.no_local,
        nome: pedido.nome,
        cliente: session.get::<i64>(&crate::conta_do_cardapio::chave_do_cliente(loja.id)),
        salvar_endereco: pedido.salvar_endereco,
    };
    let pela_mesa = pedido.tipo_de_entrega == "mesa" || pedido.levar_na_mesa.is_some();
    if pela_mesa && !crate::acesso::modulos(loja.id).await?.mesa {
        invalid!(itens => "Esta loja não recebe pedidos pela mesa.");
    }
    match confirmar(loja.id, pedido).await? {
        Ok((id, _)) => Ok(redirect!(show, (public_id, id.to_string()))),
        Err(motivo) => invalid!(itens => motivo),
    }
}

/// Pedido como o cliente acompanha pelo link.
#[derive(Debug, laravel::db::FromRow)]
struct Acompanhamento {
    uuid: laravel::str::Uuid,
    numero: String,
    situacao: String,
    tipo_de_entrega: Option<String>,
    status_entrega: Option<String>,
    estimativa_minutos: Option<i32>,
    total: i64,
    pagamento_previsto: Option<String>,
    troco_para_centavos: Option<i64>,
    mesa: Option<String>,
    levar_na_mesa: Option<String>,
    pronto: bool,
    created_at: laravel::time::Timestamp,
}

/// Acompanhamento do pedido pelo link: status e estimativa (H68 CA2, CA4). Quem escolheu Pix vê
/// o QR Code da chave da loja com o valor do pedido até a loja dar o pedido como pago.
pub async fn show(Params((loja, pedido)): Params<(String, String)>) -> laravel::Result<Page> {
    let public_id = loja;
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    let venda = em_loja(loja.id, async |tx| {
        laravel::db::query!(
            tx,
            "SELECT uuid, numero, situacao, tipo_de_entrega, status_entrega, estimativa_minutos,
                    (total_centavos + taxa_entrega_centavos + taxa_servico_centavos)::int8 AS total, pagamento_previsto,
                    troco_para_centavos, created_at,
                    (SELECT m.nome FROM comandas c JOIN mesas m ON m.id = c.mesa_id WHERE c.id = comanda_id) AS mesa,
                    levar_na_mesa, pronta_em IS NOT NULL AS pronto
             FROM vendas WHERE uuid::text = {pedido} AND canal IN ('cardapio', 'whatsapp', 'mesa')"
        )
        .select_as::<Acompanhamento>()
        .await
        .map(|linhas| linhas.into_iter().next())
    })
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    let pix = if venda.pagamento_previsto.as_deref() == Some("pix_chave") && venda.situacao == "pendente" {
        pix_do_pedido(loja.id, venda.uuid, venda.total).await?
    } else {
        None
    };
    Ok(inertia::render(
        "Cardapio/Pedido",
        json!({
            "loja": loja.nome,
            "link": format!("/cardapio/{public_id}"),
            "numero": venda.numero,
            "tipo_de_entrega": venda.tipo_de_entrega,
            "status": venda.status_entrega,
            "estimativa_minutos": venda.estimativa_minutos,
            "total_centavos": venda.total,
            "pagamento": venda.pagamento_previsto,
            "troco_para_centavos": venda.troco_para_centavos,
            "pago": venda.situacao == "paga",
            "pix": pix,
            "mesa": venda.mesa,
            "levar_na_mesa": venda.levar_na_mesa,
            "pronto": venda.pronto,
            "criado_em": venda.created_at,
        }),
    ))
}

/// Copia e cola do Pix pela chave da loja, com o valor do pedido; nada quando a loja tirou a chave.
async fn pix_do_pedido(loja: i64, venda: laravel::str::Uuid, valor: i64) -> laravel::Result<Option<String>> {
    let pix = crate::http::handlers::chave_pix::pix_da_loja(loja)
        .await?
        .filter(|pix| pix.modo == "chave");
    Ok(pix.and_then(|pix| {
        Some(crate::pix::br_code(&crate::pix::Cobranca {
            chave: pix.chave?,
            recebedor: pix.recebedor?,
            cidade: pix.cidade?,
            valor_centavos: valor,
            venda,
        }))
    }))
}
