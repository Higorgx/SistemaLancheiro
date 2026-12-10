//! Entrar e criar a conta no cardápio (D-124), sem sair da página: o cardápio fala com estas rotas
//! por JSON, como na cotação da taxa. `store` pede o código, `show` acompanha a confirmação pelo
//! WhatsApp, `update` confere o código do e-mail e `destroy` sai.

use laravel::http::{Request, StatusCode};
use laravel::mail;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, ValidatesRequest};
use serde_json::{Value, json};

use crate::cardapio::loja_publicada;
use crate::conta_do_cardapio::{self as conta, Cadastro, chave_do_acesso, chave_do_cliente};
use crate::tenant::em_loja;

#[derive(laravel::mail::Mailable)]
#[mail(subject = "Seu código do cardápio")]
pub struct CodigoDoCardapio {
    pub loja: String,
    pub codigo: String,
}

#[laravel::input]
pub struct Acesso {
    #[validate(required.message("Informe o celular com DDD."), max_length(20))]
    celular: String,
    #[validate(max_length(120))]
    nome: Option<String>,
    #[validate(max_length(20))]
    cpf: Option<String>,
    #[validate(max_length(160))]
    email: Option<String>,
}

impl ValidatesRequest for Acesso {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

#[laravel::input]
pub struct CodigoDigitado {
    #[validate(required.message("Digite o código."), max_length(10))]
    codigo: String,
}

impl ValidatesRequest for CodigoDigitado {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }
}

fn recusa(motivo: &str, extra: Value) -> Response {
    let mut corpo = json!({ "motivo": motivo });
    if let (Some(corpo), Some(extra)) = (corpo.as_object_mut(), extra.as_object()) {
        corpo.extend(extra.clone());
    }
    (StatusCode::UNPROCESSABLE_ENTITY, Json(corpo)).into_response()
}

/// Pede o código: entra quem já tem cadastro com o celular; quem não tem manda nome e CPF.
pub async fn store(
    Params(public_id): Params<String>,
    session: Session,
    entrada: ValidRequest<Acesso>,
) -> laravel::Result<Response> {
    let (acesso, request) = entrada.into_parts();
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    let Ok(telefone) = crate::clientes::validar_telefone(&acesso.celular) else {
        return Ok(recusa(
            "Celular inválido: use o DDD e o número, como (51) 99999-0000.",
            json!({}),
        ));
    };
    // Um código por minuto para o celular; o IP aceita alguns, para a família na mesma rede.
    let limites = [
        (format!("acesso-cardapio:{}:{telefone}", loja.id), Limit::per_minute(1)),
        (format!("acesso-cardapio-ip:{}", request.ip()), Limit::per_minute(5)),
    ];
    for (chave, limite) in &limites {
        if rate_limit::check(chave, *limite).await?.is_err() {
            return Ok(recusa("Espere um minuto para pedir outro código.", json!({})));
        }
    }

    let nome = acesso.nome.as_deref().map(str::trim).filter(|nome| !nome.is_empty());
    let email = acesso
        .email
        .as_deref()
        .map(str::trim)
        .filter(|email| !email.is_empty())
        .map(str::to_lowercase);
    let resposta = em_loja(loja.id, async |tx| {
        let whatsapp = conta::whatsapp_da_loja(tx).await?;
        let (cliente, cadastro, email_do_codigo) = match conta::cliente_do_celular(tx, &telefone).await? {
            Some((cliente, email_do_cadastro)) => {
                if whatsapp.is_none() && email_do_cadastro.is_none() {
                    return Ok(Err(recusa(
                        "Agora não dá para entrar: o WhatsApp da loja está fora e seu cadastro não tem e-mail. \
                         Faça o pedido sem conta.",
                        json!({}),
                    )));
                }
                (Some(cliente), None, email_do_cadastro)
            }
            None => {
                let (Some(nome), Some(cpf)) = (nome, acesso.cpf.as_deref()) else {
                    return Ok(Err(recusa(
                        "Celular sem cadastro nesta loja. Preencha o nome e o CPF para criar a conta.",
                        json!({ "cadastro": true, "email": whatsapp.is_none() }),
                    )));
                };
                let documento: String = cpf.chars().filter(char::is_ascii_digit).collect();
                if documento.len() != 11 || !crate::pix::cpf_valido(&documento) {
                    return Ok(Err(recusa(
                        "CPF inválido: confira os 11 números.",
                        json!({ "cadastro": true }),
                    )));
                }
                if conta::cpf_em_uso(tx, &documento).await? {
                    return Ok(Err(recusa(
                        "Este CPF já tem cadastro com outro celular. Entre com o celular do cadastro.",
                        json!({ "cadastro": true }),
                    )));
                }
                if whatsapp.is_none() && !email.as_deref().is_some_and(|email| email.contains('@')) {
                    return Ok(Err(recusa(
                        "O WhatsApp da loja está fora agora: informe o e-mail para receber o código.",
                        json!({ "cadastro": true, "email": true }),
                    )));
                }
                let cadastro = Cadastro {
                    nome: nome.chars().take(120).collect(),
                    documento,
                    email: email.clone(),
                };
                (None, Some(cadastro), email.clone())
            }
        };
        let pelo = if whatsapp.is_some() { "whatsapp" } else { "email" };
        let (token, codigo) = conta::novo_acesso(tx, &telefone, cliente, cadastro.as_ref(), pelo).await?;
        Ok(Ok((token, codigo, whatsapp, email_do_codigo)))
    })
    .await?;
    let (token, codigo, whatsapp, email) = match resposta {
        Ok(pedido) => pedido,
        Err(recusa) => return Ok(recusa),
    };
    for (chave, limite) in &limites {
        rate_limit::hit(chave, *limite).await?;
    }
    session.put(&chave_do_acesso(loja.id), token);
    Ok(match whatsapp {
        Some(numero) => Json(json!({
            "pelo": "whatsapp",
            "codigo": codigo,
            "link": conta::link_do_whatsapp(&numero, &codigo),
        }))
        .into_response(),
        None => {
            let email = email.unwrap_or_default();
            mail::to(&email)
                .queue(CodigoDoCardapio {
                    loja: loja.nome.clone(),
                    codigo,
                })
                .await?;
            Json(json!({ "pelo": "email" })).into_response()
        }
    })
}

