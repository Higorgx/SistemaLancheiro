//! Visão geral da plataforma (H157 CA1). O suporte vê as contagens, sem valores (pesquisa, seção 4).

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;
use crate::plataforma::{self, Papel, metricas};

pub async fn index(usuario: Authenticated<User>) -> laravel::Result<Page> {
    plataforma::exigir_administrador(usuario.id).await?;
    let papel = plataforma::papel(usuario.id).await?;
    let visao = metricas::visao_geral(papel != Some(Papel::Suporte)).await?;
    Ok(inertia::render(
        "Plataforma/VisaoGeral",
        props! { visao, dias_parada => metricas::DIAS_PARADA },
    ))
}
