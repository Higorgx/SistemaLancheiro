//! Administração da plataforma (RF-22, F22; desenho em docs/pesquisa-painel-da-plataforma.md).
//! A equipe vê todas as lojas sem entrar nos dados delas (D-10); toda ação dela fica na auditoria
//! da plataforma, que o papel da aplicação só consegue inserir e ler.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tenant::na_plataforma;

pub mod acoes;
pub mod assinaturas;
pub mod comunicados;
pub mod funcionalidades;
pub mod metricas;
pub mod planos;
pub mod suporte;
pub mod uso;

/// Papel na equipe da plataforma (H150).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Papel {
    /// Dono da plataforma: tudo, inclusive equipe e planos.
    Dono,
    /// Assinaturas, cobranças e ações de pagamento.
    Financeiro,
    /// Lojas, uso e sessão de suporte.
    Suporte,
}

impl Papel {
    pub const TODOS: [Papel; 3] = [Papel::Dono, Papel::Financeiro, Papel::Suporte];

    pub fn chave(self) -> &'static str {
        match self {
            Papel::Dono => "dono",
            Papel::Financeiro => "financeiro",
            Papel::Suporte => "suporte",
        }
    }

    pub fn da_chave(chave: &str) -> Option<Papel> {
        Papel::TODOS.into_iter().find(|papel| papel.chave() == chave)
    }
}

/// Papel da pessoa na equipe; nenhum se ela não é da equipe ou foi desativada.
pub async fn papel(usuario_id: u64) -> laravel::Result<Option<Papel>> {
    let usuario_id = usuario_id as i64;
    let chave = na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT papel FROM administradores_da_plataforma WHERE usuario_id = {usuario_id} AND ativo"
        )
        .scalar::<String>()
        .await
    })
    .await?;
    Ok(chave.as_deref().and_then(Papel::da_chave))
}

pub async fn eh_administrador(usuario_id: u64) -> laravel::Result<bool> {
    Ok(papel(usuario_id).await?.is_some())
}

/// Recusa com 403 quem não é da equipe ou não tem um dos papéis permitidos.
pub async fn exigir(usuario_id: u64, permitidos: &[Papel]) -> laravel::Result<Papel> {
    match papel(usuario_id).await? {
        Some(papel) if permitidos.contains(&papel) => Ok(papel),
        _ => Err(laravel::abort(403)),
    }
}

/// Autorização de input: 403 para quem não tem um dos papéis.
pub async fn autorizar(request: &laravel::http::Request, permitidos: &[Papel]) -> laravel::Result<bool> {
    let usuario = request
        .user::<crate::models::User>()
        .await?
        .ok_or_else(|| laravel::abort(401))?;
    exigir(usuario.id, permitidos).await?;
    Ok(true)
}

/// Recusa com 403 quem não é da equipe, qualquer que seja o papel.
pub async fn exigir_administrador(usuario_id: u64) -> laravel::Result<()> {
    exigir(usuario_id, &Papel::TODOS).await.map(|_| ())
}

/// Registra uma ação da equipe na auditoria da plataforma. Motivo é obrigatório.
pub async fn auditar(
    tx: &mut AnyTransaction<'_>,
    usuario_id: u64,
    acao: &str,
    loja: Option<i64>,
    motivo: &str,
    detalhes: Value,
) -> laravel::Result<()> {
    let usuario_id = usuario_id as i64;
    let detalhes = detalhes.to_string();
    db::query!(
        tx,
        "INSERT INTO auditoria_da_plataforma (usuario_id, acao, loja_id, motivo, detalhes)
         VALUES ({usuario_id}, {acao}, {loja}, {motivo}, {detalhes}::jsonb)"
    )
    .statement()
    .await?;
    Ok(())
}

