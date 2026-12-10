//! Convite por e-mail e aceite (H20, RF-19).

use laravel::db;
use laravel::hash::Password;
use laravel::mail::{self, Mailable};
use laravel::model::create;
use laravel::str::{self, Uuid};
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use crate::impressao::hash_do_segredo;
use crate::models::{Loja, User};
use crate::tenant::{em_loja, na_plataforma};

/// Dias até o convite vencer.
const VALIDADE_EM_DIAS: i64 = 7;

/// Trava entre dois envios do mesmo convite.
pub const INTERVALO_DE_REENVIO_EM_MINUTOS: i64 = 5;

#[derive(Mailable)]
#[mail(subject = "Convite para a {loja}")]
pub struct ConviteParaLoja {
    pub loja: String,
    pub perfil: String,
    pub url: String,
}

/// Perfil que pode ser dado no convite.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct PerfilConvidavel {
    pub id: i64,
    pub nome: String,
    pub chave: Option<String>,
}

pub async fn perfil_da_loja(loja: i64, perfil_id: i64) -> laravel::Result<Option<PerfilConvidavel>> {
    em_loja(loja, async |tx| {
        Ok(
            db::query!(tx, "SELECT id, nome, chave FROM perfis WHERE id = {perfil_id}")
                .select_as::<PerfilConvidavel>()
                .await?
                .into_iter()
                .next(),
        )
    })
    .await
}

