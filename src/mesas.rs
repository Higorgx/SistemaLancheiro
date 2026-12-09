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
