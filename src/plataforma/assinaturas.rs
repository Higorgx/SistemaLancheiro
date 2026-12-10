//! Assinatura da loja na plataforma (H153, D-108): teste grátis, troca de plano pelo provedor de
//! cobrança e webhook. O estado sai das cobranças guardadas, não do último evento, porque o
//! provedor não garante a ordem da entrega.

use laravel::db::{self, AnyTransaction};
use serde_json::{Value, json};

use super::auditar;
use crate::adapters::cobranca::{PedidoDeAssinatura, ProvedorDeCobranca, provedor_configurado};
use crate::config::services::Provedores;
use crate::tenant::na_plataforma;

/// Loja nova começa em teste no plano marcado como do teste (H153 CA1), na transação da criação.
pub async fn iniciar_teste(tx: &mut AnyTransaction<'_>, loja: i64) -> laravel::Result<()> {
    db::query!(
        tx,
        "INSERT INTO assinaturas (loja_id, plano_id, teste_ate)
         SELECT {loja}, id, now() + make_interval(days => dias_de_teste) FROM planos WHERE do_teste
         ON CONFLICT (loja_id) DO NOTHING"
    )
    .statement()
    .await?;
    Ok(())
}

#[derive(db::FromRow)]
struct ParaTrocar {
    plano: String,
    preco_centavos: i64,
    aberto: bool,
    id_externo: Option<String>,
    plano_atual: Option<i64>,
    loja: String,
    email_do_dono: Option<String>,
}

/// Troca o plano da loja passando pelo provedor de cobrança (H153 CA2): cria a assinatura no
/// provedor na primeira vez e muda o valor nas outras. Plano fechado para lojas novas só vale para
/// quem já está nele.
pub async fn trocar_plano(autor: u64, loja: i64, plano: i64, motivo: &str) -> laravel::Result<Result<(), String>> {
    let dados = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT p.nome AS plano, p.preco_centavos::bigint, p.ativo AS aberto, a.id_externo,
                    a.plano_id AS plano_atual, l.nome AS loja,
                    (SELECT u.email FROM vinculos_loja_usuario v
                     JOIN perfis pe ON pe.id = v.perfil_id JOIN users u ON u.id = v.usuario_id
                     WHERE v.tenant_id = l.id AND v.ativo AND pe.chave = 'proprietario' AND NOT u.tecnico
                     ORDER BY v.id LIMIT 1) AS email_do_dono
             FROM lojas l
             JOIN planos p ON p.id = {plano}
             LEFT JOIN assinaturas a ON a.loja_id = l.id
             WHERE l.id = {loja}"
        )
        .select_as::<ParaTrocar>()
        .await
    })
    .await?
    .pop()
    .ok_or_else(|| laravel::abort(404))?;
    if !dados.aberto && dados.plano_atual != Some(plano) {
        return Ok(Err("Este plano está fechado para lojas novas.".to_string()));
    }

    let provedor = provedor_configurado(laravel::config().section::<Provedores>())?;
    let id_externo = match &dados.id_externo {
        Some(id) => {
            provedor.mudar_plano(id, &dados.plano, dados.preco_centavos).await?;
            id.clone()
        }
        None => {
            let pedido = PedidoDeAssinatura {
                loja_id: loja,
                nome_da_loja: dados.loja.clone(),
                email_do_dono: dados.email_do_dono.clone().unwrap_or_default(),
                plano: dados.plano.clone(),
                valor_centavos: dados.preco_centavos,
            };
            provedor.assinar(&pedido).await?
        }
    };

    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO assinaturas (loja_id, plano_id, id_externo) VALUES ({loja}, {plano}, {id_externo})
             ON CONFLICT (loja_id) DO UPDATE SET plano_id = {plano}, id_externo = {id_externo}, updated_at = now()"
        )
        .statement()
        .await?;
        let detalhes = json!({ "de": dados.plano_atual, "para": plano, "plano": dados.plano });
        auditar(tx, autor, "plano_trocar", Some(loja), motivo, detalhes).await
    })
    .await?;
    Ok(Ok(()))
}

