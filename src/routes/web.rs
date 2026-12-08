use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{cadastro, lojas_ativas, painel, pdv, sessions, sync_eventos};
use crate::http::middleware::exigir_loja;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/cadastro", cadastro::create);
        route.post("/cadastro", cadastro::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/lojas", lojas_ativas::index);
        route.post("/lojas/ativa", lojas_ativas::store);

        route.middleware(exigir_loja).group(|route| {
            route.get("/", painel::index);
            route.get("/pdv", pdv::index);
            route.post("/sync/eventos", sync_eventos::store);
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
