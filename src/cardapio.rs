//! Cardápio digital público (H64 a H66, RF-15): o link traz o identificador público da loja; o
//! servidor resolve a loja, lê só o catálogo publicado e disponível e converte o pedido em venda
//! interna pelo mesmo caminho da venda do PDV (arquitetura, isolamento).

use laravel::db::{self, AnyTransaction};
use laravel::str::Uuid;
use serde::Deserialize;
use serde_json::json;

use crate::catalogo::{self, Catalogo};
use crate::entrega::{Destino, Endereco};
use crate::tenant::{em_loja, na_plataforma};

pub struct LojaDoCardapio {
    pub id: i64,
    pub nome: String,
}

/// Loja com o cardápio publicado. Identificador inexistente ou cardápio fora do ar: nenhuma.
pub async fn loja_publicada(public_id: &str) -> laravel::Result<Option<LojaDoCardapio>> {
    let public_id = public_id.to_string();
    let Some((id, nome)) = na_plataforma(async move |tx| {
        db::query!(tx, "SELECT id, nome FROM lojas WHERE public_id::text = {public_id}")
            .select_as::<(i64, String)>()
            .await
            .map(|linhas| linhas.into_iter().next())
    })
    .await?
    else {
        return Ok(None);
    };
    // Loja suspensa ou cancelada (H154): o cardápio diz que está indisponível e não recebe pedido.
    if crate::plataforma::assinaturas::situacao(id)
        .await?
        .is_some_and(|situacao| situacao.fora_do_ar())
    {
        return Err(laravel::abort(410));
    }
    let publicado = em_loja(id, async |tx| {
        db::query!(tx, "SELECT cardapio_publicado FROM configuracoes_loja")
            .scalar::<bool>()
            .await
    })
    .await?
    .unwrap_or(false);
    Ok(publicado.then_some(LojaDoCardapio { id, nome }))
}

/// Catálogo da loja só com produtos disponíveis e as categorias que têm algum (H64 CA2).
pub async fn catalogo_publico(loja: i64) -> laravel::Result<Catalogo> {
    let mut catalogo = em_loja(loja, async |tx| catalogo::servir(tx, loja).await).await?;
    catalogo.produtos.retain(|produto| produto.disponivel);
    let produtos: Vec<i64> = catalogo.produtos.iter().map(|produto| produto.id).collect();
    catalogo.grupos.retain(|grupo| produtos.contains(&grupo.produto_id));
    catalogo.itens_do_combo.retain(|item| produtos.contains(&item.combo_id));
    catalogo.categorias.retain(|categoria| {
        catalogo
            .produtos
            .iter()
            .any(|produto| produto.categoria_id == categoria.id)
    });
    Ok(catalogo)
}

/// Pedido como o cliente montou no cardápio: os mesmos campos da venda do PDV.
#[derive(Debug, Clone, Deserialize)]
pub struct PedidoDoCliente {
    pub catalogo_versao: i64,
    pub total_centavos: i64,
    pub itens: Vec<serde_json::Value>,
    /// "entrega" ou "retirada" (H68 CA1).
    pub tipo_de_entrega: String,
    pub endereco: Option<Endereco>,
    pub destino: Destino,
    /// Taxa que o cliente viu antes de confirmar (H67 CA2): diferente da calculada agora, recusa.
    pub taxa_centavos: i64,
    /// Cliente abriu o cardápio pelo link do WhatsApp (`?origem=whatsapp`).
    pub pelo_whatsapp: bool,
    /// Como o cliente vai pagar: "pix_chave", "dinheiro" ou "cartao". Na mesa, paga ao fechar a conta.
    pub pagamento: Option<String>,
    /// Código do QR Code da mesa, quando o cliente pede sentado (`tipo_de_entrega` "mesa").
    pub mesa: Option<String>,
    /// No dinheiro, a nota com que o cliente vai pagar, para a loja levar o troco.
    pub troco_para_centavos: Option<i64>,
    /// Celular com DDD para o status pelo WhatsApp (H149); na entrega, vale o telefone do endereço.
    pub celular: Option<String>,
    /// Na retirada, a mesa onde a loja leva o pedido; sem ela, o cliente retira no balcão.
    pub levar_na_mesa: Option<String>,
    /// Aberto pelo QR do balcão: só assim vale `levar_na_mesa` (quem pede de casa não marca sem querer).
    pub no_local: bool,
    /// Na retirada, o nome para o painel de senhas chamar.
    pub nome: Option<String>,
    /// Cliente que entrou na conta do cardápio (D-124).
    pub cliente: Option<i64>,
    /// Guarda o endereço da entrega na conta.
    pub salvar_endereco: bool,
}