/// Recalcula o estado pelas cobranças guardadas. Com cobrança vencida ou estornada, fica em atraso
/// desde o vencimento mais antigo (restrita e suspensa continuam até o pagamento); sem nenhuma,
/// e com alguma paga, fica ativa na hora (H154 CA2). O próximo vencimento é o da cobrança pendente
/// mais antiga ou, sem ela, um mês depois da última paga.
pub async fn recalcular(tx: &mut AnyTransaction<'_>, loja: i64) -> laravel::Result<()> {
    db::query!(
        tx,
        "UPDATE assinaturas a SET
             em_atraso_desde = CASE WHEN d.desde IS NOT NULL THEN d.desde
                                    WHEN d.pagas > 0 THEN NULL
                                    ELSE a.em_atraso_desde END,
             estado = CASE
                 WHEN a.suspensa_manualmente THEN a.estado
                 WHEN d.desde IS NULL THEN CASE WHEN d.pagas > 0 THEN 'ativa' ELSE a.estado END
                 WHEN a.estado IN ('restrita', 'suspensa') THEN a.estado
                 ELSE 'em_atraso' END,
             vencimento = coalesce(d.pendente, d.depois_da_paga, a.vencimento),
             updated_at = now()
         FROM (SELECT min(c.vencimento) FILTER (WHERE c.estado IN ('vencida', 'estornada')
                          AND c.vencimento > coalesce(x.atraso_perdoado_ate, '-infinity'::date)) AS desde,
                      count(*) FILTER (WHERE c.estado = 'paga') AS pagas,
                      min(c.vencimento) FILTER (WHERE c.estado = 'pendente') AS pendente,
                      (max(c.vencimento) FILTER (WHERE c.estado = 'paga') + interval '1 month')::date AS depois_da_paga
               FROM assinaturas x JOIN cobrancas_da_assinatura c ON c.loja_id = x.loja_id
               WHERE x.loja_id = {loja}) d
         WHERE a.loja_id = {loja} AND a.estado <> 'cancelada'"
    )
    .statement()
    .await?;
    Ok(())
}

/// Webhook de cobrança já conferido pelo token (H153 CA3). O evento fica guardado pelo id;
/// repetido, não faz nada. A cobrança é consultada no provedor antes de mudar a assinatura:
/// webhook forjado com token vazado ainda não reativa ninguém. Falha no tratamento fica anotada no
/// evento e não volta erro ao provedor, que pausaria a fila inteira.
pub async fn receber_evento(corpo: Value) -> laravel::Result<()> {
    let id = corpo["id"].as_str().unwrap_or_default().to_string();
    let tipo = corpo["event"].as_str().unwrap_or_default().to_string();
    if id.is_empty() || tipo.is_empty() {
        return Err(laravel::abort(400));
    }
    let texto = corpo.to_string();
    let novo = na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO eventos_de_cobranca (id_evento, tipo, corpo) VALUES ({id}, {tipo}, {texto}::jsonb)
             ON CONFLICT (id_evento) DO NOTHING RETURNING id_evento"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    if novo.is_none() || !tipo.starts_with("PAYMENT_") {
        return Ok(());
    }
    if let Err(erro) = aplicar_cobranca(corpo["payment"]["id"].as_str().unwrap_or_default()).await {
        let erro = erro.to_string();
        na_plataforma(async |tx| {
            db::query!(
                tx,
                "UPDATE eventos_de_cobranca SET erro = {erro} WHERE id_evento = {id}"
            )
            .statement()
            .await
        })
        .await?;
    }
    Ok(())
}

