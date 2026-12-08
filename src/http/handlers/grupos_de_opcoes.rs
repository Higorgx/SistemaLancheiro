//! Grupos de opções de um produto, salvos junto com as opções (H28, RF-03, D-31).

use laravel::db::{self, AnyTransaction};
use laravel::http::Request;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidatesRequest, invalid};

use crate::acesso::{autorizar, exigir, loja_ativa};
use crate::catalogo::{self, GrupoParaConferir};
use crate::http::handlers::produtos;
use crate::models::User;
use crate::permissoes::Permissao;
use crate::tenant::em_loja;
use laravel::auth::Authenticated;

#[laravel::input]
pub struct DadosDoGrupo {
    #[validate(
        required.message("Informe o nome do grupo."),
        max_length(60).message("Use no máximo 60 caracteres.")
    )]
    nome: String,
    #[validate(min_value(0).message("O mínimo não pode ser negativo."))]
    minimo: i16,
    #[validate(min_value(1).message("O máximo é pelo menos 1."))]
    maximo: i16,
    #[validate(max_items(30).message("Use no máximo 30 opções."))]
    opcoes: Option<Vec<DadosDaOpcao>>,
}

#[laravel::input]
pub struct DadosDaOpcao {
    /// Opção que já existe; vazio cria uma nova.
    id: Option<i64>,
    #[validate(
        required.message("Informe o nome da opção."),
        max_length(60).message("Use no máximo 60 caracteres.")
    )]
    nome: String,
    #[validate(min_value(0).message("O preço não pode ser negativo."))]
    preco_centavos: i64,
    /// Produto que a opção põe no combo (D-32). Só vale em grupo de combo, onde é obrigatório.
    produto_id: Option<i64>,
}

/// Opção pronta para gravar: em combo, o nome vem do produto escolhido.
struct OpcaoConferida {
    id: Option<i64>,
    nome: String,
    preco_centavos: i64,
    produto_id: Option<i64>,
}

impl ValidatesRequest for DadosDoGrupo {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        autorizar(request, Permissao::ProdutosEditar).await
    }
}

enum Recusa {
    NaoAchou,
    /// Opção de combo sem produto, com produto de outra loja ou com outro combo.
    ProdutoDoCombo,
    /// Excluir o grupo deixaria o combo disponível sem item nem escolha.
    ComboVazio,
    /// Produto disponível não fica com grupo inválido (D-31).
    Invalido(String),
    NomeRepetido,
}

impl DadosDoGrupo {
    fn para_conferir(&self) -> GrupoParaConferir {
        GrupoParaConferir {
            nome: self.nome.trim().to_string(),
            minimo: self.minimo,
            maximo: self.maximo,
            opcoes: self.opcoes.as_ref().map_or(0, Vec::len),
        }
    }
}

/// Confere as opções antes de gravar. Em combo, cada opção aponta para um produto comum da loja,
/// e o nome da opção é o do produto; fora de combo, a opção não aponta para produto.
async fn conferir_opcoes(
    tx: &mut AnyTransaction<'_>,
    combo: bool,
    opcoes: &[DadosDaOpcao],
) -> laravel::Result<Result<Vec<OpcaoConferida>, Recusa>> {
    let mut conferidas = Vec::with_capacity(opcoes.len());
    for opcao in opcoes {
        let (nome, produto_id) = match (combo, opcao.produto_id) {
            (false, _) => (opcao.nome.trim().to_string(), None),
            (true, None) => return Ok(Err(Recusa::ProdutoDoCombo)),
            (true, Some(produto_id)) => {
                let nome = db::query!(tx, "SELECT nome FROM produtos WHERE id = {produto_id} AND NOT combo")
                    .scalar::<String>()
                    .await?;
                let Some(nome) = nome else {
                    return Ok(Err(Recusa::ProdutoDoCombo));
                };
                (nome, Some(produto_id))
            }
        };
        conferidas.push(OpcaoConferida {
            id: opcao.id,
            nome,
            preco_centavos: opcao.preco_centavos,
            produto_id,
        });
    }
    Ok(Ok(conferidas))
}

