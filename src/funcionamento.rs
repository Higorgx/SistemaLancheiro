//! Horário de funcionamento e pausa de pedidos do cardápio (H120). O horário vale no fuso da loja
//! (o mesmo dos relatórios); a mesa, aberta pelo garçom, não passa por aqui.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};

/// Um período de um dia da semana (0 = domingo). `fecha` antes de `abre` passa da meia-noite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Horario {
    pub dia: u8,
    pub abre: String,
    pub fecha: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Funcionamento {
    pub aberto: bool,
    pub texto: String,
}

const DIAS: [&str; 7] = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];

fn minutos(hora: &str) -> u16 {
    let (h, m) = hora.split_once(':').unwrap_or(("0", "0"));
    h.parse::<u16>().unwrap_or(0) * 60 + m.parse::<u16>().unwrap_or(0)
}

/// Aberto ou fechado neste dia e minuto, com o texto para o cliente. Sem horário: sempre aberto.
pub fn aberto(horarios: &[Horario], dia: u8, minuto: u16) -> Funcionamento {
    if horarios.is_empty() {
        return Funcionamento {
            aberto: true,
            texto: "Aberto agora".to_string(),
        };
    }
    let ontem = (dia + 6) % 7;
    for horario in horarios {
        let (abre, fecha) = (minutos(&horario.abre), minutos(&horario.fecha));
        let vira = fecha <= abre;
        let hoje_aberto = horario.dia == dia && minuto >= abre && (vira || minuto < fecha);
        let de_ontem = vira && horario.dia == ontem && minuto < fecha;
        if hoje_aberto || de_ontem {
            return Funcionamento {
                aberto: true,
                texto: format!("Aberto até {}", horario.fecha),
            };
        }
    }
    let proximo = (0..8u8).find_map(|adiante| {
        let dia_que_abre = (dia + adiante) % 7;
        horarios
            .iter()
            .filter(|horario| horario.dia == dia_que_abre && (adiante > 0 || minutos(&horario.abre) > minuto))
            .min_by_key(|horario| minutos(&horario.abre))
            .map(|horario| (adiante, dia_que_abre, horario.abre.clone()))
    });
    let texto = match proximo {
        Some((0, _, abre)) => format!("Fechado. Abre hoje às {abre}"),
        Some((1, _, abre)) => format!("Fechado. Abre amanhã às {abre}"),
        Some((_, dia, abre)) => format!("Fechado. Abre {} às {abre}", DIAS[dia as usize]),
        None => "Fechado".to_string(),
    };
    Funcionamento { aberto: false, texto }
}

/// Situação da loja agora: a pausa vale antes de tudo; no modo manual (H180) vale o botão, no
/// automático, o horário.
pub async fn agora(tx: &mut AnyTransaction<'_>) -> laravel::Result<Funcionamento> {
    let linha = db::query!(
        tx,
        "SELECT horarios::text, abertura = 'manual', aberta_agora, extract(dow FROM agora)::int4,
                (extract(hour FROM agora) * 60 + extract(minute FROM agora))::int4,
                coalesce(pausado_ate > now(), false),
                CASE WHEN pausado_ate <> 'infinity'
                     THEN to_char(pausado_ate AT TIME ZONE 'America/Sao_Paulo', 'HH24:MI') END
         FROM configuracoes_loja, (SELECT now() AT TIME ZONE 'America/Sao_Paulo' AS agora) a"
    )
    .select_as::<(String, bool, bool, i32, i32, bool, Option<String>)>()
    .await?
    .into_iter()
    .next();
    let Some((horarios, manual, aberta_agora, dia, minuto, pausado, volta)) = linha else {
        return Ok(Funcionamento {
            aberto: true,
            texto: "Aberto agora".to_string(),
        });
    };
    if pausado {
        let texto = match volta {
            Some(hora) => format!("Pedidos pausados. Voltam às {hora}"),
            None => "Pedidos pausados".to_string(),
        };
        return Ok(Funcionamento { aberto: false, texto });
    }
    if manual {
        let texto = if aberta_agora { "Aberto agora" } else { "Fechado" };
        return Ok(Funcionamento {
            aberto: aberta_agora,
            texto: texto.to_string(),
        });
    }
    let horarios: Vec<Horario> = serde_json::from_str(&horarios)?;
    Ok(aberto(&horarios, dia as u8, minuto as u16))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(dia: u8, abre: &str, fecha: &str) -> Horario {
        Horario {
            dia,
            abre: abre.to_string(),
            fecha: fecha.to_string(),
        }
    }

    const ONZE_DA_NOITE: u16 = 23 * 60;
    const DIA_INTEIRO: u16 = 24 * 60;

    #[test]
    fn sem_horario_fica_sempre_aberto() {
        assert!(aberto(&[], 3, 300).aberto);
    }

    #[test]
    fn dentro_e_fora_do_horario_do_dia() {
        let semana = [h(2, "18:00", "23:00"), h(3, "18:00", "23:00")];
        assert_eq!(aberto(&semana, 2, 19 * 60).texto, "Aberto até 23:00");
        let antes = aberto(&semana, 2, 10 * 60);
        assert!(!antes.aberto);
        assert_eq!(antes.texto, "Fechado. Abre hoje às 18:00");
        assert_eq!(aberto(&semana, 2, ONZE_DA_NOITE).texto, "Fechado. Abre amanhã às 18:00");
        assert_eq!(
            aberto(&semana, 3, ONZE_DA_NOITE + 30).texto,
            "Fechado. Abre terça às 18:00"
        );
    }

    #[test]
    fn horario_que_passa_da_meia_noite() {
        let sexta = [h(5, "18:00", "02:00")];
        assert_eq!(aberto(&sexta, 5, ONZE_DA_NOITE).texto, "Aberto até 02:00");
        // Sábado de madrugada ainda é o expediente de sexta.
        assert!(aberto(&sexta, 6, 60).aberto);
        let depois = aberto(&sexta, 6, 3 * 60);
        assert!(!depois.aberto);
        assert_eq!(depois.texto, "Fechado. Abre sexta às 18:00");
        // Domingo de madrugada já não.
        assert!(!aberto(&sexta, 0, 60).aberto);
    }

    #[test]
    fn dia_inteiro_e_mesmo_dia_uma_semana_depois() {
        assert!(aberto(&[h(1, "00:00", "00:00")], 1, DIA_INTEIRO - 1).aberto);
        assert_eq!(
            aberto(&[h(1, "08:00", "12:00")], 1, 13 * 60).texto,
            "Fechado. Abre segunda às 08:00"
        );
    }
}
