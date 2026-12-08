//! Regras do catálogo num lugar só (H28, RF-03, RN-05): quando um grupo de opções impede publicar
//! o produto e quanto custa um item com as opções escolhidas.

use laravel::db::{self, AnyTransaction};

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

/// Preço de um item: o preço do produto mais as opções escolhidas. Opção grátis custa zero e não
/// muda nada (H28 CA4, RF-03 CA2 e CA3).
pub fn preco_do_item(preco_do_produto: i64, opcoes_escolhidas: &[i64]) -> i64 {
    preco_do_produto + opcoes_escolhidas.iter().sum::<i64>()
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

    #[test]
    fn adicional_pago_soma_e_gratis_nao_muda() {
        assert_eq!(preco_do_item(2500, &[]), 2500);
        assert_eq!(preco_do_item(2500, &[400, 300]), 3200);
        assert_eq!(preco_do_item(2500, &[0, 0]), 2500);
        assert_eq!(preco_do_item(2500, &[400, 0]), 2900);
    }
}