/// Registro na auditoria da loja do que a plataforma fez nela, para o dono ver no histórico.
pub async fn avisar_a_loja(loja: i64, usuario_id: u64, acao: &str, texto: &str) -> laravel::Result<()> {
    let usuario_id = usuario_id as i64;
    let (nome, emails) = crate::tenant::em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, created_at, updated_at)
             VALUES ({loja}, {acao}, {usuario_id}, {usuario_id}, {texto}, now(), now())"
        )
        .statement()
        .await?;
        let nome = db::query!(tx, "SELECT nome FROM lojas WHERE id = {loja}")
            .scalar::<String>()
            .await?
            .unwrap_or_default();
        let emails = db::query!(
            tx,
            "SELECT u.email FROM vinculos_loja_usuario v
             JOIN perfis p ON p.id = v.perfil_id JOIN users u ON u.id = v.usuario_id
             WHERE p.chave = 'proprietario' AND v.ativo AND NOT u.tecnico ORDER BY u.email"
        )
        .select_as::<(String,)>()
        .await?;
        Ok((nome, emails))
    })
    .await?;
    // O dono fica sabendo também por e-mail (D-112), pela fila e depois de gravar.
    for (email,) in emails {
        laravel::mail::to(&email)
            .queue(AvisoDaPlataforma {
                loja: nome.clone(),
                texto: texto.to_string(),
            })
            .await?;
    }
    Ok(())
}

/// E-mail ao Proprietário quando a equipe da plataforma age sobre a loja.
#[derive(laravel::mail::Mailable)]
#[mail(subject = "Aviso do Lancheiro sobre a {loja}")]
pub struct AvisoDaPlataforma {
    pub loja: String,
    pub texto: String,
}

#[derive(db::FromRow)]
struct LinhaDaLoja {
    id: i64,
    nome: String,
    criada_em: String,
    pessoas: i64,
    cidade: Option<String>,
    ultimo_pedido: Option<String>,
    dias_sem_pedido: Option<i64>,
    impressoes_com_falha: i64,
    #[db(json)]
    pedidos_por_dia: Vec<i64>,
    plano: Option<String>,
    estado: Option<String>,
}

/// Loja como a equipe da plataforma vê: só números do retrato de uso (H151).
#[derive(Debug, Serialize)]
pub struct LojaDaPlataforma {
    pub id: i64,
    pub nome: String,
    pub criada_em: String,
    pub pessoas: i64,
    pub cidade: Option<String>,
    pub ultimo_pedido: Option<String>,
    pub saude: uso::Saude,
    pub plano: Option<String>,
    pub estado: Option<String>,
}

