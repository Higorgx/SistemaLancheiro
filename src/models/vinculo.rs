use laravel::model::model;
use laravel::time::Timestamp;

/// Vínculo de um usuário com uma loja, com o perfil que ele tem nela.
#[model(table = "vinculos_loja_usuario")]
pub struct Vinculo {
    pub id: i64,
    pub tenant_id: i64,
    pub usuario_id: i64,
    pub perfil_id: i64,
    #[default]
    pub ativo: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
