//! Venda criada no PDV (H33, RF-02, RF-03 CA1, RF-04 CA1, RF-23 CA3). O aparelho grava a venda
//! primeiro e manda o evento `venda_criada`; aqui ela é conferida pelo catálogo da versão que o
//! aparelho usou e gravada com preço congelado. Venda que não confere fica rejeitada com motivo.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};

use crate::catalogo::{self, Catalogo, EscolhaNoCombo, EscolhasDoGrupo};
use crate::events::PedidoConfirmado;
use crate::sincronizacao::EventoDoAparelho;

#[derive(Debug, Clone, Deserialize)]
pub struct VendaDoAparelho {
    pub numero: String,
    pub catalogo_versao: i64,
    pub itens: Vec<ItemVendido>,
    pub total_centavos: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ItemVendido {
    pub produto_id: i64,
    pub quantidade: i32,
    /// Preço de uma unidade com as opções, como o aparelho calculou.
    pub preco_centavos: i64,
    /// Texto vazio chega como `null` (o servidor converte texto vazio em nulo).
    #[serde(default)]
    pub observacao: Option<String>,
    #[serde(default)]
    pub opcoes: Vec<i64>,
}

/// Opção como ficou na venda: nome e preço da versão do catálogo usada.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OpcaoVendida {
    pub id: i64,
    pub grupo: String,
    pub nome: String,
    pub preco_centavos: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemConferido {
    pub produto_id: i64,
    pub nome: String,
    pub quantidade: i32,
    pub preco_centavos: i64,
    pub observacao: Option<String>,
    pub opcoes: Vec<OpcaoVendida>,
    pub inclui: Vec<String>,
}

pub fn reais(centavos: i64) -> String {
    format!("R$ {},{:02}", centavos / 100, centavos % 100)
}

/// Confere a venda contra o catálogo da versão informada: produto disponível, opções do próprio
/// produto, obrigatórias completas, preço de cada item e total. Erro é o motivo da rejeição.
pub fn conferir(catalogo: &Catalogo, venda: &VendaDoAparelho) -> Result<Vec<ItemConferido>, String> {
    let numero = venda.numero.trim();
    if numero.is_empty() || numero.chars().count() > 20 {
        return Err("Número da venda inválido.".to_string());
    }
    if venda.itens.is_empty() || venda.itens.len() > 100 {
        return Err("A venda precisa de 1 a 100 itens.".to_string());
    }

    let mut conferidos = Vec::with_capacity(venda.itens.len());
    for item in &venda.itens {
        let Some(produto) = catalogo.produtos.iter().find(|produto| produto.id == item.produto_id) else {
            return Err(format!(
                "Produto {} não está no catálogo da versão {}.",
                item.produto_id, catalogo.versao
            ));
        };
        if !produto.disponivel {
            return Err(format!("{} está indisponível.", produto.nome));
        }
        if !(1..=99).contains(&item.quantidade) {
            return Err(format!("Quantidade de {} fora de 1 a 99.", produto.nome));
        }
        let observacao = item.observacao.as_deref().unwrap_or("").trim();
        if observacao.chars().count() > 140 {
            return Err(format!("Observação de {} passa de 140 letras.", produto.nome));
        }

        let grupos: Vec<_> = catalogo
            .grupos
            .iter()
            .filter(|grupo| grupo.produto_id == produto.id)
            .collect();
        let mut opcoes = Vec::with_capacity(item.opcoes.len());
        for (posicao, &opcao_id) in item.opcoes.iter().enumerate() {
            if item.opcoes[..posicao].contains(&opcao_id) {
                return Err(format!("Opção repetida em {}.", produto.nome));
            }
            let achada = grupos.iter().find_map(|grupo| {
                grupo
                    .opcoes
                    .iter()
                    .find(|opcao| opcao.id == opcao_id)
                    .map(|opcao| (grupo, opcao))
            });
            let Some((grupo, opcao)) = achada else {
                return Err(format!("Opção {opcao_id} não é de {}.", produto.nome));
            };
            opcoes.push(OpcaoVendida {
                id: opcao.id,
                grupo: grupo.nome.clone(),
                nome: opcao.nome.clone(),
                preco_centavos: opcao.preco_centavos,
            });
        }
        let escolhas: Vec<EscolhasDoGrupo> = grupos
            .iter()
            .map(|grupo| EscolhasDoGrupo {
                nome: grupo.nome.clone(),
                minimo: grupo.minimo,
                maximo: grupo.maximo,
                marcadas: opcoes.iter().filter(|opcao| opcao.grupo == grupo.nome).count(),
            })
            .collect();
        if let Err(faltas) = catalogo::conferir_escolhas(&escolhas) {
            return Err(format!("{}: {}", produto.nome, faltas.join(" ")));
        }

        let precos: Vec<i64> = opcoes.iter().map(|opcao| opcao.preco_centavos).collect();
        // No combo, escolhas e adicionais pagos são grupos do próprio combo (D-32): cada opção soma
        // ao preço do conjunto, sem o preço avulso dos itens fixos.
        let preco = if produto.combo {
            let escolhas: Vec<EscolhaNoCombo> = precos
                .iter()
                .map(|&acrescimo| EscolhaNoCombo {
                    acrescimo,
                    adicionais: Vec::new(),
                })
                .collect();
            catalogo::preco_do_combo(produto.preco_centavos, &escolhas, &[])
        } else {
            catalogo::preco_do_item(produto.preco_centavos, &precos)
        };
        if preco != item.preco_centavos {
            return Err(format!(
                "Preço de {} não confere: o catálogo da versão {} dá {}.",
                produto.nome,
                catalogo.versao,
                reais(preco)
            ));
        }

        let inclui = catalogo
            .itens_do_combo
            .iter()
            .filter(|fixo| fixo.combo_id == produto.id)
            .map(|fixo| {
                let nome = catalogo
                    .produtos
                    .iter()
                    .find(|outro| outro.id == fixo.produto_id)
                    .map_or("Produto", |outro| outro.nome.as_str());
                format!("{} {nome}", fixo.quantidade)
            })
            .collect();
        conferidos.push(ItemConferido {
            produto_id: produto.id,
            nome: produto.nome.clone(),
            quantidade: item.quantidade,
            preco_centavos: preco,
            observacao: (!observacao.is_empty()).then(|| observacao.to_string()),
            opcoes,
            inclui,
        });
    }

    let total: i64 = conferidos
        .iter()
        .map(|item| item.preco_centavos * i64::from(item.quantidade))
        .sum();
    if total != venda.total_centavos {
        return Err(format!("Total não confere: os itens somam {}.", reais(total)));
    }
    Ok(conferidos)
}

/// Aplica `venda_criada` na transação da sincronização. Tudo é conferido antes da primeira escrita:
/// a rejeição não deixa venda pela metade.
pub async fn criar(
    tx: &mut AnyTransaction<'_>,
    evento: &EventoDoAparelho,
    usuario_id: i64,
) -> laravel::Result<Result<(), String>> {
    let venda: VendaDoAparelho = match serde_json::from_value(evento.dados.clone()) {
        Ok(venda) => venda,
        Err(erro) => return Ok(Err(format!("Dados da venda inválidos: {erro}."))),
    };
    let versao = venda.catalogo_versao;
    let servido = db::query!(tx, "SELECT dados FROM catalogos_servidos WHERE versao = {versao}")
        .scalar::<serde_json::Value>()
        .await?;
    let Some(servido) = servido else {
        return Ok(Err(format!(
            "A versão {versao} do catálogo não foi entregue a nenhum aparelho desta loja."
        )));
    };
    let catalogo: Catalogo = serde_json::from_value(servido)?;
    let itens = match conferir(&catalogo, &venda) {
        Ok(itens) => itens,
        Err(motivo) => return Ok(Err(motivo)),
    };

    let (loja, uuid, numero, aparelho, criada) = (
        evento.loja,
        evento.id,
        venda.numero.trim(),
        &evento.aparelho,
        evento.criado_em,
    );
    let total = venda.total_centavos;
    let venda_id = db::query!(
        tx,
        "INSERT INTO vendas (tenant_id, uuid, numero, aparelho, usuario_id, catalogo_versao, total_centavos,
                             criada_no_aparelho_em, created_at, updated_at)
         VALUES ({loja}, {uuid}, {numero}, {aparelho}, {usuario_id}, {versao}, {total}, {criada}, now(), now())
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("venda sem id"))?;