/// Todas as lojas (ou só uma), da mais nova para a mais antiga, com pessoas de acesso ativo e a
/// saúde tirada dos últimos 35 dias de retrato.
pub async fn lojas(so: Option<i64>) -> laravel::Result<Vec<LojaDaPlataforma>> {
    let linhas = na_plataforma(async |tx| {
        db::query!(
            tx,
            "WITH hoje AS (SELECT (now() AT TIME ZONE 'America/Sao_Paulo')::date AS dia)
             SELECT l.id, l.nome, to_char(l.created_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY') AS criada_em,
                    (SELECT count(*) FROM vinculos_loja_usuario v JOIN users u ON u.id = v.usuario_id
                     WHERE v.tenant_id = l.id AND v.ativo AND NOT u.tecnico) AS pessoas,
                    r.cidade,
                    to_char(r.ultimo_pedido_em AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI') AS ultimo_pedido,
                    (SELECT dia FROM hoje) - (r.ultimo_pedido_em AT TIME ZONE 'America/Sao_Paulo')::date AS dias_sem_pedido,
                    coalesce(r.impressoes_com_falha, 0)::bigint AS impressoes_com_falha,
                    (SELECT jsonb_agg(coalesce(u.pedidos, 0) ORDER BY d)
                     FROM generate_series((SELECT dia FROM hoje) - 34, (SELECT dia FROM hoje), interval '1 day') d
                     LEFT JOIN uso_das_lojas u ON u.loja_id = l.id AND u.dia = d::date) AS pedidos_por_dia,
                    p.nome AS plano, a.estado
             FROM lojas l
             LEFT JOIN assinaturas a ON a.loja_id = l.id
             LEFT JOIN planos p ON p.id = a.plano_id
             LEFT JOIN LATERAL (SELECT * FROM uso_das_lojas u WHERE u.loja_id = l.id ORDER BY u.dia DESC LIMIT 1) r ON true
             WHERE {so}::bigint IS NULL OR l.id = {so}
             ORDER BY l.created_at DESC, l.id DESC"
        )
        .select_as::<LinhaDaLoja>()
        .await
    })
    .await?;
    Ok(linhas
        .into_iter()
        .map(|linha| {
            let por_dia: [i64; 35] = linha.pedidos_por_dia.try_into().unwrap_or([0; 35]);
            LojaDaPlataforma {
                saude: uso::saude(&por_dia, linha.dias_sem_pedido, linha.impressoes_com_falha),
                id: linha.id,
                nome: linha.nome,
                criada_em: linha.criada_em,
                pessoas: linha.pessoas,
                cidade: linha.cidade,
                ultimo_pedido: linha.ultimo_pedido,
                plano: linha.plano,
                estado: linha.estado,
            }
        })
        .collect())
}

/// Pessoa que trabalha na loja: nome, contato e perfil, nada de cliente.
#[derive(Debug, Serialize, db::FromRow)]
pub struct PessoaDaLoja {
    pub nome: String,
    pub email: String,
    pub perfil: String,
    pub ativo: bool,
}

/// Dia do retrato de uso, para o gráfico da ficha.
#[derive(Debug, Serialize, db::FromRow)]
pub struct DiaDeUso {
    pub dia: String,
    pub pedidos: i64,
    #[db(json)]
    pub por_canal: Value,
}

/// O que o último retrato sabe das integrações: só conectado ou não.
#[derive(Debug, Serialize, db::FromRow)]
pub struct Integracoes {
    pub whatsapp_conectado: bool,
    pub pix_configurado: bool,
    pub impressoes_com_falha: i64,
    pub retratada_em: String,
}

/// Assinatura como a ficha mostra (H152, H153).
#[derive(Debug, Serialize, db::FromRow)]
pub struct AssinaturaDaLoja {
    pub plano: String,
    pub preco_centavos: i64,
    pub estado: String,
    pub teste_ate: Option<String>,
    pub vencimento: Option<String>,
    pub dias_estendidos: i64,
    /// Cobranças a vencer ou vencidas, para registrar pagamento por fora (H156).
    #[db(json)]
    pub cobrancas_abertas: Vec<CobrancaAberta>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct CobrancaAberta {
    pub id: i64,
    pub vencimento: String,
    pub valor_centavos: i64,
    pub estado: String,
}

/// Ficha da loja (H151 CA3): dados, plano, pessoas, uso dos 30 dias, integrações e histórico.
#[derive(Debug, Serialize)]
pub struct Ficha {
    pub loja: LojaDaPlataforma,
    pub assinatura: Option<AssinaturaDaLoja>,
    pub excecoes: Vec<planos::ExcecaoVigente>,
    pub pessoas: Vec<PessoaDaLoja>,
    pub uso: Vec<DiaDeUso>,
    pub integracoes: Option<Integracoes>,
    pub historico: Vec<Registro>,
}

pub async fn ficha(loja: i64) -> laravel::Result<Ficha> {
    let Some(dados) = lojas(Some(loja)).await?.pop() else {
        return Err(laravel::abort(404));
    };
    let (pessoas, uso, integracoes, assinatura) = na_plataforma(async |tx| {
        let pessoas = db::query!(
            tx,
            "SELECT u.name AS nome, u.email, p.nome AS perfil, v.ativo
             FROM vinculos_loja_usuario v
             JOIN users u ON u.id = v.usuario_id
             JOIN perfis p ON p.id = v.perfil_id
             WHERE v.tenant_id = {loja} AND NOT u.tecnico
             ORDER BY v.ativo DESC, lower(u.name)"
        )
        .select_as::<PessoaDaLoja>()
        .await?;
        let uso = db::query!(
            tx,
            "SELECT to_char(d, 'DD/MM') AS dia, coalesce(u.pedidos, 0)::bigint AS pedidos,
                    coalesce(u.por_canal, jsonb_build_object()) AS por_canal
             FROM generate_series((now() AT TIME ZONE 'America/Sao_Paulo')::date - 29,
                                  (now() AT TIME ZONE 'America/Sao_Paulo')::date, interval '1 day') d
             LEFT JOIN uso_das_lojas u ON u.loja_id = {loja} AND u.dia = d::date
             ORDER BY d"
        )
        .select_as::<DiaDeUso>()
        .await?;
        let integracoes = db::query!(
            tx,
            "SELECT whatsapp_conectado, pix_configurado, impressoes_com_falha::bigint,
                    to_char(atualizado_em AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI') AS retratada_em
             FROM uso_das_lojas WHERE loja_id = {loja} ORDER BY dia DESC LIMIT 1"
        )
        .select_as::<Integracoes>()
        .await?
        .pop();
        let assinatura = db::query!(
            tx,
            "SELECT p.nome AS plano, p.preco_centavos::bigint, a.estado,
                    to_char(a.teste_ate AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY') AS teste_ate,
                    to_char(a.vencimento, 'DD/MM/YYYY') AS vencimento, a.dias_estendidos::bigint,
                    (SELECT coalesce(jsonb_agg(jsonb_build_object(
                         'id', c.id, 'vencimento', to_char(c.vencimento, 'DD/MM/YYYY'),
                         'valor_centavos', c.valor_centavos, 'estado', c.estado) ORDER BY c.vencimento), jsonb_build_array())
                     FROM cobrancas_da_assinatura c
                     WHERE c.loja_id = a.loja_id AND c.estado IN ('pendente', 'vencida')) AS cobrancas_abertas
             FROM assinaturas a JOIN planos p ON p.id = a.plano_id WHERE a.loja_id = {loja}"
        )
        .select_as::<AssinaturaDaLoja>()
        .await?
        .pop();
        Ok((pessoas, uso, integracoes, assinatura))
    })
    .await?;
    Ok(Ficha {
        loja: dados,
        assinatura,
        excecoes: planos::excecoes(loja).await?,
        pessoas,
        uso,
        integracoes,
        historico: auditoria(Some(loja), 50).await?,
    })
}

/// Marca a pessoa como dona da plataforma (comando `admin:criar`). Repetir reativa e não duplica.
pub async fn promover(usuario_id: u64) -> laravel::Result<()> {
    let usuario_id = usuario_id as i64;
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO administradores_da_plataforma (usuario_id) VALUES ({usuario_id})
             ON CONFLICT (usuario_id) DO UPDATE SET papel = 'dono', ativo = true"
        )
        .statement()
        .await
    })
    .await?;
    Ok(())
}

/// Pessoa da equipe da plataforma, como a tela Equipe mostra (H150).
#[derive(Debug, Serialize, db::FromRow)]
pub struct Membro {
    pub usuario_id: i64,
    pub nome: String,
    pub email: String,
    pub papel: String,
    pub ativo: bool,
    pub segundo_fator: bool,
    pub desde: String,
}

pub async fn equipe() -> laravel::Result<Vec<Membro>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT a.usuario_id, u.name AS nome, u.email, a.papel, a.ativo,
                    u.totp_segredo IS NOT NULL AS segundo_fator,
                    to_char(a.created_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY') AS desde
             FROM administradores_da_plataforma a JOIN users u ON u.id = a.usuario_id
             ORDER BY a.ativo DESC, lower(u.name)"
        )
        .select_as::<Membro>()
        .await
    })
    .await
}

