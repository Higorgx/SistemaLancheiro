use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Limite do webhook do WhatsApp por loja: no modo QR Code tudo chega do serviço local, do mesmo IP,
/// e um limite por IP faria as lojas dividirem uma cota só (revisão da F11).
#[middleware]
pub async fn limitar_webhook_por_loja(
    Params(loja): Params<String>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    Throttle::per_minute(120)
        .bucket("webhook-whatsapp")
        .by(format!("loja:{loja}"))
        .handle(request, next)
        .await
}
