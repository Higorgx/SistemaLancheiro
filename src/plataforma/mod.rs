//! Administração da plataforma (RF-22, F22; desenho em docs/pesquisa-painel-da-plataforma.md).
//! A equipe vê todas as lojas sem entrar nos dados delas (D-10); toda ação dela fica na auditoria
//! da plataforma, que o papel da aplicação só consegue inserir e ler.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tenant::na_plataforma;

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

#[derive(Debug, Serialize, db::FromRow)]
pub struct LojaDaPlataforma {
    pub id: i64,
    pub nome: String,
    pub criada_em: String,
    pub pessoas: i64,
}

/// Todas as lojas, da mais nova para a mais antiga, com o número de pessoas com acesso ativo.
pub async fn lojas() -> laravel::Result<Vec<LojaDaPlataforma>> {
    na_plataforma(async |tx| {
        db::query!(
            tx,
            "SELECT l.id, l.nome, to_char(l.created_at AT TIME ZONE 'America/Sao_Paulo', 'DD/MM/YYYY') AS criada_em,
                    (SELECT count(*) FROM vinculos_loja_usuario v JOIN users u ON u.id = v.usuario_id
                     WHERE v.tenant_id = l.id AND v.ativo AND NOT u.tecnico) AS pessoas
             FROM lojas l
             ORDER BY l.created_at DESC, l.id DESC"
        )
        .select_as::<LojaDaPlataforma>()
        .await
    })
    .await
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
        db::query!(
            tx,
            "INSERT INTO administradores_da_plataforma (usuario_id, papel, convidado_por)
             VALUES ({usuario}, {chave}, {autor_id})
             ON CONFLICT (usuario_id) DO UPDATE SET papel = {chave}, ativo = true"
        )
        .statement()
        .await?;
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
