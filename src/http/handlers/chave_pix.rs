//! Pix da loja (H100, RF-10 CA5, RN-15, RN-16, D-23). Todos da loja veem a chave mascarada; só o
//! Proprietário vê inteira e altera, digitando a senha de novo. Cada alteração vai para a auditoria,
//! mascarada, e avisa por e-mail todos os proprietários ativos.

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Mailable};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Dates;
use laravel::validation::{ValidatesRequest, invalid};
use serde::Serialize;

use crate::acesso::{autorizar, loja_ativa, perfil_na_loja};
use crate::models::{Loja, User};
use crate::permissoes::Permissao;
use crate::pix::{mascarar, validar_chave};
use crate::tenant::em_loja;

#[derive(Mailable)]
#[mail(subject = "A chave Pix da {loja} foi alterada")]
pub struct ChavePixAlterada {
    pub loja: String,
    pub quem: String,
    pub quando: String,
    pub chave: String,
}

#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct PixDaLoja {
    pub modo: String,
    pub tipo: Option<String>,
    pub chave: Option<String>,
    pub recebedor: Option<String>,
    pub cidade: Option<String>,
}

impl PixDaLoja {
    fn mascarado(mut self) -> Self {
        self.chave = self.chave.as_deref().map(mascarar);
        self
    }

    /// Texto da auditoria, com a chave mascarada.
    fn para_auditoria(&self) -> String {
        format!(
            "modo: {}; tipo: {}; chave: {}; recebedor: {}; cidade: {}",
            self.modo,
            self.tipo.as_deref().unwrap_or("-"),
            self.chave.as_deref().map(mascarar).unwrap_or_else(|| "-".to_string()),
            self.recebedor.as_deref().unwrap_or("-"),
            self.cidade.as_deref().unwrap_or("-"),
        )
    }
}

#[laravel::input]
pub struct DadosDoPix {
    #[validate(required.message("Escolha o modo do Pix."), one_of("chave", "automatico").message("Escolha o modo do Pix."))]
    modo: String,
    tipo: Option<String>,
    #[validate(max_length(77).message("Chave longa demais."))]
    chave: Option<String>,
    #[validate(max_length(25).message("Use no máximo 25 caracteres (limite do Pix)."))]
    recebedor: Option<String>,
    #[validate(max_length(15).message("Use no máximo 15 caracteres (limite do Pix)."))]
    cidade: Option<String>,
    #[validate(required.message("Digite sua senha para salvar."))]
    senha: String,
}

impl ValidatesRequest for DadosDoPix {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::PixAlterar).await
    }
}

pub async fn pix_da_loja(loja: i64) -> laravel::Result<Option<PixDaLoja>> {
    em_loja(loja, async |tx| {
        Ok(
            db::query!(tx, "SELECT modo, tipo, chave, recebedor, cidade FROM chaves_pix")
                .select_as::<PixDaLoja>()
                .await?
                .into_iter()
                .next(),
        )
    })
    .await
}

/// Qualquer pessoa da loja abre; quem não pode alterar recebe a chave já mascarada (CA5).
pub async fn edit(usuario: Authenticated<User>) -> laravel::Result<Page> {
    let loja = loja_ativa()?;
    let perfil = perfil_na_loja(loja, usuario.id as i64)
        .await?
        .ok_or_else(|| laravel::abort(403))?;
    let pode_alterar = perfil.permissoes().contains(&Permissao::PixAlterar);
    let pix = pix_da_loja(loja)
        .await?
        .map(|pix| if pode_alterar { pix } else { pix.mascarado() });

    Ok(inertia::render("Pix/Edit", props! { pix, pode_alterar }))
}

fn preenchido(texto: Option<String>) -> Option<String> {
    texto
        .map(|texto| texto.trim().to_string())
        .filter(|texto| !texto.is_empty())
}

