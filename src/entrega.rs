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
    #[serde(default)]
    pub cep: Option<String>,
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

/// Faixa de distância com o deslocamento de ida, em minutos. O preparo não entra aqui: é somado
/// só na hora de estimar.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FaixaDeTempo {
    pub de_km: f64,
    pub ate_km: f64,
    pub minimo: i32,
    pub maximo: i32,
}

const fn faixa(de_km: f64, ate_km: f64, minimo: i32, maximo: i32) -> FaixaDeTempo {
    FaixaDeTempo {
        de_km,
        ate_km,
        minimo,
        maximo,
    }
}

/// Perfis prontos: a chave, o nome na tela e as faixas. "personalizado" é qualquer outra tabela.
pub const PERFIS_DE_TRANSITO: [(&str, &str, [FaixaDeTempo; 5]); 3] = [
    (
        "interior",
        "Interior / trânsito leve",
        [
            faixa(0.0, 2.0, 5, 8),
            faixa(2.0, 4.0, 8, 12),
            faixa(4.0, 6.0, 12, 16),
            faixa(6.0, 8.0, 16, 20),
            faixa(8.0, 10.0, 20, 26),
        ],
    ),
    (
        "media",
        "Cidade média / trânsito moderado",
        [
            faixa(0.0, 2.0, 6, 10),
            faixa(2.0, 4.0, 10, 15),
            faixa(4.0, 6.0, 15, 20),
            faixa(6.0, 8.0, 20, 25),
            faixa(8.0, 10.0, 25, 35),
        ],
    ),
    (
        "urbano",
        "Centro urbano / trânsito intenso",
        [
            faixa(0.0, 2.0, 10, 15),
            faixa(2.0, 4.0, 15, 22),
            faixa(4.0, 6.0, 22, 30),
            faixa(6.0, 8.0, 30, 40),
            faixa(8.0, 10.0, 40, 55),
        ],
    ),
];

/// Perfil que a tabela reproduz, ou "personalizado".
pub fn perfil_das_faixas(faixas: &[FaixaDeTempo]) -> &'static str {
    PERFIS_DE_TRANSITO
        .iter()
        .find(|(_, _, padrao)| padrao.as_slice() == faixas)
        .map_or("personalizado", |(chave, _, _)| chave)
}

/// Faixas sem buraco nem sobreposição: a primeira começa em 0 km e cada uma começa onde a anterior
/// termina; mínimo até o máximo.
pub fn conferir_faixas(faixas: &[FaixaDeTempo]) -> Result<(), String> {
    if faixas.is_empty() || faixas.len() > 10 {
        return Err("Use de 1 a 10 faixas.".to_string());
    }
    let mut inicio = 0.0;
    for (indice, faixa) in faixas.iter().enumerate() {
        let linha = indice + 1;
        if (faixa.de_km - inicio).abs() > 1e-9 {
            return Err(format!(
                "A faixa {linha} precisa começar em {} km, onde a anterior termina.",
                km(inicio)
            ));
        }
        if faixa.ate_km <= faixa.de_km || faixa.ate_km > 100.0 {
            return Err(format!(
                "A faixa {linha} precisa terminar depois de {} km e até 100 km.",
                km(faixa.de_km)
            ));
        }
        if faixa.minimo < 1 || faixa.maximo > 180 || faixa.minimo > faixa.maximo {
            return Err(format!(
                "Na faixa {linha}, use de 1 a 180 minutos, com o mínimo até o máximo."
            ));
        }
        inicio = faixa.ate_km;
    }
    Ok(())
}

fn km(valor: f64) -> String {
    format!("{valor}").replace('.', ",")
}

/// Deslocamento de ida (mínimo, máximo) até `km`. Sem distância conhecida, a faixa do meio. Além da
/// última faixa: `None` quando a loja bloqueia, ou a última mais `por_km_extra` por km começado.
pub fn deslocamento(
    faixas: &[FaixaDeTempo],
    km: Option<f64>,
    bloquear_alem: bool,
    por_km_extra: i32,
) -> Option<(i32, i32)> {
    let ultima = faixas.last()?;
    let Some(km) = km else {
        let meio = faixas[faixas.len() / 2];
        return Some((meio.minimo, meio.maximo));
    };
    if let Some(faixa) = faixas.iter().find(|faixa| km <= faixa.ate_km) {
        return Some((faixa.minimo, faixa.maximo));
    }
    if bloquear_alem {
        return None;
    }
    let extra = (km - ultima.ate_km).ceil() as i32 * por_km_extra;
    Some((ultima.minimo + extra, ultima.maximo + extra))
}

