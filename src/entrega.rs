//! Delivery próprio (H67, H68, RF-05, RN-06): taxa pela regra ativa da loja, endereço completo e
//! status da entrega.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};

/// Status na ordem em que a entrega anda; retirada pula de "em preparo" para "retirado".
pub const STATUS: [&str; 5] = ["recebido", "em_preparo", "saiu_para_entrega", "entregue", "retirado"];

/// Próximo status de uma venda com entrega ou retirada; nenhum quando já terminou.
pub fn proximo_status(tipo: &str, atual: &str) -> Option<&'static str> {
    match (tipo, atual) {
        (_, "recebido") => Some("em_preparo"),
        ("entrega", "em_preparo") => Some("saiu_para_entrega"),
        ("entrega", "saiu_para_entrega") => Some("entregue"),
        ("retirada", "em_preparo") => Some("retirado"),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Endereco {
    pub nome: String,
    pub telefone: String,
    pub logradouro: String,
    pub numero: String,
    pub bairro: String,
    pub cidade: String,
    #[serde(default)]
    pub referencia: Option<String>,
}

impl Endereco {
    /// Campos que faltam para entregar (RF-05 CA1 e erro); referência é opcional (D-43).
    pub fn faltando(&self) -> Vec<&'static str> {
        [
            ("nome", &self.nome),
            ("telefone", &self.telefone),
            ("rua", &self.logradouro),
            ("número", &self.numero),
            ("bairro", &self.bairro),
            ("cidade", &self.cidade),
        ]
        .into_iter()
        .filter(|(_, valor)| valor.trim().is_empty())
        .map(|(campo, _)| campo)
        .collect()
    }
}

/// Distância em linha reta, em metros (fórmula de haversine; D-61).
pub fn distancia_em_metros(de: (f64, f64), ate: (f64, f64)) -> i64 {
    const RAIO_DA_TERRA: f64 = 6_371_000.0;
    let (lat1, lat2) = (de.0.to_radians(), ate.0.to_radians());
    let (dlat, dlon) = ((ate.0 - de.0).to_radians(), (ate.1 - de.1).to_radians());
    let a = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    (2.0 * RAIO_DA_TERRA * a.sqrt().asin()).round() as i64
}

/// Taxa pela primeira faixa que cobre a distância (faixas em ordem de `ate_metros`).
pub fn taxa_por_distancia(faixas: &[(i64, i64)], metros: i64) -> Option<i64> {
    faixas
        .iter()
        .filter(|(ate, _)| metros <= *ate)
        .min_by_key(|(ate, _)| *ate)
        .map(|(_, valor)| *valor)
}

/// Onde o cliente está: bairro (regra por bairro) e coordenadas (regra por distância).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Destino {
    #[serde(default)]
    pub bairro: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
}

#[derive(db::FromRow)]
struct Regra {
    regra_de_entrega: Option<String>,
    taxa_fixa_centavos: i32,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

/// Taxa da entrega pela regra ativa da loja da transação (H67 CA2, CA3). Erro é o motivo da recusa.
pub async fn taxa(tx: &mut AnyTransaction<'_>, destino: &Destino) -> laravel::Result<Result<i64, String>> {
    let regra = db::query!(
        tx,
        "SELECT regra_de_entrega, taxa_fixa_centavos, latitude::float8 AS latitude, longitude::float8 AS longitude
         FROM configuracoes_loja"
    )
    .select_as::<Regra>()
    .await?
    .into_iter()
    .next();
    let Some(regra) = regra else {
        return Ok(Err("Esta loja não faz entrega.".to_string()));
    };
    Ok(match regra.regra_de_entrega.as_deref() {
        Some("fixa") => Ok(i64::from(regra.taxa_fixa_centavos)),
        Some("bairro") => {
            let bairro = destino.bairro.as_deref().unwrap_or("").trim().to_string();
            db::query!(
                tx,
                "SELECT valor_centavos::int8 FROM taxas_por_bairro WHERE lower(btrim(bairro)) = lower({bairro})"
            )
            .scalar::<i64>()
            .await?
            .ok_or_else(|| format!("A loja não entrega no bairro {bairro}."))
        }
        Some("distancia") => {
            let (Some(lat), Some(lon), Some(loja_lat), Some(loja_lon)) =
                (destino.latitude, destino.longitude, regra.latitude, regra.longitude)
            else {
                return Ok(Err("Compartilhe a localização para calcular a taxa.".to_string()));
            };
            let faixas = db::query!(
                tx,
                "SELECT ate_metros::int8, valor_centavos::int8 FROM faixas_de_distancia ORDER BY ate_metros"
            )
            .select_as::<(i64, i64)>()
            .await?;
            let metros = distancia_em_metros((loja_lat, loja_lon), (lat, lon));
            taxa_por_distancia(&faixas, metros).ok_or_else(|| {
                format!(
                    "A {:.1} km, o endereço fica fora da área de entrega.",
                    metros as f64 / 1000.0
                )
            })
        }
        _ => Err("Esta loja não faz entrega.".to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distancia_entre_dois_pontos_conhecidos() {
        // Praça da Sé até a Avenida Paulista (MASP), São Paulo: cerca de 2,5 km em linha reta.
        let metros = distancia_em_metros((-23.550_520, -46.633_309), (-23.561_414, -46.655_881));
        assert!((2_500..2_700).contains(&metros), "{metros}");
        assert_eq!(distancia_em_metros((-23.5, -46.6), (-23.5, -46.6)), 0);
    }

    #[test]
    fn taxa_pela_menor_faixa_que_cobre_a_distancia() {
        let faixas = [(5_000, 900), (2_000, 500)];
        assert_eq!(taxa_por_distancia(&faixas, 1_999), Some(500));
        assert_eq!(taxa_por_distancia(&faixas, 2_000), Some(500));
        assert_eq!(taxa_por_distancia(&faixas, 2_001), Some(900));
        assert_eq!(taxa_por_distancia(&faixas, 5_001), None);
        assert_eq!(taxa_por_distancia(&[], 10), None);
    }

    #[test]
    fn endereco_incompleto_diz_o_que_falta() {
        let mut endereco = Endereco {
            nome: "Ana".into(),
            telefone: "11999990000".into(),
            logradouro: "Rua A".into(),
            numero: "10".into(),
            bairro: "Centro".into(),
            cidade: "São Paulo".into(),
            referencia: None,
        };
        assert!(endereco.faltando().is_empty());
        endereco.numero = " ".into();
        endereco.bairro = String::new();
        assert_eq!(endereco.faltando(), ["número", "bairro"]);
    }

    #[test]
    fn status_anda_conforme_o_tipo() {
        assert_eq!(proximo_status("entrega", "recebido"), Some("em_preparo"));
        assert_eq!(proximo_status("entrega", "em_preparo"), Some("saiu_para_entrega"));
        assert_eq!(proximo_status("entrega", "saiu_para_entrega"), Some("entregue"));
        assert_eq!(proximo_status("entrega", "entregue"), None);
        assert_eq!(proximo_status("retirada", "em_preparo"), Some("retirado"));
        assert_eq!(proximo_status("retirada", "retirado"), None);
    }
}
