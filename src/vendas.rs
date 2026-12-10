//! Venda criada no PDV (H33, RF-02, RF-03 CA1, RF-04 CA1, RF-23 CA3). O aparelho grava a venda
//! primeiro e manda o evento `venda_criada`; aqui ela é conferida pelo catálogo da versão que o
//! aparelho usou e gravada com preço congelado. Venda que não confere fica rejeitada com motivo.

use laravel::db::{self, AnyTransaction};
use serde::{Deserialize, Serialize};

use crate::catalogo::{self, Catalogo, EscolhaNoCombo, EscolhasDoGrupo, Produto};
use crate::events::PedidoConfirmado;
use crate::sincronizacao::EventoDoAparelho;

#[derive(Debug, Clone, Deserialize)]
pub struct VendaDoAparelho {
    pub numero: String,
    pub catalogo_versao: i64,
    pub itens: Vec<ItemVendido>,
    pub total_centavos: i64,
    /// Mesa ou comanda do pedido, quando houver; sai na comanda da cozinha (RF-07 CA4).
    #[serde(default)]
    pub mesa_ou_comanda: Option<String>,
    /// Cliente da loja vinculado à venda, quando houver (H49, RF-25 CA4).
    #[serde(default)]
    pub cliente_id: Option<i64>,
    /// Comanda que o PDV já mandou ao agente local sem servidor (H62): a comanda do servidor usa o
    /// mesmo UUID, e o agente não imprime de novo.
    #[serde(default)]
    pub comanda_local: Option<laravel::str::Uuid>,
    /// Entrega ou retirada lançada no PDV (H69, RF-05 CA1): entrega exige cliente e endereço dele.
    #[serde(default)]
    pub tipo_de_entrega: Option<String>,
    #[serde(default)]
    pub endereco_id: Option<i64>,
    /// Taxa da entrega cobrada no PDV (C-014): soma ao que o pagamento precisa cobrir.
    #[serde(default)]
    pub taxa_entrega_centavos: i64,
    /// Pedido que chegou pela conversa do WhatsApp e o operador lançou no PDV (H74 CA2).
    #[serde(default)]
    pub pelo_whatsapp: bool,
    /// Pedido pendente do WhatsApp que o operador conferiu e lançou no PDV (H119).
    #[serde(default)]
    pub pedido_whatsapp_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ItemVendido {
    pub produto_id: i64,
    pub quantidade: i32,
    /// Preço de uma unidade com as opções, como o aparelho calculou.
    pub preco_centavos: i64,
    /// Texto vazio chega como `null` (o servidor converte texto vazio em nulo).
    #[serde(default)]
    pub observacao: Option<String>,
    #[serde(default)]
    pub opcoes: Vec<i64>,
}

/// Opção como ficou na venda: nome e preço da versão do catálogo usada.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OpcaoVendida {
    pub id: i64,
    pub grupo: String,
    pub nome: String,
    pub preco_centavos: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemConferido {
    pub produto_id: i64,
    pub nome: String,
    pub quantidade: i32,
    pub preco_centavos: i64,
    pub observacao: Option<String>,
    pub opcoes: Vec<OpcaoVendida>,
    pub inclui: Vec<String>,
}

/// Teto da taxa de entrega que o PDV informa (R$ 500,00): barra erro de digitação.
pub const TAXA_DE_ENTREGA_MAXIMA: i64 = 50_000;

pub fn reais(centavos: i64) -> String {
    format!("R$ {},{:02}", centavos / 100, centavos % 100)
}

/// Confere a venda contra o catálogo da versão informada: produto disponível, opções do próprio
/// produto, obrigatórias completas, preço de cada item e total. Erro é o motivo da rejeição.
pub fn conferir(catalogo: &Catalogo, venda: &VendaDoAparelho) -> Result<Vec<ItemConferido>, String> {
    let numero = venda.numero.trim();
    if numero.is_empty() || numero.chars().count() > 20 {
        return Err("Número da venda inválido.".to_string());
    }
    if venda.itens.is_empty() || venda.itens.len() > 100 {
        return Err("A venda precisa de 1 a 100 itens.".to_string());
    }

    let mut conferidos = Vec::with_capacity(venda.itens.len());
    for item in &venda.itens {
        let Some(produto) = catalogo.produtos.iter().find(|produto| produto.id == item.produto_id) else {
            return Err(format!(
                "Produto {} não está no catálogo da versão {}.",
                item.produto_id, catalogo.versao
            ));
        };
        if !produto.disponivel {
            return Err(format!("{} está indisponível.", produto.nome));
        }
        if !(1..=99).contains(&item.quantidade) {
            return Err(format!("Quantidade de {} fora de 1 a 99.", produto.nome));
        }
        let observacao = item.observacao.as_deref().unwrap_or("").trim();
        if observacao.chars().count() > 140 {
            return Err(format!("Observação de {} passa de 140 letras.", produto.nome));
        }

        let grupos: Vec<_> = catalogo
            .grupos
            .iter()
            .filter(|grupo| grupo.produto_id == produto.id)
            .collect();
        let mut opcoes = Vec::with_capacity(item.opcoes.len());
        for (posicao, &opcao_id) in item.opcoes.iter().enumerate() {
            if item.opcoes[..posicao].contains(&opcao_id) {
                return Err(format!("Opção repetida em {}.", produto.nome));
            }
            let achada = grupos.iter().find_map(|grupo| {
                grupo
                    .opcoes
                    .iter()
                    .find(|opcao| opcao.id == opcao_id)
                    .map(|opcao| (grupo, opcao))
            });
            let Some((grupo, opcao)) = achada else {
                return Err(format!("Opção {opcao_id} não é de {}.", produto.nome));
            };
            opcoes.push(OpcaoVendida {
                id: opcao.id,
                grupo: grupo.nome.clone(),
                nome: opcao.nome.clone(),
                preco_centavos: opcao.preco_centavos,
            });
        }
        let escolhas: Vec<EscolhasDoGrupo> = grupos
            .iter()
            .map(|grupo| EscolhasDoGrupo {
                nome: grupo.nome.clone(),
                minimo: grupo.minimo,
                maximo: grupo.maximo,
                marcadas: opcoes.iter().filter(|opcao| opcao.grupo == grupo.nome).count(),
            })
            .collect();
        if let Err(faltas) = catalogo::conferir_escolhas(&escolhas) {
            return Err(format!("{}: {}", produto.nome, faltas.join(" ")));
        }

        let precos: Vec<i64> = opcoes.iter().map(|opcao| opcao.preco_centavos).collect();
        let preco = preco_unitario(produto, &precos);
        if preco != item.preco_centavos {
            return Err(format!(
                "Preço de {} não confere: o catálogo da versão {} dá {}.",
                produto.nome,
                catalogo.versao,
                reais(preco)
            ));
        }

        let inclui = catalogo
            .itens_do_combo
            .iter()
            .filter(|fixo| fixo.combo_id == produto.id)
            .map(|fixo| {
                let nome = catalogo
                    .produtos
                    .iter()
                    .find(|outro| outro.id == fixo.produto_id)
                    .map_or("Produto", |outro| outro.nome.as_str());
                format!("{} {nome}", fixo.quantidade)
            })
            .collect();
        conferidos.push(ItemConferido {
            produto_id: produto.id,
            nome: produto.nome.clone(),
            quantidade: item.quantidade,
            preco_centavos: preco,
            observacao: (!observacao.is_empty()).then(|| observacao.to_string()),
            opcoes,
            inclui,
        });
    }

    let total: i64 = conferidos
        .iter()
        .map(|item| item.preco_centavos * i64::from(item.quantidade))
        .sum();
    if total != venda.total_centavos {
        return Err(format!("Total não confere: os itens somam {}.", reais(total)));
    }
    Ok(conferidos)
}

/// Preço de uma unidade do produto com as opções escolhidas. No combo, escolhas e adicionais pagos
/// são grupos do próprio combo (D-32): cada opção soma ao preço do conjunto, sem o preço avulso dos
/// itens fixos.
fn preco_unitario(produto: &Produto, precos_das_opcoes: &[i64]) -> i64 {
    if produto.combo {
        let escolhas: Vec<EscolhaNoCombo> = precos_das_opcoes
            .iter()
            .map(|&acrescimo| EscolhaNoCombo {
                acrescimo,
                adicionais: Vec::new(),
            })
            .collect();
        catalogo::preco_do_combo(produto.preco_centavos, &escolhas, &[])
    } else {
        catalogo::preco_do_item(produto.preco_centavos, precos_das_opcoes)
    }
}

/// O que o catálogo de agora mudou nos itens da venda desde a versão usada (H61, arquitetura 8.6):
/// produto desativado, opção que saiu ou preço diferente. A venda vale pelo catálogo usado; o texto
/// marca a venda para revisão. `None`: nada a revisar.
pub fn revisao(atual: &Catalogo, versao_usada: i64, itens: &[ItemConferido]) -> Option<String> {
    let mut motivos: Vec<String> = Vec::new();
    for item in itens {
        let produto = atual
            .produtos
            .iter()
            .find(|produto| produto.id == item.produto_id && produto.disponivel);
        let Some(produto) = produto else {
            motivos.push(format!(
                "{} foi desativado depois da versão {versao_usada} do catálogo.",
                item.nome
            ));
            continue;
        };
        let precos: Option<Vec<i64>> = item
            .opcoes
            .iter()
            .map(|escolhida| {
                atual
                    .grupos
                    .iter()
                    .filter(|grupo| grupo.produto_id == produto.id)
                    .flat_map(|grupo| &grupo.opcoes)
                    .find(|opcao| opcao.id == escolhida.id)
                    .map(|opcao| opcao.preco_centavos)
            })
            .collect();
        let motivo = match precos.map(|precos| preco_unitario(produto, &precos)) {
            Some(agora) if agora == item.preco_centavos => continue,
            Some(agora) => format!(
                "Preço de {} mudou: a venda usou {} (versão {versao_usada}); agora é {}.",
                item.nome,
                reais(item.preco_centavos),
                reais(agora)
            ),
            None => format!(
                "Opção de {} saiu do catálogo depois da versão {versao_usada}.",
                item.nome
            ),
        };
        if !motivos.contains(&motivo) {
            motivos.push(motivo);
        }
    }
    (!motivos.is_empty()).then(|| motivos.join(" "))
}

/// Aplica `venda_criada` na transação da sincronização. Tudo é conferido antes da primeira escrita:
/// a rejeição não deixa venda pela metade.
pub async fn criar(
    tx: &mut AnyTransaction<'_>,
    evento: &EventoDoAparelho,
    usuario_id: i64,
) -> laravel::Result<Result<(), String>> {
    let venda: VendaDoAparelho = match serde_json::from_value(evento.dados.clone()) {
        Ok(venda) => venda,
        Err(erro) => return Ok(Err(format!("Dados da venda inválidos: {erro}."))),
    };
    let versao = venda.catalogo_versao;
    let servido = db::query!(tx, "SELECT dados FROM catalogos_servidos WHERE versao = {versao}")
        .scalar::<serde_json::Value>()
        .await?;
    let Some(servido) = servido else {
        return Ok(Err(format!(
            "A versão {versao} do catálogo não foi entregue a nenhum aparelho desta loja."
        )));
    };
    let catalogo: Catalogo = serde_json::from_value(servido)?;
    let itens = match conferir(&catalogo, &venda) {
        Ok(itens) => itens,
        Err(motivo) => return Ok(Err(motivo)),
    };
    // Catálogo mudou depois da versão usada (venda feita durante a queda): aceita e marca (H61).
    let atual = db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let revisao = if atual == versao {
        None
    } else {
        revisao(&catalogo::atual(tx, atual).await?, versao, &itens)
    };

    let (loja, uuid, numero, aparelho, criada) = (
        evento.loja,
        evento.id,
        venda.numero.trim(),
        &evento.aparelho,
        evento.criado_em,
    );
    let total = venda.total_centavos;
    let mesa = venda
        .mesa_ou_comanda
        .as_deref()
        .map(str::trim)
        .filter(|mesa| !mesa.is_empty());
    if mesa.is_some_and(|mesa| mesa.chars().count() > 20) {
        return Ok(Err("Mesa ou comanda com mais de 20 caracteres.".to_string()));
    }
    let cliente = venda.cliente_id;
    if let Some(cliente) = cliente {
        let existe = db::query!(tx, "SELECT count(*) FROM clientes WHERE id = {cliente}")
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
        if existe == 0 {
            return Ok(Err("Cliente não encontrado nesta loja.".to_string()));
        }
    }
    let tipo_de_entrega = venda.tipo_de_entrega.as_deref();
    match tipo_de_entrega {
        None | Some("retirada") => {}
        Some("entrega") => {
            let endereco = venda.endereco_id;
            let do_cliente = db::query!(
                tx,
                "SELECT count(*) FROM enderecos_de_cliente WHERE id = {endereco} AND cliente_id = {cliente}"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
            if cliente.is_none() || do_cliente == 0 {
                return Ok(Err("Entrega precisa do cliente e de um endereço dele.".to_string()));
            }
        }
        Some(_) => return Ok(Err("Escolha entrega ou retirada.".to_string())),
    }
    let taxa = if tipo_de_entrega == Some("entrega") {
        venda.taxa_entrega_centavos
    } else {
        0
    };
    if !(0..=TAXA_DE_ENTREGA_MAXIMA).contains(&taxa) {
        return Ok(Err("Taxa de entrega inválida.".to_string()));
    }
    if venda.pelo_whatsapp && crate::whatsapp::modo(tx).await? == "desligado" {
        return Ok(Err("O WhatsApp está desligado nesta loja.".to_string()));
    }
    let venda_id = db::query!(
        tx,
        "INSERT INTO vendas (tenant_id, uuid, numero, aparelho, usuario_id, catalogo_versao, total_centavos,
                             mesa_ou_comanda, cliente_id, criada_no_aparelho_em, revisao, created_at, updated_at)
         VALUES ({loja}, {uuid}, {numero}, {aparelho}, {usuario_id}, {versao}, {total}, {mesa}, {cliente}, {criada},
                 {revisao}, now(), now())
         RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("venda sem id"))?;
    if let Some(tipo) = tipo_de_entrega {
        let endereco = venda.endereco_id.filter(|_| tipo == "entrega");
        // O endereço do cliente não tem coordenadas: vale a faixa do meio e nunca bloqueia.
        let estimativa = crate::entrega::estimativa(tx, tipo, None)
            .await?
            .map_or(None, |(_, maximo)| Some(maximo));
        db::query!(
            tx,
            "UPDATE vendas SET tipo_de_entrega = {tipo}, status_entrega = 'recebido', taxa_entrega_centavos = {taxa},
                    canal = CASE WHEN {tipo} = 'entrega' THEN 'delivery' ELSE canal END,
                    estimativa_minutos = {estimativa},
                    entrega = (SELECT jsonb_build_object('nome', c.nome, 'telefone', c.telefone,
                                   'logradouro', e.logradouro, 'numero', e.numero, 'bairro', e.bairro,
                                   'cidade', e.cidade, 'referencia', e.referencia)
                               FROM enderecos_de_cliente e JOIN clientes c ON c.id = e.cliente_id
                               WHERE e.id = {endereco})
             WHERE id = {venda_id}"
        )
        .update()
        .await?;
    }
    if venda.pelo_whatsapp || venda.pedido_whatsapp_id.is_some() {
        db::query!(tx, "UPDATE vendas SET canal = 'whatsapp' WHERE id = {venda_id}")
            .update()
            .await?;
    }
    // Lançado uma vez só (H119 CA2): com dois aparelhos, o segundo vende, mas o pendente fica ligado
    // à primeira venda que chegou.
    if let Some(pedido) = venda.pedido_whatsapp_id {
        db::query!(
            tx,
            "UPDATE pedidos_whatsapp SET estado = 'lancado', venda_id = {venda_id}, updated_at = now()
             WHERE id = {pedido} AND estado = 'pendente'"
        )
        .update()
        .await?;
    }

    for (ordem, item) in itens.iter().enumerate() {
        let ordem = ordem as i32;
        let (produto_id, nome, quantidade, preco, observacao) = (
            item.produto_id,
            &item.nome,
            item.quantidade,
            item.preco_centavos,
            &item.observacao,
        );
        let opcoes = serde_json::to_string(&item.opcoes)?;
        let inclui = serde_json::to_string(&item.inclui)?;
        db::query!(
            tx,
            "INSERT INTO itens_da_venda (tenant_id, venda_id, produto_id, nome, quantidade, preco_centavos,
                                         observacao, opcoes, inclui, ordem, created_at, updated_at)
             VALUES ({loja}, {venda_id}, {produto_id}, {nome}, {quantidade}, {preco}, {observacao},
                     {opcoes}::jsonb, {inclui}::jsonb, {ordem}, now(), now())"
        )
        .insert()
        .await?;
    }

