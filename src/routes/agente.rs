use laravel::prelude::*;

use crate::http::handlers::agente::{documentos, pareamento, resultados};

pub fn routes(route: &mut Router) {
    route.get("/agente/documentos", documentos::index);
    route.post("/agente/documentos/{documento}/resultado", resultados::store);
    route.post("/agente/pareamento", pareamento::store);
}
