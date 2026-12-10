//! Conta do cliente no cardápio (D-124): o cliente entra pelo celular e cria a conta com nome e CPF
//! (um CPF por loja). O celular é confirmado por um código de 6 números: o cliente manda o código
//! pelo WhatsApp para a loja, o que prova que o celular é dele sem a loja mandar mensagem a quem não
//! escreveu (H98 CA3). Com o WhatsApp da loja fora, o código vai por e-mail e o e-mail é obrigatório.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};

/// Minutos que o código vale.
pub const VALIDADE_MINUTOS: i64 = 10;
/// Tentativas de digitar o código do e-mail.
pub const TENTATIVAS: i16 = 5;

/// Dados do cadastro novo, guardados até o celular ser confirmado.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cadastro {
    pub nome: String,
    pub documento: String,
    pub email: Option<String>,
}

/// Como o código chega: pelo WhatsApp (o cliente manda à loja) ou por e-mail.
pub enum Caminho {
    /// Número da loja no formato do WhatsApp, para o link `wa.me`.
    WhatsApp(String),
    Email,
}

/// O WhatsApp da loja recebe mensagens agora e a loja tem telefone cadastrado.
pub async fn whatsapp_da_loja(tx: &mut AnyTransaction<'_>) -> laravel::Result<Option<String>> {
    let modo = crate::whatsapp::modo(tx).await?;
    if !crate::whatsapp::integrado(&modo) {
        return Ok(None);
    }
    let (estado, telefone) = db::query!(tx, "SELECT whatsapp_estado, telefone FROM configuracoes_loja")
        .select_as::<(String, Option<String>)>()
        .await?
        .into_iter()
        .next()
        .unwrap_or_default();
    let conectado = modo == "api" || estado == "conectado";
    Ok(telefone
        .filter(|telefone| conectado && telefone.chars().filter(char::is_ascii_digit).count() >= 10)
        .map(|telefone| crate::whatsapp::numero_whatsapp(&telefone)))
}

/// Cliente ativo com este celular (principal ou extra): (id, e-mail).
pub async fn cliente_do_celular(
    tx: &mut AnyTransaction<'_>,
    telefone: &str,
) -> laravel::Result<Option<(i64, Option<String>)>> {
    Ok(db::query!(
        tx,
        "SELECT id, email FROM clientes
         WHERE anonimizado_em IS NULL AND {telefone} = ANY (telefone || telefones_extras)
         ORDER BY id LIMIT 1"
    )
    .select_as::<(i64, Option<String>)>()
    .await?
    .into_iter()
    .next())
}

/// O CPF já é de outro cliente ativo da loja.
pub async fn cpf_em_uso(tx: &mut AnyTransaction<'_>, documento: &str) -> laravel::Result<bool> {
    Ok(db::query!(
        tx,
        "SELECT EXISTS (SELECT 1 FROM clientes WHERE documento = {documento} AND anonimizado_em IS NULL)"
    )
    .scalar::<bool>()
    .await?
    .unwrap_or(false))
}

/// Novo pedido de acesso; devolve o token (vai na sessão) e o código.
pub async fn novo_acesso(
    tx: &mut AnyTransaction<'_>,
    telefone: &str,
    cliente: Option<i64>,
    cadastro: Option<&Cadastro>,
    pelo: &str,
) -> laravel::Result<(String, String)> {
    let codigo = crate::segundo_fator::codigo(&crate::segundo_fator::gerar_segredo(), 0)
        .ok_or_else(|| laravel::Error::msg("código sem valor"))?;
    let cadastro = cadastro.map(serde_json::to_value).transpose()?;
    let token = db::query!(
        tx,
        "INSERT INTO acessos_do_cardapio (tenant_id, telefone, codigo, cliente_id, cadastro, pelo, valido_ate)
         VALUES (current_setting('app.current_tenant_id')::bigint, {telefone}, {codigo}, {cliente},
                 {cadastro}::jsonb, {pelo}, now() + make_interval(mins => {VALIDADE_MINUTOS}::int))
         RETURNING token::text"
    )
    .scalar::<String>()
    .await?
    .ok_or_else(|| laravel::Error::msg("acesso sem token"))?;
    Ok((token, codigo))
}