    crate::estoque::baixar_venda(tx, loja, venda_id, usuario_id).await?;

    // Comanda da cozinha (H34 CA1): vai para a fila de impressão e avisa a tela da cozinha. O aviso
    // sai pela fila de transmissão só depois do commit; se a transação desfizer, ele some junto.
    // Com a separação ligada (H43), sai uma comanda por estação, só com os itens dela. A comanda que
    // o PDV imprimiu sem servidor é uma só, com o UUID dela (H62, D-56).
    if let Some(local) = venda.comanda_local {
        let comanda = comanda_da_cozinha(numero, None, mesa, &itens);
        db::query!(
            tx,
            "INSERT INTO documentos_impressao (id, tenant_id, tipo, conteudo, usuario_id, created_at, updated_at)
             VALUES ({local}, {loja}, 'comanda_cozinha', {comanda}, {usuario_id}, now(), now())
             ON CONFLICT (tenant_id, id) DO NOTHING"
        )
        .insert()
        .await?;
    }
    let comandas = match venda.comanda_local {
        Some(_) => Vec::new(),
        None => comandas_por_estacao(tx, &itens).await?,
    };
    for (estacao, nome, itens) in comandas {
        let comanda = comanda_da_cozinha(numero, nome.as_deref(), mesa, &itens);
        db::query!(
            tx,
            "INSERT INTO documentos_impressao (tenant_id, tipo, conteudo, estacao_id, usuario_id, created_at, updated_at)
             VALUES ({loja}, 'comanda_cozinha', {comanda}, {estacao}, {usuario_id}, now(), now())"
        )
        .insert()
        .await?;
    }
    crate::impressao::gerar_se_ativo(tx, loja, "ficha", &ficha(numero, mesa, &itens), usuario_id).await?;
    if tipo_de_entrega == Some("retirada") {
        imprimir_retirada(tx, loja, venda_id, usuario_id).await?;
    }
    PedidoConfirmado::new(loja, uuid, numero).dispatch().await?;
    Ok(Ok(()))
}

