use laravel::db;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Modelo pronto escolhido no cadastro (RF-01 CA2). O conteúdo de cada um é a D-27 [A].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Modelo {
    SoDelivery,
    BalcaoMesas,
    HamburgueriaCompleta,
}

/// Módulos que a loja liga e desliga (H17 CA1).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json, laravel::validation::Validate,
)]
#[serde(deny_unknown_fields)]
pub struct Modulos {
    pub mesa: bool,
    pub whatsapp: bool,
    pub cardapio: bool,
    pub impressao: bool,
    pub pix: bool,
    pub link: bool,
    pub delivery: bool,
    pub fiscal: bool,
    pub perfis_personalizados: bool,
    pub cozinha_por_estacao: bool,
}

impl Modelo {
    /// Configuração inicial de cada modelo. Fiscal e perfis personalizados começam desligados em
    /// todos: o fiscal depende de provedor e contador; perfis próprios são escolha do proprietário.
    pub fn modulos(self) -> Modulos {
        let base = Modulos {
            impressao: true,
            pix: true,
            ..Modulos::default()
        };
        match self {
            Modelo::SoDelivery => Modulos {
                delivery: true,
                cardapio: true,
                whatsapp: true,
                ..base
            },
            Modelo::BalcaoMesas => Modulos { mesa: true, ..base },
            Modelo::HamburgueriaCompleta => Modulos {
                mesa: true,
                delivery: true,
                cardapio: true,
                whatsapp: true,
                link: true,
                cozinha_por_estacao: true,
                ..base
            },
        }
    }
}

/// Configuração geral da loja (uma linha por loja).
#[model(table = "configuracoes_loja")]
pub struct ConfiguracaoLoja {
    pub id: i64,
    pub tenant_id: i64,
    pub modelo: Modelo,
    pub modulos: Modulos,
    pub telefone: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