/// Grava as opções do grupo: atualiza as que vieram com id, cria as novas e apaga as que saíram.
async fn gravar_opcoes(
    tx: &mut AnyTransaction<'_>,
    loja: i64,
    grupo_id: i64,
    opcoes: &[OpcaoConferida],
) -> laravel::Result<()> {
    let mantidas: Vec<i64> = opcoes.iter().filter_map(|opcao| opcao.id).collect();
    let mantidas = serde_json::to_string(&mantidas)?;
    db::query!(
        tx,
        "DELETE FROM opcoes WHERE grupo_id = {grupo_id}
         AND id NOT IN (SELECT jsonb_array_elements_text(CAST({mantidas} AS jsonb))::bigint)"
    )
    .delete()
    .await?;
    for (ordem, opcao) in opcoes.iter().enumerate() {
        let (ordem, nome, preco, produto) = (ordem as i32, &opcao.nome, opcao.preco_centavos, opcao.produto_id);
        match opcao.id {
            Some(id) => {
                db::query!(
                    tx,
                    "UPDATE opcoes SET nome = {nome}, preco_centavos = {preco}, produto_id = {produto}, ordem = {ordem},
                            updated_at = now()
                     WHERE id = {id} AND grupo_id = {grupo_id}"
                )
                .update()
                .await?;
            }
            None => {
                db::query!(
                    tx,
                    "INSERT INTO opcoes (tenant_id, grupo_id, nome, preco_centavos, produto_id, ordem, created_at, updated_at)
                     VALUES ({loja}, {grupo_id}, {nome}, {preco}, {produto}, {ordem}, now(), now())"
                )
                .insert()
                .await?;
            }
        }
    }
    Ok(())
}

fn recusar(recusa: Recusa) -> laravel::Result<Redirect> {
    match recusa {
        Recusa::NaoAchou => laravel::abort!(404),
        Recusa::ProdutoDoCombo => {
            invalid!(opcoes => "Cada escolha do combo precisa de um produto desta loja que não seja combo.")
        }
        Recusa::ComboVazio => {
            invalid!(grupo => "O combo está disponível e ficaria sem itens nem escolhas. Deixe-o indisponível antes.")
        }
        Recusa::Invalido(motivo) => invalid!(minimo => format!(
            "O produto está disponível e ficaria com este grupo inválido. {motivo} Corrija ou deixe o produto indisponível antes."
        )),
        Recusa::NomeRepetido => invalid!(nome => "Este produto já tem um grupo com esse nome."),
    }
}

pub async fn store(Params(produto_id): Params<i64>, Valid(dados): Valid<DadosDoGrupo>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let resultado = em_loja(loja, async |tx| {
        let linha = db::query!(tx, "SELECT disponivel, combo FROM produtos WHERE id = {produto_id}")
            .select()
            .await?;
        let Some(linha) = linha.first() else {
            return Ok(Err(Recusa::NaoAchou));
        };
        let (disponivel, combo) = (linha.try_get::<bool>("disponivel")?, linha.try_get::<bool>("combo")?);
        if disponivel && let Some(motivo) = catalogo::problemas(&[dados.para_conferir()]).into_iter().next() {
            return Ok(Err(Recusa::Invalido(motivo)));
        }
        let opcoes = match conferir_opcoes(tx, combo, dados.opcoes.as_deref().unwrap_or_default()).await? {
            Ok(opcoes) => opcoes,
            Err(recusa) => return Ok(Err(recusa)),
        };
        let (nome, minimo, maximo) = (dados.nome.trim().to_string(), dados.minimo, dados.maximo);
        let grupo_id = db::query!(
            tx,
            "INSERT INTO grupos_de_opcoes (tenant_id, produto_id, nome, minimo, maximo, ordem, created_at, updated_at)
             VALUES ({loja}, {produto_id}, {nome}, {minimo}, {maximo},
                     (SELECT coalesce(max(ordem) + 1, 0) FROM grupos_de_opcoes WHERE produto_id = {produto_id}), now(), now())
             RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("grupo sem id"))?;
        gravar_opcoes(tx, loja, grupo_id, &opcoes).await?;
        Ok(Ok(()))
    })
    .await;
    match resultado {
        Err(erro) if db::is_unique_violation(&erro) => return recusar(Recusa::NomeRepetido),
        Err(erro) => return Err(erro),
        Ok(Err(recusa)) => return recusar(recusa),
        Ok(Ok(())) => {}
    }

    inertia::flash("aviso", format!("Grupo {} criado.", dados.nome.trim()))?;
    Ok(redirect!(produtos::edit, produto_id))
}