/// Mesa do QR Code com o código lido: (id, nome).
pub async fn mesa_pelo_codigo(tx: &mut AnyTransaction<'_>, codigo: &str) -> laravel::Result<Option<(i64, String)>> {
    Ok(
        db::query!(tx, "SELECT id, nome FROM mesas WHERE codigo::text = {codigo}")
            .select_as::<(i64, String)>()
            .await?
            .into_iter()
            .next(),
    )
}

/// Pedido feito sentado, pelo QR Code da mesa: entra na comanda da mesa (abre se estiver livre),
/// como o lançamento do garçom. A conta é paga no fechamento da mesa.
async fn pedido_da_mesa(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    responsavel: i64,
    pedido: &PedidoDoCliente,
) -> laravel::Result<Result<(Uuid, String), String>> {
    let mesa = match pedido.mesa.as_deref() {
        Some(codigo) => mesa_pelo_codigo(tx, codigo).await?,
        None => None,
    };
    let Some((mesa, _)) = mesa else {
        return Ok(Err("Mesa não encontrada. Leia o QR Code da mesa de novo.".to_string()));
    };
    // Só a casa abre a mesa: quem fotografou o QR não pede de fora, nem depois da conta fechada.
    let comanda = db::query!(
        tx,
        "SELECT id FROM comandas WHERE mesa_id = {mesa} AND fechada_em IS NULL AND pessoa IS NULL"
    )
    .scalar::<i64>()
    .await?;
    let Some(comanda) = comanda else {
        return Ok(Err("Mesa fechada. Peça ao garçom para abrir a mesa.".to_string()));
    };
    let dados = json!({
        "catalogo_versao": pedido.catalogo_versao,
        "total_centavos": pedido.total_centavos,
        "itens": pedido.itens,
    });
    crate::mesas::lancar_na_comanda(tx, loja, comanda, responsavel, dados).await
}

/// Quem responde pelo pedido sem login (cardápio, mesa pelo QR, WhatsApp): a pessoa técnica
/// "Cardápio online" da loja (H147, D-60). Sem ela, o Proprietário mais antigo.
pub async fn responsavel(tx: &mut AnyTransaction<'_>) -> laravel::Result<Option<i64>> {
    db::query!(
        tx,
        "SELECT v.usuario_id FROM vinculos_loja_usuario v
         JOIN perfis p ON p.id = v.perfil_id JOIN users u ON u.id = v.usuario_id
         WHERE (u.tecnico OR p.chave = 'proprietario') AND v.ativo
         ORDER BY u.tecnico DESC, v.id LIMIT 1"
    )
    .scalar::<i64>()
    .await
}

/// Cria a pessoa técnica "Cardápio online" da loja na primeira vez. Ela não entra no sistema: o
/// e-mail não recebe nada e a senha é sorteada e descartada; o login a recusa (H147 CA1).
pub async fn garantir_cardapio_online(loja: i64) -> laravel::Result<()> {
    let existe = em_loja(loja, async |tx| {
        db::query!(
            tx,
            "SELECT EXISTS (SELECT 1 FROM vinculos_loja_usuario v JOIN users u ON u.id = v.usuario_id WHERE u.tecnico)"
        )
        .scalar::<bool>()
        .await
    })
    .await?
    .unwrap_or(false);
    if existe {
        return Ok(());
    }
    // E-mail sorteado: ninguém cadastra antes uma conta com ele, e conta de gente nunca vira técnica.
    let email = format!(
        "cardapio-online+{loja}-{}@lancheiro.invalid",
        laravel::str::uuid().simple()
    );
    let senha = laravel::hash::make(&laravel::str::uuid().to_string()).await?;
    let usuario = na_plataforma(async |tx| {
        db::query!(
            tx,
            "INSERT INTO users (name, email, password, tecnico, created_at, updated_at)
             VALUES ('Cardápio online', {email}, {senha}, true, now(), now())
             RETURNING id"
        )
        .scalar::<i64>()
        .await
    })
    .await?
    .ok_or_else(|| laravel::Error::msg("pessoa técnica sem id"))?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             SELECT {loja}, {usuario}, id, now(), now() FROM perfis WHERE chave = 'vendedor'
             ON CONFLICT (tenant_id, usuario_id) DO NOTHING"
        )
        .insert()
        .await
    })
    .await?;
    Ok(())
}

