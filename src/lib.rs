pub mod acesso;
pub mod adapters;
mod app;
pub mod autorizacao;
pub mod caixa;
pub mod catalogo;
pub mod config;
mod console;
pub mod convites;
pub mod email;
pub mod events;
pub mod http;
pub mod impressao;
pub mod listeners;
pub mod lojas;
pub mod models;
pub mod pagamentos;
pub mod permissoes;
pub mod pix;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod segundo_fator;
pub mod sincronizacao;
pub mod tenant;
pub mod testing;
pub mod vendas;

pub use app::{configure, create};