pub async fn update(Params(grupo_id): Params<i64>, Valid(dados): Valid<DadosDoGrupo>) -> laravel::Result<Redirect> {
    let loja = loja_ativa()?;
    let resultado = em_loja(loja, async |tx| {
        let linha = db::query!(
            tx,
            "SELECT g.produto_id, p.disponivel, p.combo FROM grupos_de_opcoes g JOIN produtos p ON p.id = g.produto_id
             WHERE g.id = {grupo_id}"
        )
        .select()
        .await?;
        let Some(linha) = linha.first() else {
            return Ok(Err(Recusa::NaoAchou));
        };
        let (produto_id, disponivel, combo) = (
            linha.try_get::<i64>("produto_id")?,
            linha.try_get::<bool>("disponivel")?,
            linha.try_get::<bool>("combo")?,
        );
        if disponivel && let Some(motivo) = catalogo::problemas(&[dados.para_conferir()]).into_iter().next() {
            return Ok(Err(Recusa::Invalido(motivo)));
        }
        let opcoes = match conferir_opcoes(tx, combo, dados.opcoes.as_deref().unwrap_or_default()).await? {
            Ok(opcoes) => opcoes,
            Err(recusa) => return Ok(Err(recusa)),
        };
        let (nome, minimo, maximo) = (dados.nome.trim().to_string(), dados.minimo, dados.maximo);
        db::query!(
            tx,
            "UPDATE grupos_de_opcoes SET nome = {nome}, minimo = {minimo}, maximo = {maximo}, updated_at = now()
             WHERE id = {grupo_id} AND tenant_id = {loja}"
        )
        .update()
        .await?;
        gravar_opcoes(tx, loja, grupo_id, &opcoes).await?;
        Ok(Ok(produto_id))
    })
    .await;
    let produto_id = match resultado {
        Err(erro) if db::is_unique_violation(&erro) => return recusar(Recusa::NomeRepetido),
        Err(erro) => return Err(erro),
        Ok(Err(recusa)) => return recusar(recusa),
        Ok(Ok(produto_id)) => produto_id,
    };

    inertia::flash("aviso", format!("Grupo {} salvo.", dados.nome.trim()))?;
    Ok(redirect!(produtos::edit, produto_id))
}

/// Tirar um grupo não invalida produto comum; só o combo disponível não pode ficar vazio (D-32).
pub async fn destroy(usuario: Authenticated<User>, Params(grupo_id): Params<i64>) -> laravel::Result<Redirect> {
    exigir(usuario.id, Permissao::ProdutosEditar).await?;
    let loja = loja_ativa()?;
    let resultado = em_loja(loja, async |tx| {
        let ficaria_vazio = db::query!(
            tx,
            "SELECT p.combo AND p.disponivel
                    AND NOT EXISTS (SELECT 1 FROM itens_do_combo i WHERE i.combo_id = p.id)
                    AND NOT EXISTS (SELECT 1 FROM grupos_de_opcoes o WHERE o.produto_id = p.id AND o.id <> g.id)
             FROM grupos_de_opcoes g JOIN produtos p ON p.id = g.produto_id WHERE g.id = {grupo_id}"
        )
        .scalar::<bool>()
        .await?;
        match ficaria_vazio {
            None => return Ok(Err(Recusa::NaoAchou)),
            Some(true) => return Ok(Err(Recusa::ComboVazio)),
            Some(false) => {}
        }
        let produto_id = db::query!(
            tx,
            "DELETE FROM grupos_de_opcoes WHERE id = {grupo_id} AND tenant_id = {loja} RETURNING produto_id"
        )
        .scalar::<i64>()
        .await?;
        Ok(produto_id.ok_or(Recusa::NaoAchou))
    })
    .await?;
    let produto_id = match resultado {
        Ok(produto_id) => produto_id,
        Err(recusa) => return recusar(recusa),
    };

    inertia::flash("aviso", "Grupo excluído.")?;
    Ok(redirect!(produtos::edit, produto_id))
}
