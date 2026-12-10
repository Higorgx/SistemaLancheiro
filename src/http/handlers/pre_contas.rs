//! Pré-conta da mesa (C-010, RF-23 CA2): o que cada comanda consumiu, o pago e o que falta, impresso
//! no balcão quando o documento está ativo. Não é documento fiscal.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia;
use laravel::prelude::*;

use crate::acesso::{exigir, loja_ativa};
use crate::mesas::{exigir_modulo, identificacao};
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;
use crate::vendas::reais;

pub async fn store(usuario: Authenticated<User>, Params(mesa): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::VendasCriar).await?;
    let loja = loja_ativa()?;
    exigir_modulo(loja).await?;
    let usuario_id = usuario.id as i64;
    let gerada = em_loja(loja, async |tx| {
        let nome = db::query!(tx, "SELECT nome FROM mesas WHERE id = {mesa}")
            .scalar::<String>()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let comandas = db::query!(
            tx,
            "SELECT c.pessoa,
                    coalesce((SELECT string_agg(i.quantidade || 'x ' || i.nome, E'\\n' ORDER BY v.id, i.ordem)
                              FROM vendas v JOIN itens_da_venda i ON i.venda_id = v.id
                              WHERE v.comanda_id = c.id AND v.situacao IN ('pendente', 'paga')), '') AS itens,
                    coalesce((SELECT sum(v.total_centavos + v.taxa_servico_centavos) FROM vendas v
                              WHERE v.comanda_id = c.id AND v.situacao IN ('pendente', 'paga')), 0)::int8 AS total,
                    coalesce((SELECT sum(p.valor_centavos) FROM pagamentos p JOIN vendas v ON v.id = p.venda_id
                              WHERE v.comanda_id = c.id AND p.revertido_em IS NULL), 0)::int8 AS pago,
                    coalesce((SELECT sum(v.taxa_servico_centavos) FROM vendas v
                              WHERE v.comanda_id = c.id AND v.situacao IN ('pendente', 'paga')), 0)::int8 AS taxa
             FROM comandas c WHERE c.mesa_id = {mesa} AND c.fechada_em IS NULL
             ORDER BY c.pessoa IS NOT NULL, c.id"
        )
        .select_as::<(Option<String>, String, i64, i64, i64)>()
        .await?;
        if comandas.is_empty() {
            return Err(laravel::abort(404));
        }
        let mut linhas = vec![format!("PRÉ-CONTA - Mesa {nome}")];
        let (mut total, mut pago) = (0, 0);
        for (pessoa, itens, da_comanda, pago_da_comanda, taxa) in &comandas {
            linhas.push(format!("-- {}", identificacao(&nome, pessoa.as_deref())));
            if !itens.is_empty() {
                linhas.push(itens.clone());
            }
            if *taxa > 0 {
                linhas.push(format!("Taxa de serviço (opcional): {}", reais(*taxa)));
            }
            linhas.push(format!("Subtotal: {}", reais(*da_comanda)));
            total += da_comanda;
            pago += pago_da_comanda;
        }
        linhas.push(format!("Total: {}", reais(total)));
        linhas.push(format!("Pago: {}", reais(pago)));
        linhas.push(format!("Falta pagar: {}", reais(total - pago)));
        linhas.push("Não é documento fiscal.".to_string());
        crate::impressao::gerar_se_ativo(tx, loja, "pre_conta", &linhas.join("\n"), usuario_id).await
    })
    .await?;
    if gerada {
        inertia::flash("aviso", "Pré-conta enviada para a impressora.")?;
    } else {
        inertia::flash("aviso", "A pré-conta está desligada. Ligue em Impressoras.")?;
    }
    Ok(redirect!(crate::http::handlers::mesas::show, mesa))
}
