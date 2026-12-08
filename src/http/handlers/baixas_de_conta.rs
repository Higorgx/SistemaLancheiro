//! Baixa de conta (H85, RF-20 CA2 e erro): registra o valor pago ou recebido e o saldo que resta.
//! Baixa acima do saldo, sem valor ou em conta quitada ou cancelada é recusada (D-91).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, loja_ativa};
use crate::financeiro::baixar;
use crate::http::handlers::contas;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;

#[laravel::input]
pub struct NovaBaixa {
    #[validate(required.message("Informe o valor da baixa."))]
    valor_centavos: i64,
    #[validate(required.message("Informe a data do pagamento."), date.message("Informe uma data válida."))]
    pago_em: Date,
}

impl ValidatesRequest for NovaBaixa {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::FinanceiroLancar).await
    }
}

pub async fn store(
    usuario: Authenticated<User>,
    Params(conta): Params<i64>,
    Valid(baixa): Valid<NovaBaixa>,
) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let (valor, pago_em, usuario_id) = (baixa.valor_centavos, baixa.pago_em.to_string(), usuario.id as i64);
    let resultado = em_loja(loja, async |tx| {
        let atual = db::query!(
            tx,
            "SELECT valor_centavos, pago_centavos, status FROM contas WHERE id = {conta} FOR UPDATE"
        )
        .select_as::<(i64, i64, String)>()
        .await?;
        let Some((total, pago, status)) = atual.into_iter().next() else {
            return Err(laravel::abort(404));
        };
        let nova = match baixar(total, pago, &status, valor) {
            Ok(nova) => nova,
            Err(motivo) => return Ok(Err(motivo)),
        };
        let (saldo, status) = (nova.saldo_restante, nova.status);
        db::query!(
            tx,
            "INSERT INTO baixas_de_conta (tenant_id, conta_id, valor_centavos, saldo_restante_centavos, pago_em,
                                          usuario_id, created_at, updated_at)
             VALUES ({loja}, {conta}, {valor}, {saldo}, {pago_em}::date, {usuario_id}, now(), now())"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "UPDATE contas SET pago_centavos = pago_centavos + {valor}, status = {status}, updated_at = now()
             WHERE id = {conta}"
        )
        .update()
        .await?;
        Ok(Ok(saldo))
    })
    .await?;
    let saldo = match resultado {
        Ok(saldo) => saldo,
        Err(motivo) => invalid!(valor_centavos => motivo),
    };
    let aviso = if saldo == 0 {
        "Baixa registrada. Conta quitada.".to_string()
    } else {
        format!("Baixa registrada. Restam R$ {},{:02}.", saldo / 100, saldo % 100)
    };
    inertia::flash("aviso", aviso)?;
    Ok(redirect!(contas::index))
}