    for (ordem, item) in itens.iter().enumerate() {
        let ordem = ordem as i32;
        let (produto_id, nome, quantidade, preco, observacao) = (
            item.produto_id,
            &item.nome,
            item.quantidade,
            item.preco_centavos,
            &item.observacao,
        );
        let opcoes = serde_json::to_string(&item.opcoes)?;
        let inclui = serde_json::to_string(&item.inclui)?;
        db::query!(
            tx,
            "INSERT INTO itens_da_venda (tenant_id, venda_id, produto_id, nome, quantidade, preco_centavos,
                                         observacao, opcoes, inclui, ordem, created_at, updated_at)
             VALUES ({loja}, {venda_id}, {produto_id}, {nome}, {quantidade}, {preco}, {observacao},
                     {opcoes}::jsonb, {inclui}::jsonb, {ordem}, now(), now())"
        )
        .insert()
        .await?;
    }

    // Comanda da cozinha (H34 CA1): vai para a fila de impressão e avisa a tela da cozinha. O aviso
    // sai pela fila de transmissão só depois do commit; se a transação desfizer, ele some junto.
    let comanda = comanda_da_cozinha(numero, &itens);
    db::query!(
        tx,
        "INSERT INTO documentos_impressao (tenant_id, tipo, conteudo, created_at, updated_at)
         VALUES ({loja}, 'comanda_cozinha', {comanda}, now(), now())"
    )
    .insert()
    .await?;
    PedidoConfirmado::new(loja, uuid, numero).dispatch().await?;
    Ok(Ok(()))
}

