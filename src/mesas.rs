//! Mesa opcional (H70 a H73, RF-16): mesas, comandas da mesa ou da pessoa e divisão da conta.
//! Mesa exige conexão (D-07): tudo aqui roda no servidor, sem a fila do aparelho.

use crate::acesso::modulos;

/// Com o módulo mesa desligado, as rotas de mesa não existem (H70 CA2).
pub async fn exigir_modulo(loja: i64) -> laravel::Result<()> {
    if modulos(loja).await?.mesa {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

/// Lança itens numa comanda aberta (H71, H72): vira venda com canal mesa ligada à comanda, com a
/// mesa e a pessoa na comanda da cozinha. `Ok(Err(motivo))` não grava nada.
pub async fn lancar(
    loja: i64,
    comanda: i64,
    usuario_id: i64,
    pedido: serde_json::Value,
) -> laravel::Result<Result<String, String>> {
    crate::tenant::em_loja(loja, async |tx| {
        let Some((mesa, pessoa)) = laravel::db::query!(
            tx,
            "SELECT m.nome, c.pessoa FROM comandas c JOIN mesas m ON m.id = c.mesa_id
             WHERE c.id = {comanda} AND c.fechada_em IS NULL FOR UPDATE OF c"
        )
        .select_as::<(String, Option<String>)>()
        .await?
        .into_iter()
        .next() else {
            return Ok(Err("Esta comanda já foi fechada.".to_string()));
        };
        let mut dados = pedido;
        dados["mesa_ou_comanda"] = serde_json::Value::from(identificacao(&mesa, pessoa.as_deref()));
        let (id, numero) = match crate::vendas::criar_no_servidor(tx, loja, usuario_id, "mesa", "M", dados).await? {
            Ok(criada) => criada,
            Err(motivo) => return Ok(Err(motivo)),
        };
        laravel::db::query!(tx, "UPDATE vendas SET comanda_id = {comanda} WHERE uuid = {id}")
            .update()
            .await?;
        Ok(Ok(numero))
    })
    .await
}

/// "Mesa 4" ou "Mesa 4 Ana", no limite de 20 letras da comanda da cozinha.
pub fn identificacao(mesa: &str, pessoa: Option<&str>) -> String {
    let texto = match pessoa {
        Some(pessoa) => format!("Mesa {mesa} {pessoa}"),
        None => format!("Mesa {mesa}"),
    };
    texto.chars().take(20).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identificacao_cabe_na_comanda() {
        assert_eq!(identificacao("4", None), "Mesa 4");
        assert_eq!(identificacao("4", Some("Ana")), "Mesa 4 Ana");
        assert_eq!(identificacao("Varanda 12", Some("Maria Eduarda")).chars().count(), 20);
    }
}
