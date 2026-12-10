//! Tendências para o dono: o ano mês a mês, dia e hora de pico, produtos em alta e em queda, canais
//! e formas de pagamento mudando, clientes frequentes que sumiram, e "sacadas" em frase curta.
//! Vendas canceladas e estornadas ficam de fora. Só para quem vê todas as vendas.

use laravel::auth::Authenticated;
use laravel::db::{self, AnyTransaction};
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::acesso::{exigir, loja_ativa};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[derive(Debug, Serialize, db::FromRow)]
struct Mes {
    mes: String,
    vendas: i64,
    total_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Horario {
    /// 1 = segunda … 7 = domingo.
    dia: i32,
    hora: i32,
    vendas: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct DiaDaSemana {
    dia: i32,
    media_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ProdutoNoPeriodo {
    nome: String,
    quantidade: i64,
    quantidade_antes: i64,
    total_centavos: i64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Fatia {
    nome: String,
    agora: f64,
    antes: f64,
}

#[derive(Debug, Serialize, db::FromRow)]
struct ClienteSumido {
    id: i64,
    nome: String,
    telefone: Option<String>,
    compras: i64,
    total_centavos: i64,
    dias_sem_comprar: i32,
}

#[derive(Debug, Serialize, db::FromRow)]
struct Preparo {
    pico: Option<f64>,
    fora: Option<f64>,
}

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    exigir(usuario.id, Permissao::RelatoriosVer).await?;
    exigir(usuario.id, Permissao::VendasVerTodas).await?;
    let loja = loja_ativa()?;
    let dados = em_loja(loja, async |tx| Tendencias::ler(tx).await).await?;
    let sacadas = dados.sacadas();
    let Tendencias {
        meses,
        horarios,
        dias,
        produtos,
        canais,
        formas,
        sumidos,
        preparo,
    } = dados;
    // Nome e telefone de cliente só para quem atende cliente (D-42): o Contador vê o relatório sem eles.
    let sumidos = exigir(usuario.id, Permissao::VendasCriar)
        .await
        .is_ok()
        .then_some(sumidos);
    Ok(inertia::render(
        "Relatorios/Tendencias",
        props! { sacadas, meses, horarios, dias, produtos, canais, formas, sumidos, preparo },
    ))
}

struct Tendencias {
    meses: Vec<Mes>,
    horarios: Vec<Horario>,
    dias: Vec<DiaDaSemana>,
    produtos: Vec<ProdutoNoPeriodo>,
    canais: Vec<Fatia>,
    formas: Vec<Fatia>,
    sumidos: Vec<ClienteSumido>,
    preparo: Preparo,
}

impl Tendencias {
    async fn ler(tx: &mut AnyTransaction<'_>) -> laravel::Result<Self> {
        let meses = db::query!(
            tx,
            "WITH hoje AS (SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date AS dia)
             SELECT to_char(m, 'YYYY-MM') AS mes,
                    count(v.id) AS vendas, coalesce(sum(v.total_centavos), 0)::int8 AS total_centavos
             FROM hoje, generate_series(date_trunc('month', hoje.dia) - interval '11 months',
                                        date_trunc('month', hoje.dia), interval '1 month') m
             LEFT JOIN vendas v ON v.situacao NOT IN ('cancelada', 'estornada')
                  AND date_trunc('month', v.criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo') = m
             GROUP BY m ORDER BY m"
        )
        .select_as::<Mes>()
        .await?;

        // Média por dia de semana e hora nos últimos 91 dias (13 de cada dia da semana).
        let horarios = db::query!(
            tx,
            "SELECT extract(isodow FROM l)::int AS dia, extract(hour FROM l)::int AS hora, count(*) AS vendas
             FROM (SELECT criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo' AS l FROM vendas
                   WHERE situacao NOT IN ('cancelada', 'estornada')
                     AND criada_no_aparelho_em >= now() - interval '91 days') v
             GROUP BY 1, 2 ORDER BY 1, 2"
        )
        .select_as::<Horario>()
        .await?;

        let dias = db::query!(
            tx,
            "SELECT extract(isodow FROM l)::int AS dia, (sum(total_centavos) / 13)::int8 AS media_centavos
             FROM (SELECT criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo' AS l, total_centavos FROM vendas
                   WHERE situacao NOT IN ('cancelada', 'estornada')
                     AND criada_no_aparelho_em >= now() - interval '91 days') v
             GROUP BY 1 ORDER BY 1"
        )
        .select_as::<DiaDaSemana>()
        .await?;

        // Últimos 30 dias contra os 30 anteriores.
        let produtos = db::query!(
            tx,
            "SELECT i.nome,
                    coalesce(sum(i.quantidade) FILTER (WHERE v.criada_no_aparelho_em >= now() - interval '30 days'), 0)::int8
                        AS quantidade,
                    coalesce(sum(i.quantidade) FILTER (WHERE v.criada_no_aparelho_em < now() - interval '30 days'), 0)::int8
                        AS quantidade_antes,
                    coalesce(sum(i.quantidade * i.preco_centavos)
                             FILTER (WHERE v.criada_no_aparelho_em >= now() - interval '30 days'), 0)::int8 AS total_centavos
             FROM itens_da_venda i JOIN vendas v ON v.id = i.venda_id
             WHERE v.situacao NOT IN ('cancelada', 'estornada') AND v.criada_no_aparelho_em >= now() - interval '60 days'
             GROUP BY i.nome ORDER BY total_centavos DESC"
        )
        .select_as::<ProdutoNoPeriodo>()
        .await?;

        // Participação nos últimos 30 dias contra os 30 dias de seis meses atrás.
        let canais = db::query!(
            tx,
            "WITH v AS (SELECT canal AS nome, criada_no_aparelho_em >= now() - interval '30 days' AS agora FROM vendas
                        WHERE situacao NOT IN ('cancelada', 'estornada')
                          AND (criada_no_aparelho_em >= now() - interval '30 days'
                               OR criada_no_aparelho_em BETWEEN now() - interval '210 days' AND now() - interval '180 days'))
             SELECT nome,
                    coalesce(count(*) FILTER (WHERE agora)::float8 / nullif((SELECT count(*) FROM v WHERE agora), 0), 0) AS agora,
                    coalesce(count(*) FILTER (WHERE NOT agora)::float8 / nullif((SELECT count(*) FROM v WHERE NOT agora), 0), 0) AS antes
             FROM v GROUP BY nome ORDER BY agora DESC"
        )
        .select_as::<Fatia>()
        .await?;

        let formas = db::query!(
            tx,
            "WITH p AS (SELECT forma AS nome, valor_centavos, feito_no_aparelho_em >= now() - interval '30 days' AS agora
                        FROM pagamentos
                        WHERE revertido_em IS NULL
                          AND (feito_no_aparelho_em >= now() - interval '30 days'
                               OR feito_no_aparelho_em BETWEEN now() - interval '210 days' AND now() - interval '180 days'))
             SELECT nome,
                    coalesce(sum(valor_centavos) FILTER (WHERE agora)::float8
                             / nullif((SELECT sum(valor_centavos) FROM p WHERE agora), 0), 0) AS agora,
                    coalesce(sum(valor_centavos) FILTER (WHERE NOT agora)::float8
                             / nullif((SELECT sum(valor_centavos) FROM p WHERE NOT agora), 0), 0) AS antes
             FROM p GROUP BY nome ORDER BY agora DESC"
        )
        .select_as::<Fatia>()
        .await?;

        // Frequente (5 compras ou mais) que está sem comprar há 30 dias e há mais que o dobro do
        // intervalo médio dele.
        let sumidos = db::query!(
            tx,
            "SELECT c.id, c.nome, c.telefone, count(*) AS compras, sum(v.total_centavos)::int8 AS total_centavos,
                    (now()::date - max(v.criada_no_aparelho_em)::date)::int AS dias_sem_comprar
             FROM vendas v JOIN clientes c ON c.id = v.cliente_id
             WHERE v.situacao NOT IN ('cancelada', 'estornada') AND c.anonimizado_em IS NULL
             GROUP BY c.id
             HAVING count(*) >= 5
                AND max(v.criada_no_aparelho_em) < now() - interval '30 days'
                AND now() - max(v.criada_no_aparelho_em)
                    > 2 * (max(v.criada_no_aparelho_em) - min(v.criada_no_aparelho_em)) / (count(*) - 1)
             ORDER BY sum(v.total_centavos) DESC
             LIMIT 10"
        )
        .select_as::<ClienteSumido>()
        .await?;

        let preparo = db::query!(
            tx,
            "SELECT avg(minutos) FILTER (WHERE hora BETWEEN 19 AND 21) AS pico,
                    avg(minutos) FILTER (WHERE hora NOT BETWEEN 19 AND 21) AS fora
             FROM (SELECT extract(epoch FROM pronta_em - criada_no_aparelho_em)::float8 / 60 AS minutos,
                          extract(hour FROM criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::int AS hora
                   FROM vendas
                   WHERE pronta_em IS NOT NULL AND situacao NOT IN ('cancelada', 'estornada')
                     AND criada_no_aparelho_em >= now() - interval '30 days') v"
        )
        .select_as::<Preparo>()
        .await?
        .pop()
        .unwrap_or(Preparo { pico: None, fora: None });

        Ok(Self {
            meses,
            horarios,
            dias,
            produtos,
            canais,
            formas,
            sumidos,
            preparo,
        })
    }

    /// Achados em frase curta, cada um com o número e o que fazer.
    fn sacadas(&self) -> Vec<String> {
        let mut sacadas = Vec::new();

        if let [.., anterior, ultimo, _atual] = self.meses.as_slice()
            && anterior.total_centavos > 0
        {
            let variacao = percentual(ultimo.total_centavos, anterior.total_centavos);
            sacadas.push(format!(
                "{} faturou {} ({}{}% sobre {}).",
                nome_do_mes(&ultimo.mes),
                reais_inteiros(ultimo.total_centavos),
                if variacao >= 0 { "+" } else { "" },
                variacao,
                nome_do_mes(&anterior.mes).to_lowercase(),
            ));
        }

        let com_venda: Vec<_> = self.dias.iter().filter(|dia| dia.media_centavos > 0).collect();
        if let (Some(melhor), Some(pior)) = (
            com_venda.iter().max_by_key(|dia| dia.media_centavos),
            com_venda.iter().min_by_key(|dia| dia.media_centavos),
        ) && melhor.dia != pior.dia
        {
            sacadas.push(format!(
                "{} rende {}× {} ({} contra {} por dia): reforce a equipe e o estoque para {}.",
                DIAS[melhor.dia as usize - 1],
                format!("{:.1}", melhor.media_centavos as f64 / pior.media_centavos as f64).replace('.', ","),
                DIAS_ARTIGO[pior.dia as usize - 1],
                reais_inteiros(melhor.media_centavos),
                reais_inteiros(pior.media_centavos),
                DIAS_ARTIGO[melhor.dia as usize - 1],
            ));
        }

        let total: i64 = self.horarios.iter().map(|h| h.vendas).sum();
        let mut por_hora = [0i64; 24];
        for horario in &self.horarios {
            por_hora[horario.hora as usize] += horario.vendas;
        }
        if let Some((pico, _)) = por_hora.iter().enumerate().max_by_key(|(_, vendas)| **vendas)
            && total > 0
        {
            let janela: i64 = por_hora[pico.saturating_sub(1)..=(pico + 1).min(23)].iter().sum();
            sacadas.push(format!(
                "O pico é às {pico}h: {}% das vendas saem entre {}h e {}h.",
                janela * 100 / total,
                pico.saturating_sub(1),
                pico + 2,
            ));
        }

        let relevantes = self.produtos.iter().filter(|p| p.quantidade_antes >= 20);
        let variacoes: Vec<_> = relevantes
            .map(|p| (p, percentual(p.quantidade, p.quantidade_antes)))
            .collect();
        if let Some((produto, variacao)) = variacoes.iter().max_by_key(|(_, v)| *v)
            && *variacao >= 10
        {
            sacadas.push(format!(
                "{} está em alta: +{variacao}% em 30 dias. Destaque no cardápio e confira o estoque.",
                produto.nome
            ));
        }
        if let Some((produto, variacao)) = variacoes.iter().min_by_key(|(_, v)| *v)
            && *variacao <= -10
        {
            sacadas.push(format!(
                "{} caiu {}% em 30 dias. Vale rever preço, foto ou posição no cardápio.",
                produto.nome, -variacao
            ));
        }

        if let Some(pix) = self.formas.iter().find(|f| f.nome == "pix_chave")
            && pix.antes > 0.0
            && (pix.agora - pix.antes).abs() >= 0.05
        {
            sacadas.push(format!(
                "O Pix é {}% do que entra (era {}% há seis meses).",
                (pix.agora * 100.0).round(),
                (pix.antes * 100.0).round()
            ));
        }
        if let Some(cardapio) = self.canais.iter().find(|c| c.nome == "cardapio")
            && cardapio.agora - cardapio.antes >= 0.05
        {
            sacadas.push(format!(
                "O cardápio digital já traz {}% dos pedidos (era {}%). Divulgue o link e o QR Code.",
                (cardapio.agora * 100.0).round(),
                (cardapio.antes * 100.0).round()
            ));
        }

        if let (Some(pico), Some(fora)) = (self.preparo.pico, self.preparo.fora)
            && pico - fora >= 3.0
        {
            sacadas.push(format!(
                "Das 19h às 22h a cozinha leva {} min por pedido, contra {} min no resto do dia. \
                 Adiante o preparo do que mais sai.",
                pico.round(),
                fora.round()
            ));
        }

        if !self.sumidos.is_empty() {
            sacadas.push(format!(
                "{} {} sem comprar há mais de um mês. Uma mensagem pode trazer de volta.",
                self.sumidos.len(),
                if self.sumidos.len() == 1 {
                    "cliente frequente está"
                } else {
                    "clientes frequentes estão"
                }
            ));
        }

        sacadas
    }
}

const DIAS: [&str; 7] = ["Segunda", "Terça", "Quarta", "Quinta", "Sexta", "Sábado", "Domingo"];
const DIAS_ARTIGO: [&str; 7] = [
    "a segunda",
    "a terça",
    "a quarta",
    "a quinta",
    "a sexta",
    "o sábado",
    "o domingo",
];

fn percentual(agora: i64, antes: i64) -> i64 {
    if antes == 0 {
        return 0;
    }
    ((agora - antes) as f64 * 100.0 / antes as f64).round() as i64
}

fn nome_do_mes(mes: &str) -> String {
    const NOMES: [&str; 12] = [
        "Janeiro",
        "Fevereiro",
        "Março",
        "Abril",
        "Maio",
        "Junho",
        "Julho",
        "Agosto",
        "Setembro",
        "Outubro",
        "Novembro",
        "Dezembro",
    ];
    mes.get(5..7)
        .and_then(|numero| numero.parse::<usize>().ok())
        .and_then(|numero| NOMES.get(numero.wrapping_sub(1)))
        .map_or_else(|| mes.to_string(), |nome| nome.to_string())
}

/// "R$ 12.345", sem centavos: para frase, não para conferir caixa.
fn reais_inteiros(centavos: i64) -> String {
    let inteiro = (centavos as f64 / 100.0).round() as i64;
    let digitos = inteiro.abs().to_string();
    let mut agrupado = String::new();
    for (indice, digito) in digitos.chars().enumerate() {
        if indice > 0 && (digitos.len() - indice).is_multiple_of(3) {
            agrupado.push('.');
        }
        agrupado.push(digito);
    }
    format!("R$ {}{agrupado}", if inteiro < 0 { "-" } else { "" })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reais_inteiros_agrupa_milhar() {
        assert_eq!(reais_inteiros(123_456_789), "R$ 1.234.568");
        assert_eq!(reais_inteiros(99_900), "R$ 999");
        assert_eq!(reais_inteiros(0), "R$ 0");
    }

    #[test]
    fn mes_por_extenso() {
        assert_eq!(nome_do_mes("2026-11"), "Novembro");
        assert_eq!(nome_do_mes("x"), "x");
    }
}
