//! Rotas do agente de impressão. Ficam fora do grupo web: sem sessão nem CSRF, autenticadas
//! pelo token do agente no cabeçalho `Authorization: Bearer`.

pub mod documentos;
pub mod pareamento;
pub mod resultados;
