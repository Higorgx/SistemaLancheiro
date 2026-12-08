//! Correções de venda (H51, RF-24, RN-03, UC-09): cancelar, estornar, devolver itens e reabrir.
//!
//! Rota de servidor, sem caminho pela fila do aparelho: sem conexão não corrige (RF-23 CA4). A
//! correção, a auditoria e as saídas do caixa vão na mesma transação, com a venda travada, para que
//! uma venda já revertida não seja processada de novo (D-45).

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::autorizacao::AcaoSensivel;
use crate::tenant::em_loja;
use crate::vendas::reais;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Acao {
    Cancelamento,
    Estorno,
    Devolucao,
    Reabertura,
}

impl Acao {
    pub fn nome(self) -> &'static str {
        match self {
            Acao::Cancelamento => "cancelamento",
            Acao::Estorno => "estorno",
            Acao::Devolucao => "devolucao",
            Acao::Reabertura => "reabertura",
        }
    }

    /// A ação da RN-03 para a auditoria. Devolução não está na RN-03, mas o RF-24 CA1 pede a mesma
    /// autorização.
    fn auditoria(self) -> &'static str {
        match self {
            Acao::Cancelamento => AcaoSensivel::Cancelamento.nome(),
            Acao::Estorno => AcaoSensivel::Estorno.nome(),
            Acao::Devolucao => "devolucao",
            Acao::Reabertura => AcaoSensivel::Reabertura.nome(),
        }
    }
}