/// Texto da comanda da cozinha: quantidade e nome do item, e embaixo o que vem junto, as opções e a
/// observação, nunca escondida (docs/design.md, 6.2).
pub fn comanda_da_cozinha(numero: &str, itens: &[ItemConferido]) -> String {
    let mut linhas = vec![format!("COZINHA - Pedido {numero}")];
    for item in itens {
        linhas.push(format!("{}x {}", item.quantidade, item.nome));
        if !item.inclui.is_empty() {
            linhas.push(format!("   Inclui {}", item.inclui.join(", ")));
        }
        for opcao in &item.opcoes {
            let sinal = if opcao.preco_centavos > 0 { "+ " } else { "" };
            linhas.push(format!("   {sinal}{}", opcao.nome));
        }
        if let Some(observacao) = &item.observacao {
            linhas.push(format!("   Obs.: {observacao}"));
        }
    }
    linhas.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogo::{Grupo, ItemDoCombo, Opcao, Produto};

    fn produto(id: i64, nome: &str, preco: i64, disponivel: bool) -> Produto {
        Produto {
            id,
            categoria_id: 1,
            nome: nome.to_string(),
            preco_centavos: preco,
            disponivel,
            combo: false,
        }
    }

    fn catalogo() -> Catalogo {
        let opcao = |id, nome: &str, preco| Opcao {
            id,
            nome: nome.to_string(),
            preco_centavos: preco,
            produto_id: None,
        };
        Catalogo {
            versao: 7,
            categorias: vec![],
            produtos: vec![
                produto(1, "X-Salada", 2800, true),
                produto(2, "Refrigerante", 700, true),
                produto(3, "Milkshake", 1600, false),
                Produto {
                    combo: true,
                    ..produto(4, "Combo", 3900, true)
                },
            ],
            grupos: vec![
                Grupo {
                    id: 10,
                    produto_id: 1,
                    nome: "Ponto".to_string(),
                    minimo: 1,
                    maximo: 1,
                    opcoes: vec![opcao(100, "Ao ponto", 0), opcao(101, "Bem passada", 0)],
                },
                Grupo {
                    id: 11,
                    produto_id: 1,
                    nome: "Adicionais".to_string(),
                    minimo: 0,
                    maximo: 3,
                    opcoes: vec![opcao(110, "Bacon", 400), opcao(111, "Cebola", 0)],
                },
            ],
            itens_do_combo: vec![ItemDoCombo {
                combo_id: 4,
                produto_id: 2,
                quantidade: 1,
            }],
        }
    }

    fn item(produto_id: i64, preco: i64, opcoes: Vec<i64>) -> ItemVendido {
        ItemVendido {
            produto_id,
            quantidade: 1,
            preco_centavos: preco,
            observacao: None,
            opcoes,
        }
    }

    fn venda(itens: Vec<ItemVendido>, total: i64) -> VendaDoAparelho {
        VendaDoAparelho {
            numero: "A1B2-0001".to_string(),
            catalogo_versao: 7,
            itens,
            total_centavos: total,
        }
    }

    #[test]
    fn venda_que_confere_volta_com_opcoes_e_preco_congelados() {
        let mut lanche = item(1, 3200, vec![100, 110, 111]);
        lanche.observacao = Some("  sem tomate ".to_string());
        lanche.quantidade = 2;
        let itens = conferir(&catalogo(), &venda(vec![lanche, item(4, 3900, vec![])], 10300)).unwrap();
        assert_eq!(itens[0].preco_centavos, 3200);
        assert_eq!(itens[0].observacao.as_deref(), Some("sem tomate"));
        assert_eq!(
            itens[0]
                .opcoes
                .iter()
                .map(|opcao| opcao.nome.as_str())
                .collect::<Vec<_>>(),
            ["Ao ponto", "Bacon", "Cebola"]
        );
        assert_eq!(itens[1].inclui, ["1 Refrigerante"]);
    }

    #[test]
    fn comanda_mostra_quantidade_inclui_opcoes_e_observacao() {
        let mut lanche = item(1, 3200, vec![100, 110]);
        lanche.observacao = Some("sem tomate".to_string());
        lanche.quantidade = 2;
        let itens = conferir(&catalogo(), &venda(vec![lanche, item(4, 3900, vec![])], 10300)).unwrap();
        assert_eq!(
            comanda_da_cozinha("A1B2-0001", &itens),
            "COZINHA - Pedido A1B2-0001\n2x X-Salada\n   Ao ponto\n   + Bacon\n   Obs.: sem tomate\n\
             1x Combo\n   Inclui 1 Refrigerante"
        );
    }

    #[test]
    fn obrigatoria_faltando_rejeita() {
        let erro = conferir(&catalogo(), &venda(vec![item(1, 2800, vec![])], 2800)).unwrap_err();
        assert!(erro.starts_with("X-Salada:"), "{erro}");
    }

    #[test]
    fn preco_ou_total_diferente_do_catalogo_rejeita() {
        let erro = conferir(&catalogo(), &venda(vec![item(1, 2800, vec![100, 110])], 2800)).unwrap_err();
        assert!(erro.contains("R$ 32,00"), "{erro}");
        let erro = conferir(&catalogo(), &venda(vec![item(2, 700, vec![])], 1)).unwrap_err();
        assert!(erro.starts_with("Total não confere"), "{erro}");
    }

    #[test]
    fn indisponivel_opcao_de_outro_produto_ou_produto_fora_da_versao_rejeitam() {
        assert!(
            conferir(&catalogo(), &venda(vec![item(3, 1600, vec![])], 1600))
                .unwrap_err()
                .contains("indisponível")
        );
        assert!(
            conferir(&catalogo(), &venda(vec![item(2, 700, vec![110])], 700))
                .unwrap_err()
                .contains("não é de Refrigerante")
        );
        assert!(
            conferir(&catalogo(), &venda(vec![item(99, 700, vec![])], 700))
                .unwrap_err()
                .contains("versão 7")
        );
    }
}
