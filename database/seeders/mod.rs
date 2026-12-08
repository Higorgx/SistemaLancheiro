use laravel::config::app::Environment;
use laravel::db::{self, seeder};
use laravel::model::create;

use crate::models::{Loja, Modelo, PERFIS_PADRAO, Perfil, User};
use crate::tenant::{em_loja, na_plataforma};

/// Senha de todos os usuários de demonstração.
pub const SENHA_DEMONSTRACAO: &str = "lancheiro123";

/// Pessoas de cada loja, na ordem de `PERFIS_PADRAO` sem o contador (docs/design.md: nome de pessoa, não de cargo).
const PESSOAS: [(&str, &str, [&str; 3]); 2] = [
    (
        "Lancheria do Zé",
        "lancheriadoze.test",
        ["José Almeida", "Ana Souza", "Bruno Lima"],
    ),
    (
        "Hamburgueria Centro",
        "hamburgueriacentro.test",
        ["Marina Costa", "Rafael Nunes", "Júlia Martins"],
    ),
];

/// Senha pública e loja achada pelo nome: em produção o seeder criaria logins de demonstração numa
/// loja real com o mesmo nome.
pub fn recusar_em_producao(ambiente: &Environment) -> laravel::Result<()> {
    if ambiente.is_production() {
        return Err(laravel::Error::msg(
            "dados de demonstração não rodam em produção (APP_ENV=production)",
        ));
    }
    Ok(())
}

/// Dados de demonstração: duas lojas, um usuário por perfil em cada uma e o mesmo contador nas duas.
/// Pode rodar de novo sem duplicar nada.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    recusar_em_producao(&laravel::config().app.env)?;
    let contador = usuario("Carla Mendes", "contador@lancheiro.test").await?;

    for (nome_loja, dominio, nomes) in PESSOAS {
        let loja = loja(nome_loja).await?;
        configuracao(loja).await?;
        for (indice, (chave, nome_perfil)) in PERFIS_PADRAO.into_iter().enumerate() {
            let perfil = perfil(loja, chave, nome_perfil).await?;
            let pessoa = if chave == "contador" {
                contador.clone()
            } else {
                usuario(nomes[indice], &format!("{chave}@{dominio}")).await?
            };
            vincular(loja, pessoa.id as i64, perfil).await?;
        }
        if nome_loja == "Lancheria do Zé" {
            cardapio(loja).await?;
        }
    }

    Ok(())
}

async fn usuario(nome: &str, email: &str) -> laravel::Result<User> {
    if let Some(existente) = User::query().filter(User::email.eq(email)).first().await? {
        // Quem já tinha os dados antigos ("Vendedor da ...") passa a ter nome de pessoa.
        let id = existente.id as i64;
        na_plataforma(async |tx| {
            db::query!(tx, "UPDATE users SET name = {nome} WHERE id = {id} AND name <> {nome}")
                .update()
                .await
        })
        .await?;
        return Ok(existente);
    }
    create!(User {
        name: nome,
        email: email,
        email_verified_at: laravel::now(),
        password: SENHA_DEMONSTRACAO,
    })
    .await
}

async fn loja(nome: &str) -> laravel::Result<i64> {
    let nome = nome.to_string();
    na_plataforma(async move |_| {
        if let Some(existente) = Loja::query().filter(Loja::nome.eq(&nome)).first().await? {
            return Ok(existente.id);
        }
        Ok(create!(Loja { nome: nome }).await?.id)
    })
    .await
}

async fn perfil(loja: i64, chave: &str, nome: &str) -> laravel::Result<i64> {
    em_loja(loja, async |_| {
        if let Some(existente) = Perfil::query().filter(Perfil::chave.eq(chave)).first().await? {
            return Ok(existente.id);
        }
        Ok(create!(Perfil {
            tenant_id: loja,
            nome: nome,
            chave: chave,
        })
        .await?
        .id)
    })
    .await
}

async fn vincular(loja: i64, usuario_id: i64, perfil_id: i64) -> laravel::Result<()> {
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO vinculos_loja_usuario (tenant_id, usuario_id, perfil_id, created_at, updated_at)
             VALUES ({loja}, {usuario_id}, {perfil_id}, now(), now())
             ON CONFLICT (tenant_id, usuario_id) DO NOTHING"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
}

