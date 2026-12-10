//! Regras do catálogo num lugar só (H28, RF-03, RN-05): quando um grupo de opções impede publicar
//! o produto e quanto custa um item com as opções escolhidas.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};

/// O que a validação precisa saber de um grupo de opções.
#[derive(Debug, Clone, PartialEq)]
pub struct GrupoParaConferir {
    pub nome: String,
    pub minimo: i16,
    pub maximo: i16,
    pub opcoes: usize,
}

/// Motivos que impedem publicar um produto com estes grupos (H28 CA3). Vazio: pode publicar.
pub fn problemas(grupos: &[GrupoParaConferir]) -> Vec<String> {
    let mut problemas = Vec::new();
    for grupo in grupos {
        if grupo.minimo > grupo.maximo {
            problemas.push(format!(
                "{}: o mínimo ({}) passa do máximo ({}).",
                grupo.nome, grupo.minimo, grupo.maximo
            ));
        }
        if (grupo.opcoes as i64) < i64::from(grupo.minimo) {
            problemas.push(format!(
                "{}: pede {} escolha(s), mas tem {} opção(ões).",
                grupo.nome, grupo.minimo, grupo.opcoes
            ));
        }
    }
    problemas
}

/// Grupos do produto com a contagem de opções, na transação da loja de quem chama.
pub async fn grupos_do_produto(
    tx: &mut AnyTransaction<'_>,
    produto_id: i64,
) -> laravel::Result<Vec<GrupoParaConferir>> {
    let linhas = db::query!(
        tx,
        "SELECT g.nome, g.minimo, g.maximo, (SELECT count(*) FROM opcoes o WHERE o.grupo_id = g.id) AS opcoes
         FROM grupos_de_opcoes g WHERE g.produto_id = {produto_id} ORDER BY g.ordem, g.id"
    )
    .select()
    .await?;
    linhas
        .iter()
        .map(|linha| {
            Ok(GrupoParaConferir {
                nome: linha.try_get("nome")?,
                minimo: linha.try_get("minimo")?,
                maximo: linha.try_get("maximo")?,
                opcoes: linha.try_get::<i64>("opcoes")? as usize,
            })
        })
        .collect()
}

/// Tudo que impede publicar este produto: grupos inválidos e, se for combo, combo sem item
/// nenhum (D-32). Roda na transação da loja de quem chama.
pub async fn problemas_do_produto(tx: &mut AnyTransaction<'_>, produto_id: i64) -> laravel::Result<Vec<String>> {
    let grupos = grupos_do_produto(tx, produto_id).await?;
    let mut problemas = problemas(&grupos);
    let combo = db::query!(tx, "SELECT combo FROM produtos WHERE id = {produto_id}")
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
    if combo {
        let itens = db::query!(tx, "SELECT count(*) FROM itens_do_combo WHERE combo_id = {produto_id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        if itens == 0 && grupos.is_empty() {
            problemas.push("O combo ainda não tem itens nem escolhas.".to_string());
        }
    }
    Ok(problemas)
}

/// Um grupo na hora da venda: a regra e quantas opções a pessoa marcou.
#[derive(Debug, Clone, PartialEq)]
pub struct EscolhasDoGrupo {
    pub nome: String,
    pub minimo: i16,
    pub maximo: i16,
    pub marcadas: usize,
}

/// Confere as escolhas antes de confirmar o item ou o combo (RF-03 CA1, H29 CA2): grupo
/// obrigatório sem escolha ou com escolhas demais impede a confirmação.
pub fn conferir_escolhas(grupos: &[EscolhasDoGrupo]) -> Result<(), Vec<String>> {
    let faltas: Vec<String> = grupos
        .iter()
        .filter_map(|grupo| {
            let marcadas = grupo.marcadas as i64;
            if marcadas < i64::from(grupo.minimo) {
                Some(format!("Escolha {} em {}.", grupo.minimo, grupo.nome))
            } else if marcadas > i64::from(grupo.maximo) {
                Some(format!("Escolha no máximo {} em {}.", grupo.maximo, grupo.nome))
            } else {
                None
            }
        })
        .collect();
    if faltas.is_empty() { Ok(()) } else { Err(faltas) }
}