/// Põe na equipe a pessoa da conta com este e-mail, ou reativa e troca o papel de quem já esteve
/// nela. Sem conta com o e-mail, devolve o motivo.
pub async fn incluir(autor: u64, email: &str, papel: Papel, motivo: &str) -> laravel::Result<Result<(), String>> {
    let email = email.trim().to_lowercase();
    let (autor_id, chave) = (autor as i64, papel.chave());
    na_plataforma(async |tx| {
        let Some(usuario) = db::query!(tx, "SELECT id FROM users WHERE lower(email) = {email} AND NOT tecnico")
            .scalar::<i64>()
            .await?
        else {
            return Ok(Err(
                "Não há conta com este e-mail. A pessoa cria a conta primeiro.".to_string()
            ));
        };
        // Quem já está na equipe muda pela lista (`alterar`), que recusa mexer no próprio acesso.
        let incluidos = db::query!(
            tx,
            "INSERT INTO administradores_da_plataforma (usuario_id, papel, convidado_por)
             VALUES ({usuario}, {chave}, {autor_id})
             ON CONFLICT (usuario_id) DO NOTHING"
        )
        .update()
        .await?;
        if incluidos == 0 {
            return Ok(Err(
                "Esta pessoa já está na equipe. Mude o papel ou reative pela lista.".to_string(),
            ));
        }
        auditar(
            tx,
            autor,
            "equipe_incluir",
            None,
            motivo,
            serde_json::json!({ "usuario_id": usuario, "email": email, "papel": chave }),
        )
        .await?;
        Ok(Ok(()))
    })
    .await
}