/// Lojas de demonstração usam o modelo mais completo, para mostrar todos os módulos.
async fn configuracao(loja: i64) -> laravel::Result<()> {
    let modulos = serde_json::to_string(&Modelo::HamburgueriaCompleta.modulos())?;
    em_loja(loja, async |tx| {
        db::query!(
            tx,
            "INSERT INTO configuracoes_loja (tenant_id, modelo, modulos, created_at, updated_at)
             VALUES ({loja}, 'hamburgueria_completa', CAST({modulos} AS jsonb), now(), now())
             ON CONFLICT (tenant_id) DO NOTHING"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
}

/// Categorias do cardápio de exemplo da Lancheria do Zé (D-22). Cresce a cada história da Fase 3.
pub const CATEGORIAS_DO_ZE: [&str; 4] = ["Lanches", "Porções", "Bebidas", "Sobremesas"];

/// Produtos de exemplo: categoria, nome, preço em centavos e se está disponível.
pub const PRODUTOS_DO_ZE: [(&str, &str, i64, bool); 9] = [
    ("Lanches", "X-Burger", 2500, true),
    ("Lanches", "X-Salada", 2800, true),
    ("Lanches", "X-Bacon", 3200, true),
    ("Porções", "Batata frita", 2200, true),
    ("Porções", "Onion rings", 2400, true),
    ("Bebidas", "Refrigerante lata", 700, true),
    ("Bebidas", "Suco natural", 900, true),
    ("Sobremesas", "Pudim", 1000, true),
    ("Sobremesas", "Milkshake", 1600, false),
];

/// Grupos de opções de exemplo: produto, grupo, mínimo, máximo e opções com preço em centavos.
pub const GRUPOS_DO_ZE: [(&str, &str, i16, i16, &[(&str, i64)]); 2] = [
    (
        "X-Salada",
        "Ponto da carne",
        1,
        1,
        &[("Mal passada", 0), ("Ao ponto", 0), ("Bem passada", 0)],
    ),
    (
        "X-Salada",
        "Adicionais",
        0,
        3,
        &[("Bacon", 400), ("Ovo", 300), ("Cebola", 0)],
    ),
];

/// Combo de exemplo (D-32): nome, categoria, preço, itens fixos e a escolha da bebida.
pub const COMBO_DO_ZE: (&str, &str, i64, &[&str], (&str, &[(&str, i64)])) = (
    "Combo X-Burger",
    "Lanches",
    3900,
    &["X-Burger", "Batata frita"],
    ("Bebida", &[("Refrigerante lata", 0), ("Suco natural", 200)]),
);

async fn cardapio(loja: i64) -> laravel::Result<()> {
    em_loja(loja, async |tx| {
        for (ordem, nome) in CATEGORIAS_DO_ZE.into_iter().enumerate() {
            let ordem = ordem as i32;
            db::query!(
                tx,
                "INSERT INTO categorias (tenant_id, nome, ordem, created_at, updated_at)
                 VALUES ({loja}, {nome}, {ordem}, now(), now())
                 ON CONFLICT (tenant_id, nome) DO NOTHING"
            )
            .insert()
            .await?;
        }
        for (categoria, nome, preco, disponivel) in PRODUTOS_DO_ZE {
            db::query!(
                tx,
                "INSERT INTO produtos (tenant_id, categoria_id, nome, preco_centavos, disponivel, created_at, updated_at)
                 SELECT {loja}, id, {nome}, {preco}, {disponivel}, now(), now() FROM categorias WHERE nome = {categoria}
                 ON CONFLICT (tenant_id, nome) DO NOTHING"
            )
            .insert()
            .await?;
        }
        for (produto, grupo, minimo, maximo, opcoes) in GRUPOS_DO_ZE {
            // Só cria as opções quando o grupo é novo: rodar de novo não duplica nada.
            let criado = db::query!(
                tx,
                "INSERT INTO grupos_de_opcoes (tenant_id, produto_id, nome, minimo, maximo, created_at, updated_at)
                 SELECT {loja}, id, {grupo}, {minimo}, {maximo}, now(), now() FROM produtos WHERE nome = {produto}
                 ON CONFLICT (tenant_id, produto_id, nome) DO NOTHING
                 RETURNING id"
            )
            .scalar::<i64>()
            .await?;
            let Some(grupo_id) = criado else { continue };
            for (ordem, &(nome, preco)) in opcoes.iter().enumerate() {
                let ordem = ordem as i32;
                db::query!(
                    tx,
                    "INSERT INTO opcoes (tenant_id, grupo_id, nome, preco_centavos, ordem, created_at, updated_at)
                     VALUES ({loja}, {grupo_id}, {nome}, {preco}, {ordem}, now(), now())"
                )
                .insert()
                .await?;
            }
        }
        combo(tx, loja).await
    })
    .await
}

async fn combo(tx: &mut db::AnyTransaction<'_>, loja: i64) -> laravel::Result<()> {
    let (nome, categoria, preco, fixos, (escolha, bebidas)) = COMBO_DO_ZE;
    let criado = db::query!(
        tx,
        "INSERT INTO produtos (tenant_id, categoria_id, nome, preco_centavos, disponivel, combo, created_at, updated_at)
         SELECT {loja}, id, {nome}, {preco}, true, true, now(), now() FROM categorias WHERE nome = {categoria}
         ON CONFLICT (tenant_id, nome) DO NOTHING
         RETURNING id"
    )
    .scalar::<i64>()
    .await?;
    // Itens e escolha só no combo novo: rodar de novo não duplica nada.
    let Some(combo_id) = criado else { return Ok(()) };
    for (ordem, &produto) in fixos.iter().enumerate() {
        let ordem = ordem as i32;
        db::query!(
            tx,
            "INSERT INTO itens_do_combo (tenant_id, combo_id, produto_id, ordem, created_at, updated_at)
             SELECT {loja}, {combo_id}, id, {ordem}, now(), now() FROM produtos WHERE nome = {produto}"
        )
        .insert()
        .await?;
    }
    let grupo_id = db::query!(
        tx,
        "INSERT INTO grupos_de_opcoes (tenant_id, produto_id, nome, minimo, maximo, created_at, updated_at)
         VALUES ({loja}, {combo_id}, {escolha}, 1, 1, now(), now()) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::Error::msg("grupo do combo sem id"))?;
    for (ordem, &(produto, acrescimo)) in bebidas.iter().enumerate() {
        let ordem = ordem as i32;
        db::query!(
            tx,
            "INSERT INTO opcoes (tenant_id, grupo_id, nome, preco_centavos, produto_id, ordem, created_at, updated_at)
             SELECT {loja}, {grupo_id}, nome, {acrescimo}, id, {ordem}, now(), now() FROM produtos WHERE nome = {produto}"
        )
        .insert()
        .await?;
    }
    Ok(())
}