#[derive(db::FromRow)]
struct TempoDaLoja {
    preparo_padrao: i32,
    preparo_medido: Option<f64>,
    faixas: String,
    alem_do_raio: String,
    minutos_por_km_extra: i32,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

/// Preparo médio dos pedidos prontos nos últimos 30 dias (pelo menos 10); antes disso, o preparo
/// informado pela loja.
pub async fn preparo_medio(tx: &mut AnyTransaction<'_>) -> laravel::Result<i32> {
    Ok(ler_tempo(tx).await?.map_or(18, |tempo| preparo(&tempo)))
}

fn preparo(tempo: &TempoDaLoja) -> i32 {
    tempo
        .preparo_medido
        .map_or(tempo.preparo_padrao, |minutos| (minutos.round() as i32).clamp(1, 120))
}

async fn ler_tempo(tx: &mut AnyTransaction<'_>) -> laravel::Result<Option<TempoDaLoja>> {
    Ok(db::query!(
        tx,
        "SELECT c.tempo_estimado_minutos AS preparo_padrao,
                (SELECT avg(extract(epoch FROM v.pronta_em - v.criada_no_aparelho_em) / 60)::float8
                 FROM vendas v
                 WHERE v.pronta_em IS NOT NULL AND v.criada_no_aparelho_em >= now() - interval '30 days'
                   AND v.pronta_em > v.criada_no_aparelho_em
                 HAVING count(*) >= 10) AS preparo_medido,
                c.tempos_de_deslocamento::text AS faixas, c.alem_do_raio, c.minutos_por_km_extra,
                c.latitude::float8 AS latitude, c.longitude::float8 AS longitude
         FROM configuracoes_loja c"
    )
    .select_as::<TempoDaLoja>()
    .await?
    .into_iter()
    .next())
}

/// Tempo total (mínimo, máximo) que o cliente vê: preparo médio mais o deslocamento até o destino.
/// Retirada é só o preparo. Erro é o motivo de recusa (fora da área, quando a loja bloqueia).
pub async fn estimativa(
    tx: &mut AnyTransaction<'_>,
    tipo: &str,
    destino: Option<(f64, f64)>,
) -> laravel::Result<Result<(i32, i32), String>> {
    let Some(tempo) = ler_tempo(tx).await? else {
        return Ok(Ok((18, 18)));
    };
    let preparo = preparo(&tempo);
    if tipo != "entrega" {
        return Ok(Ok((preparo, preparo)));
    }
    let faixas: Vec<FaixaDeTempo> = serde_json::from_str(&tempo.faixas)?;
    let km = match (destino, tempo.latitude, tempo.longitude) {
        (Some(destino), Some(lat), Some(lon)) => Some(distancia_em_metros((lat, lon), destino) as f64 / 1000.0),
        _ => None,
    };
    Ok(
        match deslocamento(
            &faixas,
            km,
            tempo.alem_do_raio == "bloquear",
            tempo.minutos_por_km_extra,
        ) {
            Some((minimo, maximo)) => Ok((preparo + minimo, preparo + maximo)),
            None => Err(format!(
                "A {} km, o endereço fica fora da área de entrega.",
                km.map_or_else(String::new, |km| format!("{km:.1}").replace('.', ","))
            )),
        },
    )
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
            cep: None,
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

    #[test]
    fn perfis_prontos_passam_na_conferencia() {
        for (chave, _, faixas) in PERFIS_DE_TRANSITO {
            assert_eq!(conferir_faixas(&faixas), Ok(()));
            assert_eq!(perfil_das_faixas(&faixas), chave);
        }
        let mut mexida = PERFIS_DE_TRANSITO[1].2;
        mexida[0].maximo = 11;
        assert_eq!(perfil_das_faixas(&mexida), "personalizado");
    }

    #[test]
    fn faixas_sem_buraco_nem_sobreposicao() {
        let buraco = [faixa(0.0, 2.0, 5, 8), faixa(3.0, 4.0, 8, 12)];
        assert!(conferir_faixas(&buraco).unwrap_err().contains("começar em 2 km"));
        let invertida = [faixa(0.0, 2.0, 5, 8), faixa(2.0, 2.0, 8, 12)];
        assert!(conferir_faixas(&invertida).is_err());
        let minutos = [faixa(0.0, 2.0, 9, 8)];
        assert!(conferir_faixas(&minutos).is_err());
        assert!(conferir_faixas(&[]).is_err());
        assert!(conferir_faixas(&[faixa(1.0, 2.0, 5, 8)]).is_err());
    }

    #[test]
    fn deslocamento_pela_faixa_e_alem_do_raio() {
        let faixas = PERFIS_DE_TRANSITO[1].2;
        assert_eq!(deslocamento(&faixas, Some(0.0), false, 3), Some((6, 10)));
        assert_eq!(deslocamento(&faixas, Some(2.0), false, 3), Some((6, 10)));
        assert_eq!(deslocamento(&faixas, Some(2.1), false, 3), Some((10, 15)));
        assert_eq!(deslocamento(&faixas, Some(10.0), false, 3), Some((25, 35)));
        // 11,2 km: dois km começados além dos 10.
        assert_eq!(deslocamento(&faixas, Some(11.2), false, 3), Some((31, 41)));
        assert_eq!(deslocamento(&faixas, Some(11.2), true, 3), None);
        // Sem a distância, a faixa do meio.
        assert_eq!(deslocamento(&faixas, None, true, 3), Some((15, 20)));
    }
}