/// Um produto escolhido dentro do combo: o acréscimo da opção (zero quando a troca não custa nada)
/// e os adicionais pagos marcados para esse produto.
#[derive(Debug, Clone, PartialEq)]
pub struct EscolhaNoCombo {
    pub acrescimo: i64,
    pub adicionais: Vec<i64>,
}

/// Preço do combo (H29 CA3): o preço do combo vale para o conjunto, sem somar o preço avulso dos
/// produtos de dentro; acréscimos das escolhas e adicionais pagos somam.
pub fn preco_do_combo(preco_do_combo: i64, escolhas: &[EscolhaNoCombo], adicionais_dos_fixos: &[i64]) -> i64 {
    let escolhas: i64 = escolhas
        .iter()
        .map(|escolha| escolha.acrescimo + escolha.adicionais.iter().sum::<i64>())
        .sum();
    preco_do_combo + escolhas + adicionais_dos_fixos.iter().sum::<i64>()
}

/// Preço de um item: o preço do produto mais as opções escolhidas. Opção grátis custa zero e não
/// muda nada (H28 CA4, RF-03 CA2 e CA3).
pub fn preco_do_item(preco_do_produto: i64, opcoes_escolhidas: &[i64]) -> i64 {
    preco_do_produto + opcoes_escolhidas.iter().sum::<i64>()
}

// Catálogo servido ao PDV (H30) e guardado por versão para conferir a venda (H33).

#[derive(Debug, Clone, Serialize, Deserialize, db::FromRow)]
pub struct Categoria {
    pub id: i64,
    pub nome: String,
    pub ordem: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, db::FromRow)]
pub struct Produto {
    pub id: i64,
    pub categoria_id: i64,
    pub nome: String,
    pub preco_centavos: i64,
    pub disponivel: bool,
    pub combo: bool,
    /// O que vai no produto, como a loja escreveu; o cardápio mostra embaixo do nome.
    #[serde(default)]
    pub ingredientes: Option<String>,
    #[serde(default)]
    pub foto_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Opcao {
    pub id: i64,
    pub nome: String,
    pub preco_centavos: i64,
    pub produto_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, db::FromRow)]
pub struct Grupo {
    pub id: i64,
    pub produto_id: i64,
    pub nome: String,
    pub minimo: i16,
    pub maximo: i16,
    #[db(json)]
    pub opcoes: Vec<Opcao>,
}

