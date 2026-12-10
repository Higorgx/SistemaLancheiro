use laravel::event::Event;
use laravel::str::Uuid;

/// Pedido confirmado, para a cozinha da própria loja (RF-02, RNF-14). Payload mínimo: o que a tela
/// precisa para buscar o pedido; os itens vêm da consulta, nunca do canal.
#[derive(Event)]
#[event(broadcast(private = "loja.{loja_id}.cozinha"))]
pub struct PedidoConfirmado {
    pub(crate) loja_id: i64,
    pub pedido_id: Uuid,
    pub numero: String,
}

impl PedidoConfirmado {
    pub fn new(loja_id: i64, pedido_id: Uuid, numero: impl Into<String>) -> Self {
        Self {
            loja_id,
            pedido_id,
            numero: numero.into(),
        }
    }
}

/// Mesa chamou o garçom ou pediu a conta pelo QR (H122), para a tela Mesas da própria loja.
#[derive(Event)]
#[event(broadcast(private = "loja.{loja_id}.mesas"))]
pub struct ChamadoDaMesa {
    pub(crate) loja_id: i64,
    pub mesa: String,
    pub tipo: String,
}
