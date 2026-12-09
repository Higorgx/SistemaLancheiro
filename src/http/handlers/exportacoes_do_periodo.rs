//! Exportação em CSV para o contador (H90, RF-21 CA4): vendas, fechamentos de caixa e contas do
//! período. Separador `;` e vírgula decimal, como o Excel em português abre sem configurar. Quem
//! não vê todas as vendas exporta só as próprias, como no relatório.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use serde_json::Value;

use crate::acesso::{exigir, loja_ativa, perfil_na_loja};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::relatorios::{Periodo, resolver};
use crate::tenant::em_loja;

pub async fn show(
    usuario: Authenticated<User>,
    Params(tipo): Params<String>,
    Query(periodo): Query<Periodo>,
) -> laravel::Result<Download> {
    exigir(usuario.id, Permissao::RelatoriosExportar).await?;
    if tipo == "contas" {
        exigir(usuario.id, Permissao::FinanceiroVer).await?;
    }
    let cabecalho: &[&str] = match tipo.as_str() {
        "vendas" => &["numero", "data", "canal", "situacao", "total"],
        "caixa" => &[
            "caixa",
            "aparelho",
            "operador",
            "aberto_em",
            "fechado_em",
            "forma",
            "registrado",
            "conferido",
            "diferenca",
        ],
        "contas" => &["conta", "tipo", "origem", "parcela", "vencimento", "valor", "status"],
        _ => laravel::abort!(404),
    };
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let todas = perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.permissoes().contains(&Permissao::VendasVerTodas));
    let so_de = (!todas).then_some(usuario_id);
    let (de, ate, linhas) = em_loja(loja, async |tx| {
        let (de, ate) = resolver(tx, &periodo).await?;
        let linhas = match tipo.as_str() {
            "vendas" => {
                db::query!(
                    tx,
                    "SELECT json_build_array(numero,
                            to_char(criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo', 'YYYY-MM-DD HH24:MI'),
                            canal, situacao, total_centavos)
                 FROM vendas
                 WHERE (criada_no_aparelho_em AT TIME ZONE 'America/Sao_Paulo')::date BETWEEN {de}::date AND {ate}::date
                   AND ({so_de}::bigint IS NULL OR usuario_id = {so_de})
                 ORDER BY criada_no_aparelho_em, id"
                )
                .select_as::<(Value,)>()
                .await?
            }
            "caixa" => {
                db::query!(
                    tx,
                    "SELECT json_build_array(c.id, c.aparelho, u.name,
                            to_char(c.aberto_em AT TIME ZONE 'America/Sao_Paulo', 'YYYY-MM-DD HH24:MI'),
                            to_char(c.fechado_em AT TIME ZONE 'America/Sao_Paulo', 'YYYY-MM-DD HH24:MI'),
                            f.forma, f.registrado_centavos, f.conferido_centavos, f.diferenca_centavos)
                 FROM caixas c JOIN users u ON u.id = c.usuario_id
                 JOIN conferencias_do_caixa f ON f.caixa_id = c.id
                 WHERE c.fechado_em IS NOT NULL
                   AND (c.fechado_em AT TIME ZONE 'America/Sao_Paulo')::date BETWEEN {de}::date AND {ate}::date
                   AND ({so_de}::bigint IS NULL OR c.usuario_id = {so_de})
                 ORDER BY c.fechado_em, c.id, f.forma"
                )
                .select_as::<(Value,)>()
                .await?
            }
            _ => {
                db::query!(
                    tx,
                    "SELECT json_build_array(id, tipo, origem, parcela || '/' || parcelas, vencimento::text,
                            valor_centavos, status)
                 FROM contas WHERE vencimento BETWEEN {de}::date AND {ate}::date
                 ORDER BY vencimento, id"
                )
                .select_as::<(Value,)>()
                .await?
            }
        };
        Ok((de, ate, linhas))
    })
    .await?;
    // As colunas em centavos saem em reais.
    let em_reais: &[usize] = match tipo.as_str() {
        "vendas" => &[4],
        "caixa" => &[6, 7, 8],
        _ => &[5],
    };
    let mut csv = String::from("\u{feff}");
    csv.push_str(&cabecalho.join(";"));
    csv.push_str("\r\n");
    for (linha,) in linhas {
        let campos: Vec<String> = linha
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(coluna, valor)| match valor {
                Value::Number(numero) if em_reais.contains(&coluna) => reais(numero.as_i64().unwrap_or(0)),
                Value::String(texto) => campo(texto),
                Value::Null => String::new(),
                outro => outro.to_string(),
            })
            .collect();
        csv.push_str(&campos.join(";"));
        csv.push_str("\r\n");
    }
    Ok(Download::new(format!("{tipo}-{de}-a-{ate}.csv"), csv))
}

fn reais(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "" };
    format!("{sinal}{},{:02}", centavos.abs() / 100, centavos.abs() % 100)
}

/// Aspas só quando o texto tem separador, aspas ou quebra de linha (RFC 4180). Texto que começa
/// como fórmula ganha um apóstrofo para a planilha não executar (injeção de CSV).
fn campo(texto: &str) -> String {
    let texto = if texto.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{texto}")
    } else {
        texto.to_string()
    };
    if texto.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", texto.replace('"', "\"\""))
    } else {
        texto
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formata_reais_e_escapa_campos() {
        assert_eq!(reais(1234), "12,34");
        assert_eq!(reais(-5), "-0,05");
        assert_eq!(campo("Pão; queijo"), "\"Pão; queijo\"");
        assert_eq!(campo("diz \"oi\""), "\"diz \"\"oi\"\"\"");
        assert_eq!(campo("=HYPERLINK(1)"), "'=HYPERLINK(1)");
        assert_eq!(campo("\t=1+1"), "'\t=1+1");
        assert_eq!(campo("Aluguel"), "Aluguel");
    }
}