/// Pagamento da venda com o que ainda não saiu do caixa por correção anterior.
#[derive(Clone, Debug, PartialEq)]
pub struct Pago {
    pub pagamento_id: i64,
    pub caixa_id: i64,
    pub forma: String,
    pub restante: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Saida {
    pub pagamento_id: i64,
    pub caixa_id: i64,
    pub forma: String,
    pub valor: i64,
}

#[derive(Debug, PartialEq)]
pub struct Efeito {
    pub saidas: Vec<Saida>,
    pub nova_situacao: &'static str,
}

/// O que a correção faz com a venda e com o caixa (H51 CA2, CA3, CA5). Cancelamento, estorno e
/// reabertura tiram do caixa tudo o que ainda está nele, pagamento por pagamento; devolução tira o
/// valor dos itens devolvidos, dos pagamentos mais antigos para os mais novos.
pub fn efeito(
    acao: Acao,
    situacao: &str,
    pagos: &[Pago],
    devolvido: i64,
    teve_devolucao: bool,
) -> Result<Efeito, String> {
    match situacao {
        "cancelada" => return Err("Esta venda já foi cancelada.".to_string()),
        "estornada" => return Err("Esta venda já foi estornada.".to_string()),
        _ => {}
    }
    let paga = situacao == "paga";
    let tudo = || {
        pagos
            .iter()
            .filter(|pago| pago.restante > 0)
            .map(|pago| Saida {
                pagamento_id: pago.pagamento_id,
                caixa_id: pago.caixa_id,
                forma: pago.forma.clone(),
                valor: pago.restante,
            })
            .collect::<Vec<_>>()
    };
    match acao {
        Acao::Cancelamento => Ok(Efeito {
            saidas: tudo(),
            nova_situacao: "cancelada",
        }),
        Acao::Estorno if !paga => Err("Só venda paga é estornada; venda em aberto se cancela.".to_string()),
        Acao::Estorno => Ok(Efeito {
            saidas: tudo(),
            nova_situacao: "estornada",
        }),
        Acao::Reabertura if !paga => Err("A venda já está aberta.".to_string()),
        Acao::Reabertura if teve_devolucao => {
            Err("Venda com devolução não reabre: cancele ou estorne o que restou.".to_string())
        }
        Acao::Reabertura => Ok(Efeito {
            saidas: tudo(),
            nova_situacao: "pendente",
        }),
        Acao::Devolucao if !paga => Err("Só venda paga tem devolução.".to_string()),
        Acao::Devolucao if devolvido <= 0 => Err("Escolha os itens devolvidos.".to_string()),
        Acao::Devolucao => {
            let mut falta = devolvido;
            let mut saidas = Vec::new();
            for pago in pagos.iter().filter(|pago| pago.restante > 0) {
                if falta == 0 {
                    break;
                }
                let valor = falta.min(pago.restante);
                falta -= valor;
                saidas.push(Saida {
                    pagamento_id: pago.pagamento_id,
                    caixa_id: pago.caixa_id,
                    forma: pago.forma.clone(),
                    valor,
                });
            }
            if falta > 0 {
                return Err("A devolução passa do que foi pago.".to_string());
            }
            Ok(Efeito {
                saidas,
                nova_situacao: "paga",
            })
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Devolvido {
    pub item_id: i64,
    pub quantidade: i32,
}

pub struct Pedido<'a> {
    pub loja: i64,
    pub venda_id: i64,
    pub acao: Acao,
    pub motivo: &'a str,
    pub usuario_id: i64,
    pub autorizador_id: i64,
    pub itens: &'a [Devolvido],
}

/// Aplica a correção. `Ok(Err(motivo))` recusa sem gravar nada.
pub async fn corrigir(pedido: Pedido<'_>) -> laravel::Result<Result<(), String>> {
    let loja = pedido.loja;
    em_loja(loja, async |tx| aplicar(tx, &pedido).await).await
}

async fn aplicar(tx: &mut AnyTransaction<'_>, pedido: &Pedido<'_>) -> laravel::Result<Result<(), String>> {
    let (loja, venda_id) = (pedido.loja, pedido.venda_id);
    let venda = db::query!(
        tx,
        "SELECT numero, situacao, total_centavos FROM vendas WHERE id = {venda_id} FOR UPDATE"
    )
    .select()
    .await?;
    let Some(venda) = venda.first() else {
        return Err(laravel::abort(404));
    };
    let (numero, situacao, total): (String, String, i64) = (
        venda.try_get("numero")?,
        venda.try_get("situacao")?,
        venda.try_get("total_centavos")?,
    );
    let pix_a_confirmar = db::query!(
        tx,
        "SELECT EXISTS (SELECT 1 FROM pagamentos WHERE venda_id = {venda_id} AND revertido_em IS NULL
                        AND forma = 'pix_chave' AND pix_confirmado_em IS NULL)"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false);
    if pix_a_confirmar && !matches!(situacao.as_str(), "cancelada" | "estornada") {
        return Ok(Err(
            "Confirme ou recuse o Pix desta venda antes de corrigir.".to_string()
        ));
    }

    let linhas = db::query!(
        tx,
        "SELECT p.id, p.caixa_id, p.forma,
                p.valor_centavos - coalesce((SELECT sum(s.valor_centavos) FROM saidas_de_correcao s
                                             WHERE s.pagamento_id = p.id), 0)::bigint AS restante
         FROM pagamentos p WHERE p.venda_id = {venda_id} AND p.revertido_em IS NULL ORDER BY p.id"
    )
    .select()
    .await?;
    let mut pagos = Vec::with_capacity(linhas.len());
    for linha in &linhas {
        pagos.push(Pago {
            pagamento_id: linha.try_get("id")?,
            caixa_id: linha.try_get("caixa_id")?,
            forma: linha.try_get("forma")?,
            restante: linha.try_get("restante")?,
        });
    }

    let itens = db::query!(
        tx,
        "SELECT id, nome, quantidade, devolvidos, preco_centavos FROM itens_da_venda
         WHERE venda_id = {venda_id} ORDER BY ordem, id"
    )
    .select()
    .await?;
    let mut teve_devolucao = false;
    let mut devolvido = 0;
    let mut descricao = Vec::new();
    for linha in &itens {
        let (id, nome, quantidade, devolvidos, preco): (i64, String, i32, i32, i64) = (
            linha.try_get("id")?,
            linha.try_get("nome")?,
            linha.try_get("quantidade")?,
            linha.try_get("devolvidos")?,
            linha.try_get("preco_centavos")?,
        );
        teve_devolucao |= devolvidos > 0;
        if pedido.acao != Acao::Devolucao {
            continue;
        }
        let pedida: i32 = pedido
            .itens
            .iter()
            .filter(|item| item.item_id == id)
            .map(|item| item.quantidade)
            .sum();
        if pedida < 0 || pedida > quantidade - devolvidos {
            return Ok(Err(format!(
                "{nome}: dá para devolver no máximo {}.",
                quantidade - devolvidos
            )));
        }
        if pedida > 0 {
            devolvido += preco * i64::from(pedida);
            descricao.push(format!("{pedida} {nome}"));
        }
    }
    if pedido.itens.iter().any(|item| {
        !itens
            .iter()
            .any(|linha| linha.try_get::<i64>("id").ok() == Some(item.item_id))
    }) {
        return Ok(Err("Item não pertence a esta venda.".to_string()));
    }

    let efeito = match efeito(pedido.acao, &situacao, &pagos, devolvido, teve_devolucao) {
        Ok(efeito) => efeito,
        Err(motivo) => return Ok(Err(motivo)),
    };
    let mut fechado = false;
    for caixa in efeito.saidas.iter().map(|saida| saida.caixa_id) {
        fechado |= db::query!(tx, "SELECT fechado_em IS NOT NULL FROM caixas WHERE id = {caixa}")
            .scalar::<bool>()
            .await?
            .unwrap_or(true);
    }
    if fechado {
        return Ok(Err(
            "O caixa em que esta venda foi paga já fechou: a correção não muda um caixa conferido.".to_string(),
        ));
    }

    // Segunda trava, além do FOR UPDATE: a venda só muda se ainda está na situação lida.
    let nova = efeito.nova_situacao;
    let mudou = db::query!(
        tx,
        "UPDATE vendas SET situacao = {nova}, updated_at = now() WHERE id = {venda_id} AND situacao = {situacao}"
    )
    .update()
    .await?;
    if mudou != 1 {
        return Ok(Err(
            "A venda mudou enquanto a correção era feita. Abra a venda de novo.".to_string(),
        ));
    }

    let anterior = json!({
        "venda": numero,
        "situacao": situacao,
        "total_centavos": total,
        "pagamentos": pagos.iter().map(|pago| json!({ "forma": pago.forma, "no_caixa_centavos": pago.restante })).collect::<Vec<_>>(),
        "itens": itens.iter().map(|linha| json!({
            "nome": linha.try_get::<String>("nome").unwrap_or_default(),
            "quantidade": linha.try_get::<i32>("quantidade").unwrap_or_default(),
            "devolvidos": linha.try_get::<i32>("devolvidos").unwrap_or_default(),
        })).collect::<Vec<_>>(),
    })
    .to_string();
    let saiu: i64 = efeito.saidas.iter().map(|saida| saida.valor).sum();
    let mut motivo = format!("Venda {numero}: {}", pedido.motivo.trim());
    if !descricao.is_empty() {
        motivo.push_str(&format!(" (devolvidos: {})", descricao.join(", ")));
    }
    let novo = format!("{}; saída do caixa {}", efeito.nova_situacao, reais(saiu));
    let (acao, usuario_id, autorizador_id) = (pedido.acao.auditoria(), pedido.usuario_id, pedido.autorizador_id);
    let auditoria = db::query!(
        tx,
        "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, valor_anterior, valor_novo,
                                 created_at, updated_at)
         VALUES ({loja}, {acao}, {usuario_id}, {autorizador_id}, {motivo}, {anterior}, {novo}, now(), now())
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("auditoria sem id"))?;

    let nome_da_acao = pedido.acao.nome();
    for saida in &efeito.saidas {
        let (pagamento, caixa, forma, valor) = (saida.pagamento_id, saida.caixa_id, &saida.forma, saida.valor);
        db::query!(
            tx,
            "INSERT INTO saidas_de_correcao (tenant_id, auditoria_id, venda_id, pagamento_id, caixa_id, acao, forma,
                                            valor_centavos, created_at, updated_at)
             VALUES ({loja}, {auditoria}, {venda_id}, {pagamento}, {caixa}, {nome_da_acao}, {forma}, {valor},
                     now(), now())"
        )
        .insert()
        .await?;
    }
    for item in pedido.itens.iter().filter(|item| item.quantidade > 0) {
        let (item_id, quantidade) = (item.item_id, item.quantidade);
        db::query!(
            tx,
            "UPDATE itens_da_venda SET devolvidos = devolvidos + {quantidade}, updated_at = now()
             WHERE id = {item_id} AND venda_id = {venda_id}"
        )
        .update()
        .await?;
    }
    // Estoque (RF-24 CA4, D-49): cancelamento devolve o que ainda não voltou; devolução, os itens
    // devolvidos. Estorno e reabertura não mexem no estoque: o lanche já saiu ou ainda vai sair.
    let voltam: Vec<(i64, i32)> = match pedido.acao {
        Acao::Cancelamento => itens
            .iter()
            .map(|linha| {
                Ok((
                    linha.try_get::<i64>("id")?,
                    linha.try_get::<i32>("quantidade")? - linha.try_get::<i32>("devolvidos")?,
                ))
            })
            .collect::<laravel::Result<_>>()?,
        Acao::Devolucao => pedido
            .itens
            .iter()
            .map(|item| (item.item_id, item.quantidade))
            .collect(),
        Acao::Estorno | Acao::Reabertura => Vec::new(),
    };
    crate::estoque::reverter_venda(tx, loja, venda_id, &voltam, auditoria, pedido.usuario_id).await?;
    if pedido.acao != Acao::Devolucao {
        // Pagamento desfeito não conta mais para quitar a venda: a reaberta é paga de novo.
        db::query!(
            tx,
            "UPDATE pagamentos SET revertido_em = now(), updated_at = now()
             WHERE venda_id = {venda_id} AND revertido_em IS NULL"
        )
        .update()
        .await?;
    }
    Ok(Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pago(id: i64, forma: &str, restante: i64) -> Pago {
        Pago {
            pagamento_id: id,
            caixa_id: 9,
            forma: forma.to_string(),
            restante,
        }
    }

    fn por_forma(efeito: &Efeito) -> Vec<(&str, i64)> {
        efeito
            .saidas
            .iter()
            .map(|saida| (saida.forma.as_str(), saida.valor))
            .collect()
    }

    #[test]
    fn cancelamento_e_estorno_tiram_do_caixa_cada_forma_paga() {
        let pagos = [
            pago(1, "dinheiro", 500),
            pago(2, "cartao", 1200),
            pago(3, "pix_chave", 300),
        ];
        for (acao, situacao_nova) in [(Acao::Cancelamento, "cancelada"), (Acao::Estorno, "estornada")] {
            let efeito = efeito(acao, "paga", &pagos, 0, false).unwrap();
            assert_eq!(
                por_forma(&efeito),
                [("dinheiro", 500), ("cartao", 1200), ("pix_chave", 300)]
            );
            assert_eq!(efeito.nova_situacao, situacao_nova);
        }
    }

    #[test]
    fn cancelar_venda_em_aberto_sem_pagamento_nao_mexe_no_caixa() {
        let efeito = efeito(Acao::Cancelamento, "pendente", &[], 0, false).unwrap();
        assert_eq!(efeito.saidas, vec![]);
        assert_eq!(efeito.nova_situacao, "cancelada");
        assert_eq!(
            super::efeito(Acao::Estorno, "pendente", &[], 0, false).unwrap_err(),
            "Só venda paga é estornada; venda em aberto se cancela."
        );
    }

    #[test]
    fn devolucao_tira_o_valor_dos_itens_dos_pagamentos_mais_antigos_primeiro() {
        let pagos = [pago(1, "dinheiro", 500), pago(2, "cartao", 1200)];
        let efeito = efeito(Acao::Devolucao, "paga", &pagos, 700, false).unwrap();
        assert_eq!(por_forma(&efeito), [("dinheiro", 500), ("cartao", 200)]);
        assert_eq!(efeito.nova_situacao, "paga");
        assert_eq!(
            super::efeito(Acao::Devolucao, "paga", &pagos, 0, false).unwrap_err(),
            "Escolha os itens devolvidos."
        );
        assert_eq!(
            super::efeito(Acao::Devolucao, "paga", &pagos, 1800, false).unwrap_err(),
            "A devolução passa do que foi pago."
        );
    }

    #[test]
    fn cancelar_depois_da_devolucao_tira_so_o_que_restou() {
        let pagos = [pago(1, "dinheiro", 0), pago(2, "cartao", 1000)];
        let efeito = efeito(Acao::Cancelamento, "paga", &pagos, 0, true).unwrap();
        assert_eq!(por_forma(&efeito), [("cartao", 1000)]);
    }

    #[test]
    fn reabertura_desfaz_o_pagamento_e_volta_para_aberta() {
        let pagos = [pago(1, "dinheiro", 700)];
        let efeito = efeito(Acao::Reabertura, "paga", &pagos, 0, false).unwrap();
        assert_eq!(por_forma(&efeito), [("dinheiro", 700)]);
        assert_eq!(efeito.nova_situacao, "pendente");
        assert_eq!(
            super::efeito(Acao::Reabertura, "pendente", &pagos, 0, false).unwrap_err(),
            "A venda já está aberta."
        );
        assert_eq!(
            super::efeito(Acao::Reabertura, "paga", &pagos, 0, true).unwrap_err(),
            "Venda com devolução não reabre: cancele ou estorne o que restou."
        );
    }

    #[test]
    fn venda_ja_revertida_nao_e_processada_de_novo() {
        for acao in [Acao::Cancelamento, Acao::Estorno, Acao::Devolucao, Acao::Reabertura] {
            assert_eq!(
                efeito(acao, "cancelada", &[], 100, false).unwrap_err(),
                "Esta venda já foi cancelada."
            );
            assert_eq!(
                efeito(acao, "estornada", &[], 100, false).unwrap_err(),
                "Esta venda já foi estornada."
            );
        }
    }
}
