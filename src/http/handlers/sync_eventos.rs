use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::acesso::loja_ativa;
use crate::models::User;
use crate::sincronizacao::{self, LoteDeEventos, ResultadoDoEvento};

pub async fn store(
    usuario: Authenticated<User>,
    Valid(lote): Valid<LoteDeEventos>,
) -> laravel::Result<Json<Vec<ResultadoDoEvento>>> {
    let resultados = sincronizacao::receber(loja_ativa()?, usuario.id as i64, lote.eventos).await?;

    Ok(Json(resultados))
}