pub async fn update(usuario: Authenticated<User>, Valid(dados): Valid<DadosDoPix>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let usuario_id = usuario.id as i64;

    // Senha de novo (RN-16), até 5 tentativas por minuto; errada não salva nada.
    let limite = Limit::per_minute(5);
    let chave_do_limite = format!("pix:{loja}|{usuario_id}");
    if rate_limit::check(&chave_do_limite, limite).await?.is_err() {
        invalid!(senha => "Muitas tentativas. Espere um minuto e tente de novo.");
    }
    if !laravel::hash::check(&dados.senha, &usuario.password).await {
        rate_limit::hit(&chave_do_limite, limite).await?;
        invalid!(senha => "Senha não confere.");
    }
    rate_limit::clear(&chave_do_limite).await?;

    let (tipo, chave, recebedor, cidade) = (
        preenchido(dados.tipo),
        preenchido(dados.chave),
        preenchido(dados.recebedor),
        preenchido(dados.cidade),
    );
    let chave = match (&tipo, chave) {
        (Some(tipo), Some(chave)) => match validar_chave(tipo, &chave) {
            Ok(chave) => Some(chave),
            Err(motivo) => invalid!(chave => motivo),
        },
        (None, Some(_)) => invalid!(tipo => "Escolha o tipo da chave."),
        (_, None) => None,
    };
    if dados.modo == "chave" {
        if tipo.is_none() {
            invalid!(tipo => "Escolha o tipo da chave.");
        }
        if chave.is_none() {
            invalid!(chave => "Informe a chave Pix.");
        }
        if recebedor.is_none() {
            invalid!(recebedor => "Informe o nome do recebedor.");
        }
        if cidade.is_none() {
            invalid!(cidade => "Informe a cidade.");
        }
    }
    let novo = PixDaLoja {
        modo: dados.modo,
        tipo,
        chave,
        recebedor,
        cidade,
    };

    let novo_texto = novo.para_auditoria();
    let emails = em_loja(loja, async |tx| {
        let anterior = db::query!(
            tx,
            "SELECT modo, tipo, chave, recebedor, cidade FROM chaves_pix FOR UPDATE"
        )
        .select_as::<PixDaLoja>()
        .await?
        .into_iter()
        .next();
        let anterior_texto = anterior.as_ref().map(PixDaLoja::para_auditoria);
        let (modo, tipo, chave, recebedor, cidade) =
            (&novo.modo, &novo.tipo, &novo.chave, &novo.recebedor, &novo.cidade);
        db::query!(
            tx,
            "INSERT INTO chaves_pix (tenant_id, modo, tipo, chave, recebedor, cidade, created_at, updated_at)
             VALUES ({loja}, {modo}, {tipo}, {chave}, {recebedor}, {cidade}, now(), now())
             ON CONFLICT (tenant_id) DO UPDATE SET modo = EXCLUDED.modo, tipo = EXCLUDED.tipo,
                 chave = EXCLUDED.chave, recebedor = EXCLUDED.recebedor, cidade = EXCLUDED.cidade,
                 updated_at = now()"
        )
        .insert()
        .await?;
        let novo_texto = &novo_texto;
        db::query!(
            tx,
            "INSERT INTO auditorias (tenant_id, acao, usuario_id, autorizador_id, motivo, valor_anterior, valor_novo,
                                     created_at, updated_at)
             VALUES ({loja}, 'chave_pix_alterada', {usuario_id}, {usuario_id}, 'Pix da loja alterado',
                     {anterior_texto}, {novo_texto}, now(), now())"
        )
        .insert()
        .await?;
        let linhas = db::query!(
            tx,
            "SELECT u.email FROM vinculos_loja_usuario v
             JOIN perfis p ON p.id = v.perfil_id
             JOIN users u ON u.id = v.usuario_id
             WHERE p.chave = 'proprietario' AND v.ativo
             ORDER BY u.email"
        )
        .select()
        .await?;
        linhas
            .iter()
            .map(|linha| linha.try_get::<String>("email"))
            .collect::<laravel::Result<Vec<_>>>()
    })
    .await?;

    // E-mail pela fila depois de gravar (CA4).
    let nome_da_loja = em_loja(loja, async |_| Ok(Loja::find(loja).await?.map(|loja| loja.nome)))
        .await?
        .unwrap_or_default();
    let quando = laravel::now().format("%d/%m/%Y %H:%M UTC").to_string();
    let chave = novo
        .chave
        .as_deref()
        .map(mascarar)
        .unwrap_or_else(|| "sem chave".to_string());
    for email in emails {
        mail::to(&email)
            .queue(ChavePixAlterada {
                loja: nome_da_loja.clone(),
                quem: usuario.name.clone(),
                quando: quando.clone(),
                chave: chave.clone(),
            })
            .await?;
    }

    inertia::flash("aviso", "Pix da loja salvo.")?;
    Ok(redirect!(edit))
}