#[derive(Debug, Clone, Serialize, Deserialize, db::FromRow)]
pub struct ItemDoCombo {
    pub combo_id: i64,
    pub produto_id: i64,
    pub quantidade: i16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalogo {
    pub versao: i64,
    pub categorias: Vec<Categoria>,
    pub produtos: Vec<Produto>,
    pub grupos: Vec<Grupo>,
    pub itens_do_combo: Vec<ItemDoCombo>,
}

/// Catálogo inteiro da loja da transação, como o PDV guarda no aparelho (H30).
pub async fn atual(tx: &mut AnyTransaction<'_>, versao: i64) -> laravel::Result<Catalogo> {
    let categorias = db::query!(tx, "SELECT id, nome, ordem FROM categorias ORDER BY ordem, id")
        .select_as::<Categoria>()
        .await?;
    let produtos = db::query!(
        tx,
        "SELECT id, categoria_id, nome, preco_centavos, disponivel, combo, ingredientes,
                '/storage/' || foto AS foto_url
         FROM produtos ORDER BY nome, id"
    )
    .select_as::<Produto>()
    .await?;
    let grupos = db::query!(
        tx,
        "SELECT g.id, g.produto_id, g.nome, g.minimo, g.maximo,
                coalesce((SELECT jsonb_agg(jsonb_build_object('id', o.id, 'nome', o.nome,
                                           'preco_centavos', o.preco_centavos, 'produto_id', o.produto_id)
                                           ORDER BY o.ordem, o.id)
                          FROM opcoes o WHERE o.grupo_id = g.id), '[]') AS opcoes
         FROM grupos_de_opcoes g ORDER BY g.produto_id, g.ordem, g.id"
    )
    .select_as::<Grupo>()
    .await?;
    let itens_do_combo = db::query!(
        tx,
        "SELECT combo_id, produto_id, quantidade FROM itens_do_combo ORDER BY combo_id, ordem, id"
    )
    .select_as::<ItemDoCombo>()
    .await?;
    Ok(Catalogo {
        versao,
        categorias,
        produtos,
        grupos,
        itens_do_combo,
    })
}

/// Catálogo atual, guardado como servido: o pedido feito com ele é conferido por ele (H33).
pub async fn servir(tx: &mut AnyTransaction<'_>, loja: i64) -> laravel::Result<Catalogo> {
    let versao = db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let catalogo = atual(tx, versao).await?;
    let dados = serde_json::to_string(&catalogo)?;
    db::query!(
        tx,
        "INSERT INTO catalogos_servidos (tenant_id, versao, dados, created_at, updated_at)
         VALUES ({loja}, {versao}, {dados}::jsonb, now(), now())
         ON CONFLICT (tenant_id, versao) DO NOTHING"
    )
    .insert()
    .await?;
    Ok(catalogo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grupo(nome: &str, minimo: i16, maximo: i16, opcoes: usize) -> GrupoParaConferir {
        GrupoParaConferir {
            nome: nome.to_string(),
            minimo,
            maximo,
            opcoes,
        }
    }

    #[test]
    fn grupo_valido_nao_impede_publicar() {
        assert!(problemas(&[grupo("Ponto da carne", 1, 1, 3), grupo("Extras", 0, 5, 2)]).is_empty());
        assert!(problemas(&[]).is_empty());
    }

    #[test]
    fn minimo_maior_que_o_maximo_impede_publicar() {
        assert_eq!(
            problemas(&[grupo("Molhos", 3, 2, 4)]),
            ["Molhos: o mínimo (3) passa do máximo (2)."]
        );
    }

    #[test]
    fn menos_opcoes_que_o_minimo_impede_publicar() {
        assert_eq!(
            problemas(&[grupo("Ponto da carne", 1, 1, 0)]),
            ["Ponto da carne: pede 1 escolha(s), mas tem 0 opção(ões)."]
        );
        assert!(problemas(&[grupo("Pão", 2, 2, 2)]).is_empty());
    }

    fn escolhas(nome: &str, minimo: i16, maximo: i16, marcadas: usize) -> EscolhasDoGrupo {
        EscolhasDoGrupo {
            nome: nome.to_string(),
            minimo,
            maximo,
            marcadas,
        }
    }

    #[test]
    fn escolha_obrigatoria_faltando_impede_confirmar() {
        assert_eq!(
            conferir_escolhas(&[escolhas("Bebida", 1, 1, 0), escolhas("Molhos", 0, 2, 0)]),
            Err(vec!["Escolha 1 em Bebida.".to_string()])
        );
        assert_eq!(
            conferir_escolhas(&[escolhas("Molhos", 0, 2, 3)]),
            Err(vec!["Escolha no máximo 2 em Molhos.".to_string()])
        );
        assert_eq!(
            conferir_escolhas(&[escolhas("Bebida", 1, 1, 1), escolhas("Molhos", 0, 2, 0)]),
            Ok(())
        );
    }

    #[test]
    fn preco_do_combo_vale_para_o_conjunto_e_soma_adicionais() {
        // Combo de 39,00: trocar o refrigerante pelo suco custa 2,00 e o bacon no lanche, 4,00.
        let refrigerante = EscolhaNoCombo {
            acrescimo: 0,
            adicionais: vec![],
        };
        let suco = EscolhaNoCombo {
            acrescimo: 200,
            adicionais: vec![],
        };
        assert_eq!(preco_do_combo(3900, &[refrigerante.clone()], &[]), 3900);
        assert_eq!(preco_do_combo(3900, &[suco], &[]), 4100);
        assert_eq!(preco_do_combo(3900, &[refrigerante], &[400, 0]), 4300);
        let lanche_com_bacon = EscolhaNoCombo {
            acrescimo: 0,
            adicionais: vec![400],
        };
        assert_eq!(preco_do_combo(3900, &[lanche_com_bacon], &[]), 4300);
    }

    #[test]
    fn adicional_pago_soma_e_gratis_nao_muda() {
        assert_eq!(preco_do_item(2500, &[]), 2500);
        assert_eq!(preco_do_item(2500, &[400, 300]), 3200);
        assert_eq!(preco_do_item(2500, &[0, 0]), 2500);
        assert_eq!(preco_do_item(2500, &[400, 0]), 2900);
    }
}
