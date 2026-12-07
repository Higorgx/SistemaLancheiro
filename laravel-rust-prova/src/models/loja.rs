use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Loja {
    pub id: u64,
    pub public_id: String,
    pub nome: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
