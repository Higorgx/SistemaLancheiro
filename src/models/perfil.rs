use laravel::model::model;
use laravel::time::Timestamp;

/// Perfil de acesso de uma loja. `chave` marca os perfis padrão (proprietario, gerente, vendedor, contador).
#[model(table = "perfis")]
pub struct Perfil {
    pub id: i64,
    pub tenant_id: i64,
    pub nome: String,
    pub chave: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