/// Mensagem que chegou pelo WhatsApp com o código de um acesso pendente deste celular: confirma.
/// Devolve se confirmou algum.
pub async fn confirmar_pelo_whatsapp(
    tx: &mut AnyTransaction<'_>,
    telefone: &str,
    texto: &str,
) -> laravel::Result<bool> {
    let codigos: Vec<String> = texto
        .split(|letra: char| !letra.is_ascii_digit())
        .filter(|pedaco| pedaco.len() == 6)
        .map(str::to_string)
        .collect();
    if codigos.is_empty() {
        return Ok(false);
    }
    let confirmados = db::query!(
        tx,
        "UPDATE acessos_do_cardapio SET confirmado_em = now()
         WHERE pelo = 'whatsapp' AND confirmado_em IS NULL AND valido_ate > now()
           AND codigo IN (SELECT jsonb_array_elements_text({codigos}::jsonb)) AND {telefone} LIKE '%' || telefone"
    )
    .update()
    .await?;
    Ok(confirmados > 0)
}

/// Código do e-mail digitado no cardápio. Conta a tentativa; o código certo confirma.
pub async fn confirmar_pelo_email(
    tx: &mut AnyTransaction<'_>,
    token: &str,
    digitado: &str,
) -> laravel::Result<Result<(), String>> {
    let digitado = digitado.trim();
    let Some((codigo, tentativas)) = db::query!(
        tx,
        "UPDATE acessos_do_cardapio SET tentativas = tentativas + 1
         WHERE token::text = {token} AND pelo = 'email' AND confirmado_em IS NULL AND valido_ate > now()
         RETURNING codigo::text, tentativas"
    )
    .select_as::<(String, i16)>()
    .await?
    .into_iter()
    .next() else {
        return Ok(Err("O código venceu. Peça outro.".to_string()));
    };
    if tentativas > TENTATIVAS {
        return Ok(Err("Muitas tentativas. Peça outro código.".to_string()));
    }
    if codigo != digitado {
        return Ok(Err("Código errado. Confira o e-mail e tente de novo.".to_string()));
    }
    db::query!(
        tx,
        "UPDATE acessos_do_cardapio SET confirmado_em = now() WHERE token::text = {token}"
    )
    .update()
    .await?;
    Ok(Ok(()))
}

/// Acesso confirmado: devolve o cliente, criando o cadastro novo. Erro quando o CPF passou a ser de
/// outro cliente enquanto esperava.
pub async fn concluir(tx: &mut AnyTransaction<'_>, token: &str) -> laravel::Result<Option<Result<i64, String>>> {
    let Some((telefone, cliente, cadastro)) = db::query!(
        tx,
        "DELETE FROM acessos_do_cardapio
         WHERE token::text = {token} AND confirmado_em IS NOT NULL
         RETURNING telefone::text, cliente_id, cadastro::text"
    )
    .select_as::<(String, Option<i64>, Option<String>)>()
    .await?
    .into_iter()
    .next() else {
        return Ok(None);
    };
    if let Some(cliente) = cliente {
        return Ok(Some(Ok(cliente)));
    }
    let cadastro: Cadastro = serde_json::from_str(&cadastro.unwrap_or_default())?;
    if let Some((cliente, _)) = cliente_do_celular(tx, &telefone).await? {
        return Ok(Some(Ok(cliente)));
    }
    // ponytail: o CPF único é conferido aqui e não por índice: cadastros antigos podem repetir CPF.
    // A linha da loja serializa dois cadastros ao mesmo tempo.
    db::query!(tx, "SELECT 1 FROM configuracoes_loja FOR UPDATE")
        .statement()
        .await?;
    if cpf_em_uso(tx, &cadastro.documento).await? {
        return Ok(Some(Err(
            "Este CPF já tem cadastro com outro celular. Entre com o celular do cadastro.".to_string(),
        )));
    }
    let (nome, documento, email) = (&cadastro.nome, &cadastro.documento, &cadastro.email);
    let id = db::query!(
        tx,
        "INSERT INTO clientes (tenant_id, nome, telefone, documento, email, created_at, updated_at)
         VALUES (current_setting('app.current_tenant_id')::bigint, {nome}, {telefone}, {documento}, {email},
                 now(), now())
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("cliente sem id"))?;
    Ok(Some(Ok(id)))
}

