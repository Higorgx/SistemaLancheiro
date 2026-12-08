use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{painel, pdv};

pub fn routes(route: &mut Router) {
    route.get("/", painel::index);
    route.get("/pdv", pdv::index);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