async fn aplicar_cobranca(id: &str) -> laravel::Result<()> {
    let provedor = provedor_configurado(laravel::config().section::<Provedores>())?;
    let cobranca = provedor
        .consultar_cobranca(id)
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("cobrança {id} não existe no provedor")))?;
    let (valor, estado) = (cobranca.valor_centavos, cobranca.estado.chave());
    let (externo, assinatura, vencimento) = (&cobranca.id, &cobranca.assinatura, &cobranca.vencimento);
    na_plataforma(async |tx| {
        let loja = db::query!(tx, "SELECT loja_id FROM assinaturas WHERE id_externo = {assinatura}")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("assinatura {assinatura} sem loja")))?;
        db::query!(
            tx,
            "INSERT INTO cobrancas_da_assinatura (loja_id, id_externo, valor_centavos, vencimento, estado, pago_em)
             VALUES ({loja}, {externo}, {valor}, {vencimento}::date, {estado}, CASE WHEN {estado} = 'paga' THEN now() END)
             ON CONFLICT (id_externo) DO UPDATE SET
                 valor_centavos = EXCLUDED.valor_centavos, vencimento = EXCLUDED.vencimento,
                 estado = EXCLUDED.estado,
                 pago_em = CASE WHEN EXCLUDED.estado = 'paga'
                                THEN coalesce(cobrancas_da_assinatura.pago_em, now()) END,
                 updated_at = now()
             WHERE NOT cobrancas_da_assinatura.manual"
        )
        .statement()
        .await?;
        recalcular(tx, loja).await
    })
    .await
}

/// Régua da inadimplência (H154, D-110), em dias desde o vencimento mais antigo sem pagamento. Os
/// prazos ficam só aqui; a tela de assinatura e a faixa da loja usam os mesmos números.
pub const DIAS_ATE_RESTRITA: i64 = 7;
pub const DIAS_ATE_SUSPENSA: i64 = 14;
pub const DIAS_ATE_CANCELADA: i64 = 60;

const REGUA: [&str; 4] = ["em_atraso", "restrita", "suspensa", "cancelada"];

/// Estado pela régua. Só anda para a frente: suspensão manual ou estado mais grave continua.
pub fn pela_regua(estado: &str, dias_em_atraso: i64) -> &'static str {
    let pelos_dias = match dias_em_atraso {
        dias if dias >= DIAS_ATE_CANCELADA => 3,
        dias if dias >= DIAS_ATE_SUSPENSA => 2,
        dias if dias >= DIAS_ATE_RESTRITA => 1,
        _ => 0,
    };
    let atual = REGUA.iter().position(|passo| *passo == estado).unwrap_or(0);
    REGUA[atual.max(pelos_dias)]
}

/// Aplica a régua em todas as lojas, às 4 h de São Paulo (suspensão só na troca do dia, H154 CA1).
/// Teste vencido sem pagamento vira restrita na hora: conta como se a tolerância já tivesse passado.
pub async fn aplicar_regua() -> laravel::Result<usize> {
    let atrasadas = na_plataforma(async |tx| {
        db::query!(
            tx,
            "UPDATE assinaturas SET estado = 'em_atraso', updated_at = now(),
                 em_atraso_desde = (teste_ate AT TIME ZONE 'America/Sao_Paulo')::date - {DIAS_ATE_RESTRITA}::int
             WHERE estado = 'teste' AND teste_ate < now()"
        )
        .statement()
        .await?;
        db::query!(
            tx,
            "SELECT loja_id, estado::text,
                    ((now() AT TIME ZONE 'America/Sao_Paulo')::date - em_atraso_desde)::bigint AS dias
             FROM assinaturas
             WHERE estado IN ('em_atraso', 'restrita', 'suspensa') AND em_atraso_desde IS NOT NULL"
        )
        .select_as::<(i64, String, i64)>()
        .await
    })
    .await?;
    let mut mudadas = 0;
    for (loja, estado, dias) in atrasadas {
        let novo = pela_regua(&estado, dias);
        if novo == estado {
            continue;
        }
        na_plataforma(async |tx| {
            db::query!(
                tx,
                "UPDATE assinaturas SET estado = {novo}, updated_at = now()
                 WHERE loja_id = {loja} AND estado = {estado} AND NOT suspensa_manualmente"
            )
            .statement()
            .await
        })
        .await?;
        mudadas += 1;
    }
    Ok(mudadas)
}