/// O que o cardápio mostra do cliente que entrou: nome, celular, endereços salvos e os últimos pedidos.
pub async fn dados(tx: &mut AnyTransaction<'_>, cliente: i64) -> laravel::Result<Option<serde_json::Value>> {
    db::query!(
        tx,
        "SELECT jsonb_build_object(
                    'nome', c.nome, 'telefone', c.telefone,
                    'enderecos', coalesce((SELECT jsonb_agg(jsonb_build_object(
                                     'id', e.id, 'cep', e.cep, 'logradouro', e.logradouro, 'numero', e.numero,
                                     'bairro', e.bairro, 'cidade', e.cidade, 'referencia', e.referencia)
                                     ORDER BY e.updated_at DESC)
                                 FROM enderecos_de_cliente e WHERE e.cliente_id = c.id), '[]'),
                    'pedidos', coalesce((SELECT jsonb_agg(jsonb_build_object(
                                    'numero', v.numero, 'quando', v.criada_no_aparelho_em,
                                    'total_centavos', v.total_centavos,
                                    'itens', (SELECT jsonb_agg(jsonb_build_object(
                                                  'produto_id', i.produto_id, 'nome', i.nome,
                                                  'quantidade', i.quantidade, 'preco_centavos', i.preco_centavos,
                                                  'observacao', coalesce(i.observacao, ''), 'inclui', i.inclui,
                                                  'escolhas', (SELECT coalesce(jsonb_agg(jsonb_build_object(
                                                                   'opcao_id', o -> 'id', 'grupo', o -> 'grupo',
                                                                   'nome', o -> 'nome',
                                                                   'preco_centavos', o -> 'preco_centavos')), '[]')
                                                               FROM jsonb_array_elements(i.opcoes) o))
                                                  ORDER BY i.ordem, i.id)
                                              FROM itens_da_venda i WHERE i.venda_id = v.id))
                                    ORDER BY v.criada_no_aparelho_em DESC)
                                 FROM (SELECT * FROM vendas
                                       WHERE cliente_id = c.id AND canal IN ('cardapio', 'whatsapp')
                                         AND situacao NOT IN ('cancelada', 'estornada')
                                       ORDER BY criada_no_aparelho_em DESC LIMIT 5) v), '[]'))
         FROM clientes c WHERE c.id = {cliente} AND c.anonimizado_em IS NULL"
    )
    .scalar::<serde_json::Value>()
    .await
}

/// Guarda o endereço da entrega na conta, se ainda não houver um igual.
pub async fn guardar_endereco(
    tx: &mut AnyTransaction<'_>,
    cliente: i64,
    endereco: &crate::entrega::Endereco,
) -> laravel::Result<()> {
    let referencia = endereco
        .referencia
        .as_deref()
        .map(str::trim)
        .filter(|texto| !texto.is_empty());
    let cep = endereco.cep.as_deref().filter(|cep| cep.len() == 8);
    let (logradouro, numero, bairro, cidade) = (
        &endereco.logradouro,
        &endereco.numero,
        &endereco.bairro,
        &endereco.cidade,
    );
    db::query!(
        tx,
        "INSERT INTO enderecos_de_cliente
             (tenant_id, cliente_id, cep, logradouro, numero, bairro, cidade, referencia, created_at, updated_at)
         SELECT current_setting('app.current_tenant_id')::bigint, {cliente}, {cep}, {logradouro}, {numero}, {bairro},
                {cidade}, {referencia}, now(), now()
         WHERE NOT EXISTS (SELECT 1 FROM enderecos_de_cliente
                           WHERE cliente_id = {cliente} AND lower(logradouro) = lower({logradouro})
                             AND lower(numero) = lower({numero}) AND lower(bairro) = lower({bairro}))"
    )
    .insert()
    .await?;
    Ok(())
}

/// Chave da sessão do cliente que entrou no cardápio desta loja.
pub fn chave_do_cliente(loja: i64) -> String {
    format!("cardapio:{loja}:cliente")
}

/// Chave da sessão do acesso esperando o código.
pub fn chave_do_acesso(loja: i64) -> String {
    format!("cardapio:{loja}:acesso")
}

/// Texto pronto da mensagem que o cliente manda pelo WhatsApp.
pub fn link_do_whatsapp(numero: &str, codigo: &str) -> String {
    let texto = format!("Meu código do cardápio: {codigo}");
    let texto: String = texto
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect();
    format!("https://wa.me/{numero}?text={texto}")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn link_do_whatsapp_leva_o_codigo_escrito() {
        assert_eq!(
            link_do_whatsapp("5551999990000", "123456"),
            "https://wa.me/5551999990000?text=Meu%20c%C3%B3digo%20do%20card%C3%A1pio%3A%20123456"
        );
    }
}
