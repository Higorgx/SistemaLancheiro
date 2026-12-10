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

/// Horário da semana em linhas para o cliente, de segunda a domingo, juntando dias iguais seguidos:
/// "Terça a sexta: 18:00 às 23:00". Sem horário, nenhuma linha.
pub fn semana(horarios: &[Horario]) -> Vec<String> {
    let do_dia = |dia: u8| {
        let mut periodos: Vec<&Horario> = horarios.iter().filter(|horario| horario.dia == dia).collect();
        periodos.sort_by_key(|horario| minutos(&horario.abre));
        periodos
            .iter()
            .map(|horario| format!("{} às {}", horario.abre, horario.fecha))
            .collect::<Vec<_>>()
            .join(" e ")
    };
    // Segunda primeiro: é como a loja fala da semana.
    let dias: Vec<(u8, String)> = [1, 2, 3, 4, 5, 6, 0]
        .into_iter()
        .map(|dia| (dia, do_dia(dia)))
        .collect();
    let mut linhas = Vec::new();
    let mut inicio = 0;
    while inicio < dias.len() {
        let mut fim = inicio;
        while fim + 1 < dias.len() && dias[fim + 1].1 == dias[inicio].1 {
            fim += 1;
        }
        if !dias[inicio].1.is_empty() {
            let (primeiro, ultimo) = (DIAS[dias[inicio].0 as usize], DIAS[dias[fim].0 as usize]);
            let quando = match fim - inicio {
                0 => primeiro.to_string(),
                1 => format!("{primeiro} e {ultimo}"),
                _ => format!("{primeiro} a {ultimo}"),
            };
            let mut letras = quando.chars();
            let quando: String = letras
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(letras)
                .collect();
            linhas.push(format!("{quando}: {}", dias[inicio].1));
        }
        inicio = fim + 1;
    }
    linhas
}

/// Resposta automática do WhatsApp com a loja fechada ou pausada: quando abre, o convite para olhar o
/// cardápio (que não deixa pedir fechado) e o horário da semana. Aberta: nenhuma. Fechada, vale o
/// texto da loja, se houver, com `{quando}` trocado por quando abre ("hoje às 18:00").
pub async fn resposta_fechada(tx: &mut AnyTransaction<'_>, link: &str) -> laravel::Result<Option<String>> {
    let situacao = agora(tx).await?;
    if situacao.aberto {
        return Ok(None);
    }
    let personalizada = db::query!(
        tx,
        "SELECT whatsapp_resposta_fechada FROM configuracoes_loja WHERE whatsapp_resposta_fechada IS NOT NULL"
    )
    .scalar::<String>()
    .await?;
    // "Fechado. Abre hoje às 18:00" vira "Estamos fechados agora. Abrimos hoje às 18:00".
    let pausa = situacao.texto.strip_prefix("Pedidos pausados");
    let abre = situacao.texto.strip_prefix("Fechado. Abre ");
    let mut texto = match (pausa, personalizada) {
        (Some(resto), _) => {
            let volta = resto
                .strip_prefix(". Voltam às ")
                .map(|hora| format!(" e voltam às {hora}"))
                .unwrap_or_default();
            format!("Olá! Os pedidos estão pausados agora{volta}, mas você já pode olhar nosso cardápio: {link}")
        }
        // Texto da loja antes do link, como a resposta de loja aberta.
        (None, Some(propria)) => format!(
            "{} {link}",
            propria.replace("{quando}", abre.unwrap_or("em breve")).trim_end()
        ),
        (None, None) => {
            let quando = abre.map(|abre| format!(". Abrimos {abre}")).unwrap_or_default();
            format!("Olá! Estamos fechados agora{quando}, mas você já pode olhar nosso cardápio: {link}")
        }
    };
    let horarios = db::query!(
        tx,
        "SELECT horarios::text FROM configuracoes_loja WHERE abertura <> 'manual'"
    )
    .scalar::<String>()
    .await?;
    let linhas = match horarios {
        Some(horarios) => semana(&serde_json::from_str::<Vec<Horario>>(&horarios)?),
        None => Vec::new(),
    };
    if !linhas.is_empty() {
        texto.push_str(&format!("\n\nHorário de funcionamento:\n{}", linhas.join("\n")));
    }
    Ok(Some(texto))
}

/// Aberta para vender no balcão e abrir mesa: vale o botão (modo manual) ou o horário. A pausa só
/// segura os pedidos do cardápio.
pub async fn aberta_para_vender(tx: &mut AnyTransaction<'_>) -> laravel::Result<bool> {
    let linha = db::query!(
        tx,
        "SELECT horarios::text, abertura = 'manual', aberta_agora, extract(dow FROM agora)::int4,
                (extract(hour FROM agora) * 60 + extract(minute FROM agora))::int4
         FROM configuracoes_loja, (SELECT now() AT TIME ZONE 'America/Sao_Paulo' AS agora) a"
    )
    .select_as::<(String, bool, bool, i32, i32)>()
    .await?
    .into_iter()
    .next();
    let Some((horarios, manual, aberta_agora, dia, minuto)) = linha else {
        return Ok(true);
    };
    if manual {
        return Ok(aberta_agora);
    }
    let horarios: Vec<Horario> = serde_json::from_str(&horarios)?;
    Ok(aberto(&horarios, dia as u8, minuto as u16).aberto)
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
    fn semana_junta_dias_iguais_seguidos() {
        let semana_toda = [
            h(2, "18:00", "23:00"),
            h(3, "18:00", "23:00"),
            h(4, "18:00", "23:00"),
            h(5, "18:00", "23:00"),
            h(6, "11:00", "15:00"),
            h(6, "18:00", "01:00"),
            h(0, "18:00", "01:00"),
        ];
        assert_eq!(
            semana(&semana_toda),
            [
                "Terça a sexta: 18:00 às 23:00",
                "Sábado: 11:00 às 15:00 e 18:00 às 01:00",
                "Domingo: 18:00 às 01:00",
            ]
        );
        assert_eq!(
            semana(&[h(6, "18:00", "23:00"), h(0, "18:00", "23:00")]),
            ["Sábado e domingo: 18:00 às 23:00"]
        );
        assert!(semana(&[]).is_empty());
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