/// O que a loja vê da própria assinatura: a faixa do topo e o que fica travado.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Situacao {
    pub estado: String,
    pub faixa: Option<String>,
}

impl Situacao {
    /// Restrita: a retaguarda só lê; PDV, cozinha, mesa e cardápio continuam vendendo.
    pub fn somente_leitura(&self) -> bool {
        self.estado == "restrita"
    }

    /// Suspensa ou cancelada: só a assinatura e a exportação de dados abrem.
    pub fn fora_do_ar(&self) -> bool {
        matches!(self.estado.as_str(), "suspensa" | "cancelada")
    }
}

pub async fn situacao(loja: i64) -> laravel::Result<Option<Situacao>> {
    let linha = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT estado::text,
                    greatest(0, ceil(extract(epoch FROM teste_ate - now()) / 86400))::bigint AS faltam,
                    to_char(em_atraso_desde, 'DD/MM') AS desde,
                    ((now() AT TIME ZONE 'America/Sao_Paulo')::date - em_atraso_desde)::bigint AS dias
             FROM assinaturas WHERE loja_id = {loja}"
        )
        .select_as::<(String, Option<i64>, Option<String>, Option<i64>)>()
        .await
    })
    .await?
    .pop();
    Ok(linha.map(|(estado, faltam, desde, dias)| {
        let faixa = faixa(
            &estado,
            faltam.unwrap_or(0),
            desde.as_deref().unwrap_or(""),
            dias.unwrap_or(0),
        );
        Situacao { estado, faixa }
    }))
}

fn faixa(estado: &str, faltam: i64, desde: &str, dias: i64) -> Option<String> {
    let prazo = |ate: i64| match (ate - dias).max(1) {
        1 => "1 dia".to_string(),
        n => format!("{n} dias"),
    };
    Some(match estado {
        "teste" if faltam <= 1 => "Teste grátis: termina hoje. Escolha um plano para continuar.".to_string(),
        "teste" => format!("Teste grátis: faltam {faltam} dias."),
        "em_atraso" => format!(
            "Mensalidade vencida em {desde}. Pague para não ter a retaguarda limitada em {}.",
            prazo(DIAS_ATE_RESTRITA)
        ),
        "restrita" => format!(
            "Retaguarda só leitura: a mensalidade venceu em {desde}. PDV, cozinha, mesas e cardápio continuam vendendo. A loja será suspensa em {}.",
            prazo(DIAS_ATE_SUSPENSA)
        ),
        "suspensa" => {
            "Loja suspensa por falta de pagamento. Pague para voltar na hora; nenhum dado foi apagado.".to_string()
        }
        "cancelada" => "Assinatura cancelada. Os dados continuam guardados; assine de novo para voltar.".to_string(),
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn regua_anda_pelos_dias_e_nunca_volta() {
        assert_eq!(pela_regua("em_atraso", 6), "em_atraso");
        assert_eq!(pela_regua("em_atraso", 7), "restrita");
        assert_eq!(pela_regua("restrita", 14), "suspensa");
        assert_eq!(pela_regua("em_atraso", 20), "suspensa");
        assert_eq!(pela_regua("suspensa", 60), "cancelada");
        assert_eq!(pela_regua("suspensa", 2), "suspensa");
    }

    #[test]
    fn faixa_diz_o_prazo_que_falta() {
        assert_eq!(
            faixa("em_atraso", 0, "05/01", 3).as_deref(),
            Some("Mensalidade vencida em 05/01. Pague para não ter a retaguarda limitada em 4 dias.")
        );
        assert_eq!(
            faixa("teste", 9, "", 0).as_deref(),
            Some("Teste grátis: faltam 9 dias.")
        );
        assert_eq!(faixa("ativa", 0, "", 0), None);
    }
}