/// Converte o pedido em venda interna com canal "cardapio" (H66 CA1, CA2): mesma conferência,
/// comanda, ficha e aviso da cozinha da venda do balcão. Erro de conferência volta como motivo.
pub async fn confirmar(loja: i64, pedido: PedidoDoCliente) -> laravel::Result<Result<(Uuid, String), String>> {
    garantir_cardapio_online(loja).await?;
    em_loja(loja, async |tx| {
        let Some(responsavel) = responsavel(tx).await? else {
            return Ok(Err("Loja sem responsável para receber pedidos.".to_string()));
        };
        if pedido.tipo_de_entrega == "mesa" {
            return pedido_da_mesa(tx, loja, responsavel, &pedido).await;
        }
        let funcionamento = crate::funcionamento::agora(tx).await?;
        if !funcionamento.aberto {
            return Ok(Err(format!("{}.", funcionamento.texto)));
        }
        let (tipo, taxa) = match pedido.tipo_de_entrega.as_str() {
            "retirada" => ("retirada", 0),
            "entrega" => {
                let Some(endereco) = &pedido.endereco else {
                    return Ok(Err("Informe o endereço da entrega.".to_string()));
                };
                let faltando = endereco.faltando();
                if !faltando.is_empty() {
                    return Ok(Err(format!("Endereço incompleto: falta {}.", faltando.join(", "))));
                }
                let destino = Destino {
                    bairro: Some(endereco.bairro.clone()),
                    ..pedido.destino.clone()
                };
                let taxa = match crate::entrega::taxa(tx, &destino).await? {
                    Ok(taxa) => taxa,
                    Err(motivo) => return Ok(Err(motivo)),
                };
                let minimo = db::query!(tx, "SELECT pedido_minimo_centavos::int8 FROM configuracoes_loja")
                    .scalar::<i64>()
                    .await?
                    .unwrap_or_default();
                if pedido.total_centavos < minimo {
                    return Ok(Err(format!(
                        "Pedido mínimo para entrega: {}.",
                        crate::vendas::reais(minimo)
                    )));
                }
                if taxa != pedido.taxa_centavos {
                    return Ok(Err(
                        "A taxa de entrega mudou. Confira o pedido e confirme de novo.".to_string()
                    ));
                }
                ("entrega", taxa)
            }
            _ => return Ok(Err("Escolha entrega ou retirada.".to_string())),
        };
        if pedido.no_local && tipo == "entrega" {
            return Ok(Err("Pelo QR do balcão, o pedido é para retirar na loja.".to_string()));
        }
        let coordenadas = pedido.destino.latitude.zip(pedido.destino.longitude);
        let estimativa = match crate::entrega::estimativa(tx, tipo, coordenadas).await? {
            Ok((_, maximo)) => maximo,
            Err(motivo) => return Ok(Err(motivo)),
        };
        let pagamento = pedido.pagamento.as_deref().unwrap_or_default();
        let troco = match pagamento {
            "pix_chave" => {
                let tem_chave = db::query!(
                    tx,
                    "SELECT EXISTS (SELECT 1 FROM chaves_pix WHERE modo = 'chave' AND chave IS NOT NULL)"
                )
                .scalar::<bool>()
                .await?
                .unwrap_or(false);
                if !tem_chave {
                    return Ok(Err(
                        "Esta loja não recebe Pix pelo cardápio. Escolha outra forma.".to_string()
                    ));
                }
                None
            }
            "cartao" => None,
            "dinheiro" => match pedido.troco_para_centavos.filter(|nota| *nota > 0) {
                Some(nota) if nota < pedido.total_centavos + taxa => {
                    return Ok(Err("O troco precisa ser para um valor maior que o total.".to_string()));
                }
                nota => nota,
            },
            _ => return Ok(Err("Escolha como vai pagar.".to_string())),
        };
        let celular = match tipo {
            "entrega" => pedido.endereco.as_ref().map(|endereco| endereco.telefone.clone()),
            _ => pedido.celular.clone(),
        }
        .map(|celular| celular.chars().filter(char::is_ascii_digit).collect::<String>())
        .filter(|celular| !celular.is_empty());
        if tipo == "retirada"
            && celular
                .as_ref()
                .is_some_and(|celular| !matches!(celular.len(), 10 | 11))
        {
            return Ok(Err("Informe o celular com DDD, como (51) 99999-0000.".to_string()));
        }
        let levar_na_mesa = match pedido.levar_na_mesa.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(_) if !pedido.no_local || tipo != "retirada" => {
                return Ok(Err(
                    "Levar na mesa só vale para quem pede dentro da loja, pelo QR do balcão.".to_string(),
                ));
            }
            Some(nome) => match db::query!(tx, "SELECT nome FROM mesas WHERE lower(btrim(nome)) = lower({nome})")
                .scalar::<String>()
                .await?
            {
                Some(mesa) => Some(mesa),
                None => {
                    return Ok(Err(
                        "Esta mesa não existe na loja. Escolha uma mesa da lista.".to_string()
                    ));
                }
            },
        };
        // Cliente da conta ou cadastrado com este telefone: a venda liga a ele (nome no painel e no histórico).
        let cliente = match &celular {
            _ if pedido.cliente.is_some() => pedido.cliente,
            Some(celular) => {
                db::query!(
                    tx,
                    "SELECT c.id FROM clientes c
                 WHERE c.anonimizado_em IS NULL
                   AND EXISTS (SELECT 1 FROM unnest(c.telefone || c.telefones_extras) t
                               WHERE length(t) >= 10 AND {celular} LIKE '%' || t)
                 ORDER BY c.id LIMIT 1"
                )
                .scalar::<i64>()
                .await?
            }
            None => None,
        };
        let nome = match tipo {
            "retirada" => pedido
                .nome
                .as_deref()
                .map(str::trim)
                .filter(|nome| !nome.is_empty())
                .map(str::to_string),
            _ => None,
        };
        let mut dados = json!({
            "catalogo_versao": pedido.catalogo_versao,
            "total_centavos": pedido.total_centavos,
            "itens": pedido.itens,
        });
        // A mesa sai na comanda e na ficha, como o pedido do garçom.
        if let Some(mesa) = &levar_na_mesa {
            dados["mesa_ou_comanda"] = json!(mesa);
        }
        if let (Some(cliente), Some(endereco), true, "entrega") =
            (pedido.cliente, &pedido.endereco, pedido.salvar_endereco, tipo)
        {
            crate::conta_do_cardapio::guardar_endereco(tx, cliente, endereco).await?;
        }
        // Pedido que veio do link mandado no WhatsApp entra com canal WhatsApp (H74 CA3).
        let (canal, prefixo) = if pedido.pelo_whatsapp && crate::whatsapp::modo(tx).await? != "desligado" {
            ("whatsapp", "W")
        } else {
            ("cardapio", "C")
        };
        let (id, numero) = match crate::vendas::criar_no_servidor(tx, loja, responsavel, canal, prefixo, dados).await? {
            Ok(criada) => criada,
            Err(motivo) => return Ok(Err(motivo)),
        };
        let endereco = match tipo {
            "entrega" => Some(serde_json::to_string(&pedido.endereco)?),
            _ => None,
        };
        db::query!(
            tx,
            "UPDATE vendas SET tipo_de_entrega = {tipo}, entrega = {endereco}::jsonb, celular_do_cliente = {celular},
                    levar_na_mesa = {levar_na_mesa}, nome_do_cliente = {nome},
                    cliente_id = coalesce(cliente_id, {cliente}),
                    taxa_entrega_centavos = {taxa}, status_entrega = 'recebido',
                    pagamento_previsto = {pagamento}, troco_para_centavos = {troco},
                    estimativa_minutos = {estimativa}
             WHERE uuid = {id}"
        )
        .update()
        .await?;
        if let Some(venda) = db::query!(tx, "SELECT id FROM vendas WHERE uuid = {id}")
            .scalar::<i64>()
            .await?
        {
            if tipo == "retirada" {
                crate::vendas::imprimir_retirada(tx, loja, venda, responsavel).await?;
            }
            crate::whatsapp::avisar_status(tx, venda, "confirmado").await?;
        }
        Ok(Ok((id, numero)))
    })
    .await
}
