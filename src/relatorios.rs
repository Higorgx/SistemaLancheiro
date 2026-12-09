//! Relatórios e financeiro por período (RF-20 CA4, RF-21): o período vem da query e, sem ele, é o
//! mês corrente no fuso da loja.

use laravel::db::{self, AnyTransaction};

/// Período mais longo de uma consulta, para a tela não crescer sem fim.
pub const DIAS_NO_PERIODO: i32 = 366;

#[laravel::query]
pub struct Periodo {
    pub de: Option<String>,
    pub ate: Option<String>,
}

/// Datas do período (`AAAA-MM-DD`): data inválida vira o padrão, "até" antes de "de" vira "de" e o
/// período não passa de [`DIAS_NO_PERIODO`].
pub async fn resolver(tx: &mut AnyTransaction<'_>, periodo: &Periodo) -> laravel::Result<(String, String)> {
    let valida = |texto: &Option<String>| {
        texto
            .clone()
            .filter(|texto| laravel::time::civil::Date::strptime("%Y-%m-%d", texto).is_ok())
    };
    let (de, ate) = (valida(&periodo.de), valida(&periodo.ate));
    Ok(db::query!(
        tx,
        "WITH hoje AS (SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date AS dia),
              inicio AS (SELECT coalesce({de}::date, date_trunc('month', hoje.dia)::date) AS dia FROM hoje)
         SELECT inicio.dia::text,
                least(greatest(coalesce({ate}::date, hoje.dia), inicio.dia), inicio.dia + {DIAS_NO_PERIODO})::text
         FROM hoje, inicio"
    )
    .select_as::<(String, String)>()
    .await?
    .remove(0))
}
