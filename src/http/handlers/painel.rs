use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::acesso::{loja_ativa, perfil_na_loja};
use crate::http::handlers::vendas::VendaDaLista;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

/// O que a loja já fez dos primeiros passos e o que pede atenção agora.
#[derive(Debug, Serialize)]
struct Situacao {
    produtos: i64,
    impressora_configurada: bool,
    falhas_de_impressao: i64,
    /// Insumos abaixo do mínimo ou em falta (H58 CA1); nulo para quem não vê o estoque.
    estoque_baixo: Option<i64>,
}

/// Resumo do dia na hora de Brasília: vendas válidas, quantos pedidos e se há caixa aberto em algum aparelho.
#[derive(Debug, Serialize, db::FromRow)]
struct Hoje {
    vendas: i64,
    pedidos: i64,
    /// Mesmo dia da semana passada, até a mesma hora de agora (H112 CA1).
    vendas_semana_passada: i64,
    pedidos_semana_passada: i64,
    caixa_aberto: bool,
    /// Alguma venda, de qualquer dia: enquanto não houver, o painel mostra os primeiros passos (H110 CA2).
    ja_vendeu: bool,
}

/// Quantos pedidos do dia o painel lista; o resto fica em Vendas.
const ULTIMOS_PEDIDOS: i64 = 8;

async fn hoje(loja: i64) -> laravel::Result<Hoje> {
    em_loja(loja, async |tx| {
        let linhas = db::query!(
            tx,
            "WITH agora AS (SELECT now() AT TIME ZONE 'America/Sao_Paulo' AS local),
                  validas AS (
                      SELECT total_centavos, criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo' AS local
                      FROM vendas WHERE situacao NOT IN ('cancelada', 'estornada'))
             SELECT coalesce(sum(v.total_centavos) FILTER (WHERE v.local::date = a.local::date), 0)::int8 AS vendas,
                    count(*) FILTER (WHERE v.local::date = a.local::date) AS pedidos,
                    coalesce(sum(v.total_centavos) FILTER (WHERE v.local::date = a.local::date - 7
                                                             AND v.local::time <= a.local::time), 0)::int8
                        AS vendas_semana_passada,
                    count(*) FILTER (WHERE v.local::date = a.local::date - 7 AND v.local::time <= a.local::time)
                        AS pedidos_semana_passada,
                    EXISTS (SELECT 1 FROM caixas WHERE fechado_em IS NULL) AS caixa_aberto,
                    EXISTS (SELECT 1 FROM vendas) AS ja_vendeu
             FROM agora a LEFT JOIN validas v ON v.local::date IN (a.local::date, a.local::date - 7)
             GROUP BY a.local"
        )
        .select_as::<Hoje>()
        .await?;
        Ok(linhas.into_iter().next().expect("agregado sempre devolve uma linha"))
    })
    .await
}

async fn situacao(loja: i64, ve_estoque: bool) -> laravel::Result<Situacao> {
    em_loja(loja, async |tx| {
        let agentes = db::query!(tx, "SELECT count(*) FROM agentes_impressao WHERE revogado_em IS NULL")
            .scalar::<i64>()
            .await?;
        let produtos = db::query!(tx, "SELECT count(*) FROM produtos").scalar::<i64>().await?;
        let falhas = db::query!(tx, "SELECT count(*) FROM documentos_impressao WHERE estado = 'falha'")
            .scalar::<i64>()
            .await?;
        let estoque_baixo = if ve_estoque {
            db::query!(tx, "SELECT count(*) FROM insumos WHERE saldo < minimo")
                .scalar::<i64>()
                .await?
        } else {
            None
        };
        Ok(Situacao {
            produtos: produtos.unwrap_or(0),
            impressora_configurada: agentes.unwrap_or(0) > 0,
            falhas_de_impressao: falhas.unwrap_or(0),
            estoque_baixo,
        })
    })
    .await
}

/// Pedidos de hoje, do mais novo para o mais antigo (H110 CA1). Quem só vê as próprias vendas vê só as suas.
async fn ultimos(loja: i64, usuario_id: i64, so_proprias: bool) -> laravel::Result<Vec<VendaDaLista>> {
    let limite = ULTIMOS_PEDIDOS;
    em_loja(loja, async |tx| {
        Ok(db::query!(
            tx,
            "SELECT v.id, v.numero, v.total_centavos, v.situacao, u.name AS vendedor, v.criada_no_aparelho_em,
                    v.revisao, v.canal, c.id AS cliente_id, c.nome AS cliente
             FROM vendas v JOIN users u ON u.id = v.usuario_id
             LEFT JOIN clientes c ON c.id = v.cliente_id
             WHERE (NOT {so_proprias} OR v.usuario_id = {usuario_id})
               AND (v.criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date
                   = (now() AT TIME ZONE 'America/Sao_Paulo')::date
             ORDER BY v.criada_no_aparelho_em DESC, v.id DESC LIMIT {limite}"
        )
        .select_as::<VendaDaLista>()
        .await?)
    })
    .await
}

#[laravel::auth::page(home)]
pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let permissoes = perfil_na_loja(loja, usuario_id)
        .await?
        .map(|perfil| perfil.permissoes())
        .unwrap_or_default();
    let ve_estoque = permissoes.contains(&Permissao::EstoqueVer);

    let hoje = hoje(loja).await?;
    // Sem acesso a Vendas, nada de lista: os links levariam a uma tela proibida.
    let ultimos = if permissoes.contains(&Permissao::VendasCriar) {
        Some(ultimos(loja, usuario_id, !permissoes.contains(&Permissao::VendasVerTodas)).await?)
    } else {
        None
    };

    Ok(inertia::render(
        "Painel/Index",
        props! {
            hoje,
            ultimos,
            situacao => inertia::defer(async move || situacao(loja, ve_estoque).await),
        },
    ))
}
