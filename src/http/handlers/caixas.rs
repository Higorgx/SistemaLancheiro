//! Abrir caixa (H36, RF-09 CA1, UC-02). A abertura é rota de servidor: sem conexão não abre
//! (arquitetura seção 8). Um aparelho tem no máximo um caixa aberto na loja.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, exigir, loja_ativa, perfil_na_loja};
use crate::http::handlers::pdv;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
pub struct CaixaAberto {
    pub id: i64,
    pub usuario_id: i64,
    pub aparelho: String,
    pub operador: String,
    pub valor_inicial_centavos: i64,
    pub aberto_em: Timestamp,
}

#[derive(Debug, Serialize, db::FromRow)]
pub struct MovimentoDoCaixa {
    pub id: i64,
    pub caixa_id: i64,
    pub tipo: String,
    pub valor_centavos: i64,
    pub motivo: String,
    pub operador: String,
    pub feito_no_aparelho_em: Timestamp,
}

/// Valor que o sistema registrou em cada forma, para a conferência do fechamento (H39 CA1).
#[derive(Debug, Serialize)]
pub struct RegistradoNoCaixa {
    pub caixa_id: i64,
    pub dinheiro: i64,
    pub cartao: i64,
    /// Pix pela chave: confirmado e o que falta confirmar (H102).
    pub pix_chave: crate::caixa::PixNoCaixa,
}

#[laravel::input]
pub struct Abertura {
    #[validate(
        required.message("Este aparelho ainda não tem identificação. Abra o PDV uma vez com internet."),
        max_length(80).message("Identificação do aparelho inválida.")
    )]
    aparelho: String,
    #[validate(
        required.message("Informe o valor inicial."),
        min_value(0).message("O valor inicial não pode ser negativo.")
    )]
    valor_inicial_centavos: i64,
    /// Aberto do PDV (H115): volta para ele, com o pedido montado na tela.
    #[serde(default)]
    do_pdv: bool,
}

impl ValidatesRequest for Abertura {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::CaixaOperar).await
    }
}

/// Pedido que a loja recebe depois de sair da cozinha: a retirada no Caixa e a entrega no acerto.
#[derive(Debug, Serialize, db::FromRow)]
pub struct PedidoAReceber {
    pub id: i64,
    pub numero: String,
    pub nome: Option<String>,
    pub entregador: Option<String>,
    pub falta_centavos: i64,
    pub pagamento_previsto: Option<String>,
    pub troco_para_centavos: Option<i64>,
    pub pronto: bool,
    pub levar_na_mesa: Option<String>,
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::CaixaOperar).await?;
    let loja = loja_ativa()?;
    let (caixas, movimentos, registrados, retiradas) = em_loja(loja, async |tx| {
        let caixas = db::query!(
            tx,
            "SELECT caixas.id, caixas.usuario_id, caixas.aparelho, users.name AS operador, caixas.valor_inicial_centavos, caixas.aberto_em
             FROM caixas JOIN users ON users.id = caixas.usuario_id
             WHERE caixas.fechado_em IS NULL ORDER BY caixas.aberto_em, caixas.id"
        )
        .select_as::<CaixaAberto>()
        .await?;
        let movimentos = db::query!(
            tx,
            "SELECT m.id, m.caixa_id, m.tipo, m.valor_centavos, m.motivo, users.name AS operador, m.feito_no_aparelho_em
             FROM movimentos_do_caixa m
             JOIN caixas ON caixas.id = m.caixa_id AND caixas.fechado_em IS NULL
             JOIN users ON users.id = m.usuario_id
             ORDER BY m.feito_no_aparelho_em, m.id"
        )
        .select_as::<MovimentoDoCaixa>()
        .await?;
        let mut registrados = Vec::with_capacity(caixas.len());
        for caixa in &caixas {
            let registrado = crate::caixa::registrado_no_caixa(tx, caixa.id).await?;
            registrados.push(RegistradoNoCaixa {
                caixa_id: caixa.id,
                dinheiro: registrado.dinheiro,
                cartao: registrado.cartao,
                pix_chave: crate::caixa::pix_no_caixa(tx, caixa.id).await?,
            });
        }
        // Retirada (do PDV ou do cardápio) que ainda não saiu do balcão, nas últimas 24 horas.
        let retiradas = db::query!(
            tx,
            "SELECT v.id, v.numero,
                    coalesce(cl.nome, v.nome_do_cliente, 'final ' || right(v.celular_do_cliente, 4)) AS nome,
                    NULL::text AS entregador,
                    greatest(v.total_centavos + v.taxa_entrega_centavos + v.taxa_servico_centavos
                             - coalesce((SELECT sum(p.valor_centavos) FROM pagamentos p
                                         WHERE p.venda_id = v.id AND p.revertido_em IS NULL), 0), 0)::int8
                        AS falta_centavos,
                    v.pagamento_previsto, v.troco_para_centavos, v.pronta_em IS NOT NULL AS pronto,
                    v.levar_na_mesa
             FROM vendas v LEFT JOIN clientes cl ON cl.id = v.cliente_id
             WHERE v.tipo_de_entrega = 'retirada' AND v.situacao NOT IN ('cancelada', 'estornada')
               -- Levar na mesa: o Caixa só recebe; quem marca a entrega é o garçom, em Mesas (D-128).
               AND CASE WHEN v.levar_na_mesa IS NULL THEN v.status_entrega <> 'retirado'
                        ELSE v.situacao = 'pendente' END
               AND v.criada_no_aparelho_em > now() - interval '24 hours'
             ORDER BY v.pronta_em NULLS LAST, v.id"
        )
            .select_as::<PedidoAReceber>()
            .await?;
        Ok((caixas, movimentos, registrados, retiradas))
    })
    .await?;

    let opera_qualquer_caixa = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .is_some_and(|perfil| perfil.opera_qualquer_caixa());

    Ok(inertia::render(
        "Caixa/Index",
        props! { caixas, movimentos, registrados, opera_qualquer_caixa, retiradas },
    ))
}

pub async fn store(usuario: Authenticated<User>, Valid(abertura): Valid<Abertura>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let aparelho = abertura.aparelho.trim().to_string();
    let valor = abertura.valor_inicial_centavos;
    let aberto = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO caixas (tenant_id, usuario_id, aparelho, valor_inicial_centavos, aberto_em, created_at, updated_at)
             VALUES ({loja}, {usuario_id}, {aparelho}, {valor}, now(), now(), now())"
        )
        .insert()
        .await
    })
    .await;
    match aberto {
        Err(erro) if db::is_unique_violation(&erro) => {
            invalid!(aparelho => "Este aparelho já tem um caixa aberto. Feche esse caixa antes de abrir outro.")
        }
        resultado => resultado?,
    };

    inertia::flash("aviso", "Caixa aberto.")?;
    if abertura.do_pdv {
        return Ok(redirect!(pdv::index));
    }
    Ok(redirect!(index))
}

/// Caixa aberto pelo usuário na loja, para o trilho (`auth.caixa`).
pub async fn do_usuario(loja: i64, usuario_id: i64) -> laravel::Result<Option<String>> {
    let aparelho = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT aparelho FROM caixas WHERE usuario_id = {usuario_id} AND fechado_em IS NULL
             ORDER BY aberto_em DESC LIMIT 1"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    Ok(aparelho.map(|aparelho| format!("caixa {aparelho}")))
}
