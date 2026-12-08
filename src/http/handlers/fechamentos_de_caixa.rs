//! Fechar caixa (H39, RF-09 CA4 e CA5, RNF-08, UC-03): o operador informa o valor conferido de cada
//! forma; o sistema registra o valor dele e a diferença. Fecha só com a fila do aparelho vazia. O Pix
//! pela chave é forma própria (H102); o Pix não confirmado aparece destacado na tela, sem travar.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa, perfil_na_loja};
use crate::caixa::{conferir_fechamento, conferir_pix_chave, pix_no_caixa, registrado_no_caixa};
use crate::http::handlers::caixas;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;
use crate::vendas::reais;

#[laravel::input]
pub struct Fechamento {
    #[validate(min_value(0).message("O valor conferido não pode ser negativo."))]
    dinheiro_conferido_centavos: Option<i64>,
    #[validate(min_value(0).message("O valor conferido não pode ser negativo."))]
    cartao_conferido_centavos: Option<i64>,
    /// Pix pela chave visto no extrato do banco (H102 CA4).
    #[validate(min_value(0).message("O valor conferido não pode ser negativo."))]
    pix_chave_conferido_centavos: Option<i64>,
    /// Eventos ainda na fila do aparelho que pede o fechamento (arquitetura seção 8.5).
    #[validate(required, min_value(0))]
    pendentes: i64,
    #[validate(max_length(280).message("Use no máximo 280 caracteres."))]
    justificativa: Option<String>,
}

impl ValidatesRequest for Fechamento {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::CaixaOperar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(fechamento): Valid<Fechamento>,
) -> laravel::Result<Redirect> {
    if fechamento.pendentes > 0 {
        invalid!(pendentes => "Ainda há vendas a sincronizar neste aparelho. Espere a fila esvaziar para fechar.");
    }
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;
    let justificativa = fechamento
        .justificativa
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty())
        .map(str::to_string);
    let qualquer_caixa = perfil_na_loja(loja, usuario_id)
        .await?
        .is_some_and(|perfil| perfil.opera_qualquer_caixa());
    let fechado = em_loja(loja, async |tx| {
        let dono = db::query!(
            tx,
            "SELECT usuario_id FROM caixas WHERE id = {id} AND fechado_em IS NULL FOR UPDATE"
        )
        .scalar::<i64>()
        .await?;
        let Some(dono) = dono else { return Ok(None) };
        // Vendedor só fecha o caixa que abriu (H40).
        if dono != usuario_id && !qualquer_caixa {
            return Err(laravel::abort(403));
        }
        let registrado = registrado_no_caixa(tx, id).await?;
        let mut conferencias = match conferir_fechamento(
            registrado,
            fechamento.dinheiro_conferido_centavos,
            fechamento.cartao_conferido_centavos,
        ) {
            Ok(conferencias) => conferencias,
            Err(motivo) => return Ok(Some(Err(motivo))),
        };
        let pix = pix_no_caixa(tx, id).await?;
        match conferir_pix_chave(pix.registrado, fechamento.pix_chave_conferido_centavos, pix.teve_pix) {
            Ok(conferencia) => conferencias.extend(conferencia),
            Err(motivo) => return Ok(Some(Err(motivo))),
        }
        for conferencia in &conferencias {
            let (forma, registrado, conferido, diferenca) = (
                conferencia.forma,
                conferencia.registrado,
                conferencia.conferido,
                conferencia.diferenca,
            );
            db::query!(
                tx,
                "INSERT INTO conferencias_do_caixa
                     (tenant_id, caixa_id, forma, registrado_centavos, conferido_centavos, diferenca_centavos,
                      created_at, updated_at)
                 VALUES ({loja}, {id}, {forma}, {registrado}, {conferido}, {diferenca}, now(), now())"
            )
            .insert()
            .await?;
        }
        let mut documento = vec![format!("FECHAMENTO - caixa {id}")];
        for conferencia in &conferencias {
            documento.push(format!(
                "{}: registrado {}, conferido {}, diferença {}",
                conferencia.forma,
                reais(conferencia.registrado),
                reais(conferencia.conferido),
                reais(conferencia.diferenca)
            ));
        }
        crate::impressao::gerar_se_ativo(tx, loja, "fechamento", &documento.join("\n"), usuario_id).await?;
        db::query!(
            tx,
            "UPDATE caixas SET fechado_em = now(), fechado_por = {usuario_id}, justificativa = {justificativa},
                 updated_at = now()
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(Some(Ok(conferencias
            .iter()
            .map(|conferencia| conferencia.diferenca)
            .sum::<i64>())))
    })
    .await?;

    match fechado {
        None => laravel::abort!(404),
        Some(Err(motivo)) if motivo.contains("Pix") => invalid!(pix_chave_conferido_centavos => motivo),
        Some(Err(motivo)) if motivo.contains("cartão") => invalid!(cartao_conferido_centavos => motivo),
        Some(Err(motivo)) => invalid!(dinheiro_conferido_centavos => motivo),
        Some(Ok(diferenca)) => {
            let texto = match diferenca {
                0 => "Caixa fechado, sem diferença.".to_string(),
                d if d > 0 => format!("Caixa fechado. Sobraram {}.", crate::vendas::reais(d)),
                d => format!("Caixa fechado. Faltaram {}.", crate::vendas::reais(-d)),
            };
            inertia::flash("aviso", texto)?;
            Ok(redirect!(caixas::index))
        }
    }
}