/// Conclui o acesso confirmado e põe o cliente na sessão; devolve os dados dele.
async fn entrar(loja: i64, session: &Session) -> laravel::Result<Response> {
    let Some(token): Option<String> = session.get(&chave_do_acesso(loja)) else {
        return Ok(Json(json!({ "cliente": null })).into_response());
    };
    let concluido = em_loja(loja, async |tx| {
        let Some(concluido) = conta::concluir(tx, &token).await? else {
            return Ok(None);
        };
        Ok(Some(match concluido {
            Ok(cliente) => Ok((cliente, conta::dados(tx, cliente).await?)),
            Err(motivo) => Err(motivo),
        }))
    })
    .await?;
    match concluido {
        None => Ok(Json(json!({ "cliente": null, "esperando": true })).into_response()),
        Some(Err(motivo)) => {
            session.forget(&chave_do_acesso(loja));
            Ok(recusa(&motivo, json!({ "cadastro": true })))
        }
        Some(Ok((cliente, dados))) => {
            session.forget(&chave_do_acesso(loja));
            session.put(&chave_do_cliente(loja), cliente);
            Ok(Json(json!({ "cliente": dados })).into_response())
        }
    }
}

/// O cardápio pergunta a cada poucos segundos se a mensagem do WhatsApp chegou.
pub async fn show(Params(public_id): Params<String>, session: Session) -> laravel::Result<Response> {
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    entrar(loja.id, &session).await
}

/// Código que chegou por e-mail.
pub async fn update(
    Params(public_id): Params<String>,
    session: Session,
    Valid(digitado): Valid<CodigoDigitado>,
) -> laravel::Result<Response> {
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    let Some(token): Option<String> = session.get(&chave_do_acesso(loja.id)) else {
        return Ok(recusa("Peça o código de novo.", json!({})));
    };
    let conferido = em_loja(loja.id, async |tx| {
        conta::confirmar_pelo_email(tx, &token, &digitado.codigo).await
    })
    .await?;
    if let Err(motivo) = conferido {
        return Ok(recusa(&motivo, json!({})));
    }
    entrar(loja.id, &session).await
}

pub async fn destroy(Params(public_id): Params<String>, session: Session) -> laravel::Result<Response> {
    let loja = loja_publicada(&public_id).await?.ok_or_else(|| laravel::abort(404))?;
    session.forget(&chave_do_cliente(loja.id));
    session.forget(&chave_do_acesso(loja.id));
    Ok(Json(json!({ "cliente": null })).into_response())
}