/// Venda feita com conexão, no servidor (cardápio, mesa): exige o catálogo atual, porque não há
/// "venda para revisar" sem internet (H61), e numera pelo canal (`C1`, `M1`). Devolve UUID e número.
pub async fn criar_no_servidor(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    usuario_id: i64,
    canal: &str,
    prefixo: &str,
    mut dados: serde_json::Value,
) -> laravel::Result<Result<(laravel::str::Uuid, String), String>> {
    let atual = db::query!(tx, "SELECT versao FROM versoes_do_catalogo")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    if dados["catalogo_versao"].as_i64() != Some(atual) {
        return Ok(Err("O cardápio mudou. Confira o pedido e confirme de novo.".to_string()));
    }
    // Dois pedidos ao mesmo tempo não pegam o mesmo número: a linha da loja serializa a numeração.
    db::query!(tx, "SELECT 1 FROM configuracoes_loja FOR UPDATE")
        .statement()
        .await?;
    // Pelo maior número já dado com o prefixo: venda do PDV com o mesmo canal não pula a sequência.
    let seguinte = db::query!(
        tx,
        "SELECT coalesce(max(substring(numero FROM '^' || {prefixo} || '([0-9]+)$')::int8), 0) + 1
         FROM vendas WHERE canal = {canal}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(1);
    let numero = format!("{prefixo}{seguinte}");
    dados["numero"] = serde_json::Value::from(numero.clone());
    let id = laravel::str::uuid7();
    let evento = EventoDoAparelho {
        id,
        loja,
        tipo: "venda_criada".to_string(),
        aparelho: canal.to_string(),
        sequencia: 1,
        criado_em: laravel::time::Timestamp::now(),
        dados,
    };
    if let Err(motivo) = criar(tx, &evento, usuario_id).await? {
        return Ok(Err(motivo));
    }
    db::query!(tx, "UPDATE vendas SET canal = {canal} WHERE uuid = {id}")
        .update()
        .await?;
    Ok(Ok((id, numero)))
}

/// Ficha do balcão (RF-18 CA2): o número do pedido e os itens, para quem retira.
/// Senha de retirada (C-010, RF-23 CA2): número, itens e total, para o cliente buscar no balcão.
/// Só sai se a retirada estiver ativa no balcão.
pub async fn imprimir_retirada(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    venda_id: i64,
    usuario_id: i64,
) -> laravel::Result<()> {
    let Some((numero, total, itens, mesa)) = db::query!(
        tx,
        "SELECT v.numero, v.total_centavos,
                string_agg(i.quantidade || 'x ' || i.nome, E'\\n' ORDER BY i.ordem), v.levar_na_mesa
         FROM vendas v JOIN itens_da_venda i ON i.venda_id = v.id
         WHERE v.id = {venda_id} GROUP BY v.id"
    )
    .select_as::<(String, i64, String, Option<String>)>()
    .await?
    .into_iter()
    .next() else {
        return Ok(());
    };
    let documento = match mesa {
        Some(mesa) => format!(
            "LEVAR NA MESA {mesa} - Pedido {numero}\n{itens}\nTotal: {}",
            reais(total)
        ),
        None => format!(
            "RETIRADA - Pedido {numero}\n{itens}\nTotal: {}\nApresente este número no balcão.",
            reais(total)
        ),
    };
    crate::impressao::gerar_se_ativo(tx, loja, "retirada", &documento, usuario_id).await?;
    Ok(())
}

pub fn ficha(numero: &str, mesa: Option<&str>, itens: &[ItemConferido]) -> String {
    let mut linhas = vec![format!("FICHA - Pedido {numero}")];
    if let Some(mesa) = mesa {
        linhas.push(format!("Mesa/comanda: {mesa}"));
    }
    linhas.extend(itens.iter().map(|item| format!("{}x {}", item.quantidade, item.nome)));
    linhas.join("\n")
}

/// Uma comanda por estação quando a loja separa; senão, uma só, sem estação.
async fn comandas_por_estacao(
    tx: &mut AnyTransaction<'_>,
    itens: &[ItemConferido],
) -> laravel::Result<Vec<(Option<i64>, Option<String>, Vec<ItemConferido>)>> {
    let separar = db::query!(tx, "SELECT separar_por_estacao FROM configuracoes_loja")
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
    if !separar {
        return Ok(vec![(None, None, itens.to_vec())]);
    }
    let da_categoria: std::collections::HashMap<i64, i64> = db::query!(
        tx,
        "SELECT p.id, c.estacao_id FROM produtos p JOIN categorias c ON c.id = p.categoria_id
         WHERE c.estacao_id IS NOT NULL"
    )
    .select_as::<(i64, i64)>()
    .await?
    .into_iter()
    .collect();
    let estacoes: std::collections::HashMap<i64, (String, bool)> =
        db::query!(tx, "SELECT id, nome, padrao FROM estacoes")
            .select_as::<(i64, String, bool)>()
            .await?
            .into_iter()
            .map(|(id, nome, padrao)| (id, (nome, padrao)))
            .collect();
    let padrao = estacoes.iter().find(|(_, (_, padrao))| *padrao).map(|(id, _)| *id);
    Ok(
        separar_por_estacao(itens, |produto| da_categoria.get(&produto).copied(), padrao)
            .into_iter()
            .map(|(estacao, itens)| {
                let nome = estacao.and_then(|id| estacoes.get(&id)).map(|(nome, _)| nome.clone());
                (estacao, nome, itens)
            })
            .collect(),
    )
}

/// Agrupa os itens pela estação da categoria; categoria sem estação vai para a padrão (RF-07 CA2).
/// As estações saem na ordem em que aparecem no pedido.
pub fn separar_por_estacao(
    itens: &[ItemConferido],
    estacao_da_categoria: impl Fn(i64) -> Option<i64>,
    padrao: Option<i64>,
) -> Vec<(Option<i64>, Vec<ItemConferido>)> {
    let mut grupos: Vec<(Option<i64>, Vec<ItemConferido>)> = Vec::new();
    for item in itens {
        let estacao = estacao_da_categoria(item.produto_id).or(padrao);
        match grupos.iter_mut().find(|(outra, _)| *outra == estacao) {
            Some((_, da_estacao)) => da_estacao.push(item.clone()),
            None => grupos.push((estacao, vec![item.clone()])),
        }
    }
    grupos
}

/// Texto da comanda da cozinha: estação (ou COZINHA), pedido e mesa/comanda; depois quantidade e nome
/// do item, e embaixo o que vem junto, as opções e a observação, nunca escondida (docs/design.md, 6.2).
pub fn comanda_da_cozinha(numero: &str, estacao: Option<&str>, mesa: Option<&str>, itens: &[ItemConferido]) -> String {
    let destino = estacao.map_or_else(|| "COZINHA".to_string(), str::to_uppercase);
    let mut linhas = vec![format!("{destino} - Pedido {numero}")];
    if let Some(mesa) = mesa {
        linhas.push(format!("Mesa/comanda: {mesa}"));
    }
    for item in itens {
        linhas.push(format!("{}x {}", item.quantidade, item.nome));
        if !item.inclui.is_empty() {
            linhas.push(format!("   Inclui {}", item.inclui.join(", ")));
        }
        for opcao in &item.opcoes {
            let sinal = if opcao.preco_centavos > 0 { "+ " } else { "" };
            linhas.push(format!("   {sinal}{}", opcao.nome));
        }
        if let Some(observacao) = &item.observacao {
            linhas.push(format!("   Obs.: {observacao}"));
        }
    }
    linhas.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogo::{Grupo, ItemDoCombo, Opcao, Produto};

    fn produto(id: i64, nome: &str, preco: i64, disponivel: bool) -> Produto {
        Produto {
            id,
            categoria_id: 1,
            nome: nome.to_string(),
            preco_centavos: preco,
            disponivel,
            combo: false,
            ingredientes: None,
            foto_url: None,
        }
    }

    fn catalogo() -> Catalogo {
        let opcao = |id, nome: &str, preco| Opcao {
            id,
            nome: nome.to_string(),
            preco_centavos: preco,
            produto_id: None,
        };
        Catalogo {
            versao: 7,
            categorias: vec![],
            produtos: vec![
                produto(1, "X-Salada", 2800, true),
                produto(2, "Refrigerante", 700, true),
                produto(3, "Milkshake", 1600, false),
                Produto {
                    combo: true,
                    ..produto(4, "Combo", 3900, true)
                },
            ],
            grupos: vec![
                Grupo {
                    id: 10,
                    produto_id: 1,
                    nome: "Ponto".to_string(),
                    minimo: 1,
                    maximo: 1,
                    opcoes: vec![opcao(100, "Ao ponto", 0), opcao(101, "Bem passada", 0)],
                },
                Grupo {
                    id: 11,
                    produto_id: 1,
                    nome: "Adicionais".to_string(),
                    minimo: 0,
                    maximo: 3,
                    opcoes: vec![opcao(110, "Bacon", 400), opcao(111, "Cebola", 0)],
                },
            ],
            itens_do_combo: vec![ItemDoCombo {
                combo_id: 4,
                produto_id: 2,
                quantidade: 1,
            }],
        }
    }

    fn item(produto_id: i64, preco: i64, opcoes: Vec<i64>) -> ItemVendido {
        ItemVendido {
            produto_id,
            quantidade: 1,
            preco_centavos: preco,
            observacao: None,
            opcoes,
        }
    }

    fn venda(itens: Vec<ItemVendido>, total: i64) -> VendaDoAparelho {
        VendaDoAparelho {
            numero: "A1B2-0001".to_string(),
            catalogo_versao: 7,
            itens,
            total_centavos: total,
            mesa_ou_comanda: None,
            cliente_id: None,
            comanda_local: None,
            tipo_de_entrega: None,
            endereco_id: None,
            taxa_entrega_centavos: 0,
            pelo_whatsapp: false,
            pedido_whatsapp_id: None,
        }
    }

    #[test]
    fn catalogo_mudado_marca_a_venda_para_revisao() {
        let lanche = item(1, 3200, vec![100, 110]);
        let itens = conferir(&catalogo(), &venda(vec![lanche, item(4, 3900, vec![])], 7100)).unwrap();
        assert_eq!(revisao(&catalogo(), 7, &itens), None);

        // Bacon subiu de R$ 4,00 para R$ 5,00 e o combo foi desativado.
        let mut atual = catalogo();
        atual.grupos[1].opcoes[0].preco_centavos = 500;
        atual.produtos[3].disponivel = false;
        assert_eq!(
            revisao(&atual, 7, &itens).as_deref(),
            Some(
                "Preço de X-Salada mudou: a venda usou R$ 32,00 (versão 7); agora é R$ 33,00. \
                 Combo foi desativado depois da versão 7 do catálogo."
            )
        );

        // Produto que saiu do catálogo e opção removida.
        let mut atual = catalogo();
        atual.grupos[1].opcoes.remove(0);
        atual.produtos.remove(3);
        assert_eq!(
            revisao(&atual, 7, &itens).as_deref(),
            Some(
                "Opção de X-Salada saiu do catálogo depois da versão 7. \
                 Combo foi desativado depois da versão 7 do catálogo."
            )
        );
    }

    #[test]
    fn venda_que_confere_volta_com_opcoes_e_preco_congelados() {
        let mut lanche = item(1, 3200, vec![100, 110, 111]);
        lanche.observacao = Some("  sem tomate ".to_string());
        lanche.quantidade = 2;
        let itens = conferir(&catalogo(), &venda(vec![lanche, item(4, 3900, vec![])], 10300)).unwrap();
        assert_eq!(itens[0].preco_centavos, 3200);
        assert_eq!(itens[0].observacao.as_deref(), Some("sem tomate"));
        assert_eq!(
            itens[0]
                .opcoes
                .iter()
                .map(|opcao| opcao.nome.as_str())
                .collect::<Vec<_>>(),
            ["Ao ponto", "Bacon", "Cebola"]
        );
        assert_eq!(itens[1].inclui, ["1 Refrigerante"]);
    }

    #[test]
    fn comanda_mostra_quantidade_inclui_opcoes_e_observacao() {
        let mut lanche = item(1, 3200, vec![100, 110]);
        lanche.observacao = Some("sem tomate".to_string());
        lanche.quantidade = 2;
        let itens = conferir(&catalogo(), &venda(vec![lanche, item(4, 3900, vec![])], 10300)).unwrap();
        assert_eq!(
            comanda_da_cozinha("A1B2-0001", None, None, &itens),
            "COZINHA - Pedido A1B2-0001\n2x X-Salada\n   Ao ponto\n   + Bacon\n   Obs.: sem tomate\n\
             1x Combo\n   Inclui 1 Refrigerante"
        );
    }

    // H43 CA2 e CA3: cada item vai para a estação da categoria; sem estação, para a padrão; cada grupo
    // só com os próprios itens.
    #[test]
    fn separa_os_itens_pela_estacao_da_categoria() {
        let itens = conferir(
            &catalogo(),
            &venda(
                vec![
                    item(1, 2800, vec![100]),
                    item(4, 3900, vec![]),
                    item(1, 2800, vec![100]),
                ],
                9500,
            ),
        )
        .unwrap();
        // Produto 1 na estação 10 (chapa); produto 4 sem estação, vai para a padrão (20).
        let grupos = separar_por_estacao(&itens, |produto| (produto == 1).then_some(10), Some(20));
        assert_eq!(grupos.len(), 2);
        assert_eq!(grupos[0].0, Some(10));
        assert!(grupos[0].1.iter().all(|item| item.produto_id == 1));
        assert_eq!(grupos[0].1.len(), 2);
        assert_eq!(grupos[1].0, Some(20));
        assert_eq!(grupos[1].1.len(), 1);
        assert_eq!(grupos[1].1[0].produto_id, 4);

        // Sem estação padrão, o que não tem estação fica num grupo sem estação.
        let sem_padrao = separar_por_estacao(&itens, |produto| (produto == 1).then_some(10), None);
        assert_eq!(sem_padrao[1].0, None);
    }

    // H43 CA4: a comanda traz a estação, o pedido, a mesa/comanda e as observações.
    #[test]
    fn comanda_da_estacao_traz_estacao_pedido_mesa_e_observacao() {
        let mut lanche = item(1, 2800, vec![100]);
        lanche.observacao = Some("sem cebola".to_string());
        let itens = conferir(&catalogo(), &venda(vec![lanche], 2800)).unwrap();
        assert_eq!(
            comanda_da_cozinha("A1B2-0002", Some("Chapa"), Some("Mesa 4"), &itens),
            "CHAPA - Pedido A1B2-0002\nMesa/comanda: Mesa 4\n1x X-Salada\n   Ao ponto\n   Obs.: sem cebola"
        );
    }

    #[test]
    fn obrigatoria_faltando_rejeita() {
        let erro = conferir(&catalogo(), &venda(vec![item(1, 2800, vec![])], 2800)).unwrap_err();
        assert!(erro.starts_with("X-Salada:"), "{erro}");
    }

    #[test]
    fn preco_ou_total_diferente_do_catalogo_rejeita() {
        let erro = conferir(&catalogo(), &venda(vec![item(1, 2800, vec![100, 110])], 2800)).unwrap_err();
        assert!(erro.contains("R$ 32,00"), "{erro}");
        let erro = conferir(&catalogo(), &venda(vec![item(2, 700, vec![])], 1)).unwrap_err();
        assert!(erro.starts_with("Total não confere"), "{erro}");
    }

    #[test]
    fn indisponivel_opcao_de_outro_produto_ou_produto_fora_da_versao_rejeitam() {
        assert!(
            conferir(&catalogo(), &venda(vec![item(3, 1600, vec![])], 1600))
                .unwrap_err()
                .contains("indisponível")
        );
        assert!(
            conferir(&catalogo(), &venda(vec![item(2, 700, vec![110])], 700))
                .unwrap_err()
                .contains("não é de Refrigerante")
        );
        assert!(
            conferir(&catalogo(), &venda(vec![item(99, 700, vec![])], 700))
                .unwrap_err()
                .contains("versão 7")
        );
    }
}
