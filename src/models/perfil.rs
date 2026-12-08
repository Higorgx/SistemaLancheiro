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

/// Os quatro perfis de fábrica de toda loja: (chave, nome). A chave decide as permissões.
pub const PERFIS_PADRAO: [(&str, &str); 4] = [
    ("proprietario", "Proprietário"),
    ("gerente", "Gerente"),
    ("vendedor", "Vendedor"),
    ("contador", "Contador"),
];