/// Grava o convite e põe o e-mail na fila. Devolve o link (só para quem envia; o banco guarda o hash).
pub async fn convidar(
    loja: &Loja,
    perfil: &PerfilConvidavel,
    email: &str,
    convidado_por: i64,
) -> laravel::Result<String> {
    let segredo: String = str::random(40);
    let hash = hash_do_segredo(&segredo);
    let expira_em = Timestamp::now() + (VALIDADE_EM_DIAS * 24).hours();
    let (loja_id, perfil_id) = (loja.id, perfil.id);
    em_loja(loja_id, async |tx| {
        db::query!(
            tx,
            "INSERT INTO convites (tenant_id, email, perfil_id, token_hash, expira_em, convidado_por, created_at, updated_at)
             VALUES ({loja_id}, {email}, {perfil_id}, {hash}, {expira_em}, {convidado_por}, now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;

    enviar(loja, &perfil.nome, email, &segredo).await
}

async fn enviar(loja: &Loja, perfil: &str, email: &str, segredo: &str) -> laravel::Result<String> {
    let url = format!(
        "{}/convites/{}/{}",
        laravel::config().app.url.trim_end_matches('/'),
        loja.public_id,
        segredo
    );
    mail::to(email)
        .queue(ConviteParaLoja {
            loja: loja.nome.clone(),
            perfil: perfil.to_string(),
            url: url.clone(),
        })
        .await?;
    Ok(url)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaDeReenvio {
    NaoEncontrado,
    SemPermissao,
    MuitoCedo,
}

#[derive(db::FromRow)]
struct ConviteParaReenvio {
    email: String,
    perfil: String,
    chave: Option<String>,
    recente: bool,
}

/// Reenvia um convite pendente com link novo (o antigo deixa de valer) e validade renovada.
/// `updated_at` marca o último envio: convites só mudam ao enviar ou ao aceitar.
pub async fn reenviar(
    loja: &Loja,
    convite_id: i64,
    pode_reenviar: impl FnOnce(Option<&str>) -> bool,
) -> laravel::Result<Result<(), RecusaDeReenvio>> {
    let segredo: String = str::random(40);
    let hash = hash_do_segredo(&segredo);
    let expira_em = Timestamp::now() + (VALIDADE_EM_DIAS * 24).hours();
    let intervalo = format!("{INTERVALO_DE_REENVIO_EM_MINUTOS} minutes");
    let enviado = em_loja(loja.id, async |tx| {
        let Some(convite) = db::query!(
            tx,
            "SELECT c.email, p.nome AS perfil, p.chave,
                    c.updated_at > now() - {intervalo}::interval AS recente
             FROM convites c JOIN perfis p ON p.id = c.perfil_id
             WHERE c.id = {convite_id} AND c.aceito_em IS NULL FOR UPDATE OF c"
        )
        .select_as::<ConviteParaReenvio>()
        .await?
        .into_iter()
        .next() else {
            return Ok(Err(RecusaDeReenvio::NaoEncontrado));
        };
        if !pode_reenviar(convite.chave.as_deref()) {
            return Ok(Err(RecusaDeReenvio::SemPermissao));
        }
        if convite.recente {
            return Ok(Err(RecusaDeReenvio::MuitoCedo));
        }
        db::query!(
            tx,
            "UPDATE convites SET token_hash = {hash}, expira_em = {expira_em}, updated_at = now()
             WHERE id = {convite_id}"
        )
        .update()
        .await?;
        Ok(Ok((convite.email, convite.perfil)))
    })
    .await?;
    let (email, perfil) = match enviado {
        Ok(enviado) => enviado,
        Err(recusa) => return Ok(Err(recusa)),
    };
    enviar(loja, &perfil, &email, &segredo).await?;
    Ok(Ok(()))
}

/// Convite achado pelo link, ainda não aceito.
#[derive(Debug, Clone, Serialize)]
pub struct ConviteAberto {
    pub id: i64,
    pub loja_id: i64,
    pub loja: String,
    pub email: String,
    pub perfil_id: i64,
    pub perfil: String,
    /// A pessoa já tem conta: o aceite pede a senha dela em vez de criar outra.
    pub tem_conta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Recusa {
    Invalido,
    Vencido,
    Usado,
    LimiteDoPlano,
}

impl Recusa {
    pub fn mensagem(self) -> &'static str {
        match self {
            Recusa::Invalido => "Este convite não existe. Confira o link ou peça um convite novo.",
            Recusa::Vencido => "Este convite venceu. Peça um convite novo a quem convidou você.",
            Recusa::Usado => "Este convite já foi usado. Entre com a sua conta.",
            Recusa::LimiteDoPlano => "A loja chegou ao limite de pessoas do plano. Fale com quem convidou você.",
        }
    }
}

#[derive(db::FromRow)]
struct LinhaDoConvite {
    id: i64,
    email: String,
    perfil_id: i64,
    perfil: String,
    vencido: bool,
    usado: bool,
}

/// Acha o convite pelo link. Recusa link sem loja, segredo errado, convite vencido ou já usado (CA3).
pub async fn abrir(loja: &str, segredo: &str) -> laravel::Result<Result<ConviteAberto, Recusa>> {
    let Ok(public_id) = loja.parse::<Uuid>() else {
        return Ok(Err(Recusa::Invalido));
    };
    let Some(loja) = na_plataforma(async |_| Loja::query().filter(Loja::public_id.eq(public_id)).first().await).await?
    else {
        return Ok(Err(Recusa::Invalido));
    };
    let hash = hash_do_segredo(segredo);
    let loja_id = loja.id;
    let linha = em_loja(loja_id, async |tx| {
        Ok(db::query!(
            tx,
            "SELECT c.id, c.email, c.perfil_id, p.nome AS perfil,
                    c.expira_em <= now() AS vencido, c.aceito_em IS NOT NULL AS usado
             FROM convites c JOIN perfis p ON p.id = c.perfil_id
             WHERE c.token_hash = {hash}"
        )
        .select_as::<LinhaDoConvite>()
        .await?
        .into_iter()
        .next())
    })
    .await?;
    let Some(linha) = linha else {
        return Ok(Err(Recusa::Invalido));
    };
    if linha.usado {
        return Ok(Err(Recusa::Usado));
    }
    if linha.vencido {
        return Ok(Err(Recusa::Vencido));
    }
    let email = linha.email.clone();
    let tem_conta = usuario_pelo_email(&email).await?.is_some();
    Ok(Ok(ConviteAberto {
        id: linha.id,
        loja_id,
        loja: loja.nome,
        email: linha.email,
        perfil_id: linha.perfil_id,
        perfil: linha.perfil,
        tem_conta,
    }))
}

pub async fn usuario_pelo_email(email: &str) -> laravel::Result<Option<User>> {
    let email = email.to_string();
    na_plataforma(async move |_| User::query().filter(User::email.eq(&email)).first().await).await
}

/// Conta nova para quem aceita sem ter conta.
pub async fn criar_conta(nome: &str, email: &str, senha: &Password) -> laravel::Result<User> {
    na_plataforma(async |_| {
        create!(User {
            name: nome,
            email: email,
            password: senha,
        })
        .await
    })
    .await
}

/// Marca o convite como usado e vincula a pessoa com o perfil, na mesma transação da loja. Se outro
/// aceite chegou antes (ou o convite venceu no meio), nada muda e volta a recusa.
pub async fn aceitar(convite: &ConviteAberto, usuario: &User) -> laravel::Result<Result<(), Recusa>> {
    let (id, perfil_id, usuario_id) = (convite.id, convite.perfil_id, usuario.id as i64);
    let loja = convite.loja_id;
    if crate::plataforma::funcionalidades::vaga_para_pessoa(loja)
        .await?
        .is_some()
    {
        return Ok(Err(Recusa::LimiteDoPlano));
    }
    em_loja(loja, async |tx| {
        let marcados = db::query!(
            tx,
            "UPDATE convites SET aceito_em = now(), updated_at = now()
             WHERE id = {id} AND aceito_em IS NULL AND expira_em > now()"
        )
        .update()
        .await?;
        if marcados == 0 {
            return Ok(Err(Recusa::Usado));
        }
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({loja}, {usuario_id}, {perfil_id}, now(), now())
             ON CONFLICT (tenant_id, usuario_id)
             DO UPDATE SET perfil_id = EXCLUDED.perfil_id, ativo = true, updated_at = now()"
        )
        .insert()
        .await?;
        Ok(Ok(()))
    })
    .await
}
