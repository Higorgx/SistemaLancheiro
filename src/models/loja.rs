use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// Loja da plataforma (tabela sem `tenant_id`; o `id` é o `tenant_id` das tabelas de loja).
#[model]
pub struct Loja {
    pub id: i64,
    #[default]
    pub public_id: Uuid,
    pub nome: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
