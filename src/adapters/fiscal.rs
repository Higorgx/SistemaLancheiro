//! Emissão fiscal (RF-14, arquitetura 11.1).

use std::collections::HashMap;
use std::sync::Mutex;

use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use super::{provedor_desconhecido, resumo};
use crate::config::services::Provedores;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemNota {
    pub descricao: String,
    pub quantidade: u32,
    pub valor_unitario_centavos: i64,
}

/// O que a venda manda emitir. `id` é a referência do sistema e torna a emissão idempotente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotaParaEmitir {
    pub id: Uuid,
    pub loja: i64,
    pub itens: Vec<ItemNota>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum EstadoFiscal {
    Autorizada,
    Cancelada,
    Rejeitada { motivo: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetornoFiscal {
    pub chave: String,
    pub protocolo: String,
    pub estado: EstadoFiscal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaixaInutilizada {
    pub serie: u32,
    pub inicio: u32,
    pub fim: u32,
    pub protocolo: String,
}

#[allow(async_fn_in_trait)]
pub trait ProvedorFiscal {
    async fn autorizar(&self, nota: &NotaParaEmitir) -> laravel::Result<RetornoFiscal>;
    async fn cancelar(&self, chave: &str, motivo: &str) -> laravel::Result<RetornoFiscal>;
    async fn inutilizar(&self, serie: u32, inicio: u32, fim: u32, motivo: &str) -> laravel::Result<FaixaInutilizada>;
    async fn consultar(&self, chave: &str) -> laravel::Result<RetornoFiscal>;
}

/// Provedor falso determinístico: a mesma nota gera sempre a mesma chave e o mesmo protocolo.
/// Guarda o estado em memória. Nota sem itens é rejeitada, para testar o caminho de rejeição.
#[derive(Default)]
pub struct FiscalFalso {
    notas: Mutex<HashMap<String, RetornoFiscal>>,
}

impl FiscalFalso {
    fn guardar(&self, retorno: RetornoFiscal) -> RetornoFiscal {
        let mut notas = self.notas.lock().unwrap_or_else(|envenenado| envenenado.into_inner());
        notas.insert(retorno.chave.clone(), retorno.clone());
        retorno
    }

    fn encontrar(&self, chave: &str) -> laravel::Result<RetornoFiscal> {
        let notas = self.notas.lock().unwrap_or_else(|envenenado| envenenado.into_inner());
        notas
            .get(chave)
            .cloned()
            .ok_or_else(|| laravel::Error::msg(format!("nota {chave} não encontrada no provedor fiscal")))
    }
}

/// Chave de 44 dígitos derivada do id da nota (formato da chave de acesso, sem valor fiscal).
fn chave_falsa(nota: &NotaParaEmitir) -> String {
    let hash = resumo(&["chave", &nota.id.to_string()]);
    hash.bytes().take(44).map(|byte| char::from(b'0' + byte % 10)).collect()
}

impl ProvedorFiscal for FiscalFalso {
    async fn autorizar(&self, nota: &NotaParaEmitir) -> laravel::Result<RetornoFiscal> {
        let chave = chave_falsa(nota);
        if let Ok(existente) = self.encontrar(&chave) {
            return Ok(existente);
        }
        let estado = if nota.itens.is_empty() {
            EstadoFiscal::Rejeitada {
                motivo: "Nota sem itens".into(),
            }
        } else {
            EstadoFiscal::Autorizada
        };
        Ok(self.guardar(RetornoFiscal {
            protocolo: resumo(&["autorizar", &chave])[..15].to_string(),
            chave,
            estado,
        }))
    }

    async fn cancelar(&self, chave: &str, motivo: &str) -> laravel::Result<RetornoFiscal> {
        let nota = self.encontrar(chave)?;
        match nota.estado {
            EstadoFiscal::Autorizada => Ok(self.guardar(RetornoFiscal {
                protocolo: resumo(&["cancelar", chave, motivo])[..15].to_string(),
                estado: EstadoFiscal::Cancelada,
                ..nota
            })),
            EstadoFiscal::Cancelada => Ok(nota),
            EstadoFiscal::Rejeitada { .. } => Err(laravel::Error::msg("nota rejeitada não pode ser cancelada")),
        }
    }

    async fn inutilizar(&self, serie: u32, inicio: u32, fim: u32, motivo: &str) -> laravel::Result<FaixaInutilizada> {
        if inicio == 0 || fim < inicio {
            return Err(laravel::Error::msg("faixa de numeração inválida"));
        }
        let faixa = format!("{serie}:{inicio}:{fim}");
        Ok(FaixaInutilizada {
            serie,
            inicio,
            fim,
            protocolo: resumo(&["inutilizar", &faixa, motivo])[..15].to_string(),
        })
    }

    async fn consultar(&self, chave: &str) -> laravel::Result<RetornoFiscal> {
        self.encontrar(chave)
    }
}

/// Provedor fiscal da configuração (`FISCAL_PROVEDOR`, padrão `falso`).
pub fn provedor_configurado(provedores: &Provedores) -> laravel::Result<FiscalFalso> {
    match provedores.fiscal.as_str() {
        "falso" => Ok(FiscalFalso::default()),
        outro => Err(provedor_desconhecido("fiscal", outro)),
    }
}