/// Troca o papel ou desativa alguém da equipe. Ninguém mexe no próprio acesso, para a plataforma
/// nunca ficar sem dono por engano.
pub async fn alterar(
    autor: u64,
    usuario: i64,
    papel: Papel,
    ativo: bool,
    motivo: &str,
) -> laravel::Result<Result<(), String>> {
    if usuario == autor as i64 {
        return Ok(Err("Você não pode mudar o próprio acesso.".to_string()));
    }
    let chave = papel.chave();
    na_plataforma(async |tx| {
        let alterados = db::query!(
            tx,
            "UPDATE administradores_da_plataforma SET papel = {chave}, ativo = {ativo}
             WHERE usuario_id = {usuario}"
        )
        .update()
        .await?;
        if alterados == 0 {
            return Err(laravel::abort(404));
        }
        auditar(
            tx,
            autor,
            "equipe_alterar",
            None,
            motivo,
            serde_json::json!({ "usuario_id": usuario, "papel": chave, "ativo": ativo }),
        )
        .await?;
        Ok(Ok(()))
    })
    .await
}

/// Linha da auditoria da plataforma, da mais nova para a mais antiga.
#[derive(Debug, Serialize, db::FromRow)]
pub struct Registro {
    pub id: i64,
    pub quando: String,
    pub pessoa: String,
    pub acao: String,
    pub loja: Option<String>,
    pub motivo: String,
    #[db(json)]
    pub detalhes: Value,
}

/// Últimos registros da auditoria, de uma loja ou de todas.
pub async fn auditoria(loja: Option<i64>, limite: i64) -> laravel::Result<Vec<Registro>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT a.id, to_char(a.created_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY HH24:MI') AS quando,
                    u.name AS pessoa, a.acao, l.nome AS loja, a.motivo, a.detalhes
             FROM auditoria_da_plataforma a
             JOIN users u ON u.id = a.usuario_id
             LEFT JOIN lojas l ON l.id = a.loja_id
             WHERE {loja}::bigint IS NULL OR a.loja_id = {loja}
             ORDER BY a.id DESC
             LIMIT {limite}"
        )
        .select_as::<Registro>()
        .await
    })
    .await
}
