use crate::comum;

use app::models::{Perfil, Vinculo};
use app::tenant::{em_loja, na_plataforma};
use comum::*;
use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::model::create;
use laravel::testing::prelude::*;

// CA1: papéis separados para dono das tabelas, loja e plataforma.
#[laravel::test]
async fn os_papeis_da_aplicacao_sao_separados_do_dono_das_tabelas(_app: Application) -> laravel::Result<()> {
    let papeis = db::query!(
        "SELECT rolname::text AS nome, rolsuper, rolbypassrls, rolinherit
         FROM pg_roles WHERE rolname IN ('lancheiro_app_loja', 'lancheiro_app_plataforma') ORDER BY 1"
    )
    .select()
    .await?;
    assert_eq!(papeis.len(), 2);
    for papel in &papeis {
        assert!(!papel.try_get::<bool>("rolsuper")?);
        assert!(!papel.try_get::<bool>("rolbypassrls")?);
        assert!(!papel.try_get::<bool>("rolinherit")?);
    }

    let tabelas_dos_papeis = db::query!(
        "SELECT count(*) FROM pg_tables
         WHERE schemaname = 'public' AND tableowner IN ('lancheiro_app_loja', 'lancheiro_app_plataforma')"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(
        tabelas_dos_papeis,
        Some(0),
        "as tabelas pertencem ao papel das migrations"
    );

    let loja = criar_loja("Lancheria do Zé").await?;
    let erro = em_loja(loja.id, async |tx| {
        db::query!(
            tx,
            "INSERT INTO lojas (nome, created_at, updated_at) VALUES ('Outra', now(), now())"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
    .expect_err("o papel de loja não cria lojas");
    assert!(erro.to_string().contains("permission denied"), "{erro}");

    Ok(())
}

// CA2: toda tabela com tenant_id tem RLS habilitada, forçada e com a política da loja atual.
#[laravel::test]
async fn toda_tabela_com_tenant_tem_rls_forcada(_app: Application) -> laravel::Result<()> {
    let tabelas = tabelas_com_tenant().await?;
    assert!(tabelas.contains(&"perfis".to_string()));
    assert!(tabelas.contains(&"vinculos_loja_usuario".to_string()));

    let desprotegidas = db::query!(
        "SELECT c.relname::text AS nome
         FROM pg_class c
         JOIN pg_namespace n ON n.oid = c.relnamespace
         JOIN pg_attribute a ON a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped
         WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p')
           AND NOT (
               c.relrowsecurity AND c.relforcerowsecurity
               AND EXISTS (
                   SELECT 1 FROM pg_policies p
                   WHERE p.schemaname = 'public' AND p.tablename = c.relname AND p.policyname = 'loja_atual'
                     AND p.qual = '(tenant_id = loja_atual())' AND p.with_check = '(tenant_id = loja_atual())'
               )
           )"
    )
    .select()
    .await?;
    let nomes: Vec<String> = desprotegidas
        .iter()
        .map(|l| l.try_get("nome"))
        .collect::<Result<_, _>>()?;

    assert!(nomes.is_empty(), "tabelas de loja sem RLS forçada: {nomes:?}");

    // Nenhuma política a mais abre a tabela: `loja_atual` é só do papel de loja, e a única exceção
    // declarada é a da plataforma em vínculos (CA5).
    let politicas = db::query!(
        "SELECT p.tablename::text || '.' || p.policyname::text || ' ' || p.permissive::text || ' ' || p.roles::text AS politica
         FROM pg_policies p
         JOIN pg_class c ON c.relname = p.tablename
         JOIN pg_namespace n ON n.oid = c.relnamespace AND n.nspname = p.schemaname
         JOIN pg_attribute a ON a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped
         WHERE p.schemaname = 'public'
         ORDER BY 1"
    )
    .select()
    .await?;
    let politicas: Vec<String> = politicas
        .iter()
        .map(|l| l.try_get("politica"))
        .collect::<Result<_, _>>()?;
    let mut esperadas: Vec<String> = tabelas
        .iter()
        .map(|tabela| format!("{tabela}.loja_atual PERMISSIVE {{lancheiro_app_loja}}"))
        .collect();
    esperadas.push("vinculos_loja_usuario.plataforma PERMISSIVE {lancheiro_app_plataforma}".into());
    // Cadastro de loja (D-26): a plataforma insere perfis e configuração, sem poder ler.
    for tabela in ["perfis", "configuracoes_loja"] {
        esperadas.push(format!(
            "{tabela}.plataforma_cria PERMISSIVE {{lancheiro_app_plataforma}}"
        ));
        let comando = db::query!(
            "SELECT cmd::text FROM pg_policies WHERE tablename = {tabela} AND policyname = 'plataforma_cria'"
        )
        .scalar::<String>()
        .await?;
        assert_eq!(comando.as_deref(), Some("INSERT"), "{tabela}");
        // Só na loja que o cadastro marcou na própria transação, nunca em qualquer loja.
        let checagem = db::query!(
            "SELECT with_check FROM pg_policies WHERE tablename = {tabela} AND policyname = 'plataforma_cria'"
        )
        .scalar::<String>()
        .await?
        .unwrap_or_default();
        assert!(checagem.contains("app.loja_em_criacao"), "{tabela}: {checagem}");
    }
    // Ficha da loja (H151, D-106): a plataforma lê só o nome dos perfis, para mostrar quem trabalha na loja.
    esperadas.push("perfis.plataforma_le PERMISSIVE {lancheiro_app_plataforma}".into());
    let comando =
        db::query!("SELECT cmd::text FROM pg_policies WHERE tablename = 'perfis' AND policyname = 'plataforma_le'")
            .scalar::<String>()
            .await?;
    assert_eq!(comando.as_deref(), Some("SELECT"));
    esperadas.sort();
    assert_eq!(politicas, esperadas);

    Ok(())
}

// CA3: sem loja ativa, a consulta de loja falha.
#[laravel::test]
async fn consulta_de_loja_sem_loja_ativa_falha(_app: Application) -> laravel::Result<()> {
    let erro = erro_como_loja_sem_tenant("SELECT * FROM perfis").await;
    assert!(erro.contains("app.current_tenant_id"), "{erro}");

    let loja = criar_loja("Lancheria do Zé").await?;
    criar_perfil(loja.id, "Caixa").await?;

    // A loja não continua valendo depois que em_loja termina.
    let erro = erro_como_loja_sem_tenant("SELECT * FROM perfis").await;
    assert!(erro.contains("invalid input syntax for type bigint"), "{erro}");

    // O dono das tabelas, sem papel de loja, não enxerga nenhuma linha (RLS forçada).
    let visiveis = db::transaction(async |_| Perfil::query().count().await).await?;
    assert_eq!(visiveis, 0);

    Ok(())
}

// CA5: o papel de plataforma lê vínculos de todas as lojas e não lê outras tabelas de loja.
#[laravel::test]
async fn a_plataforma_le_vinculos_e_nao_le_outras_tabelas_de_loja(_app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario().await?;
    let usuario_id = usuario.id as i64;
    for nome in ["Lancheria do Zé", "Hamburgueria Centro"] {
        let loja = criar_loja(nome).await?;
        let perfil = criar_perfil(loja.id, "Contador").await?;
        em_loja(loja.id, async |_| {
            create!(Vinculo {
                tenant_id: loja.id,
                usuario_id: usuario_id,
                perfil_id: perfil.id,
            })
            .await
        })
        .await?;
    }

    let vinculos = na_plataforma(async |_| {
        Vinculo::query()
            .filter(Vinculo::usuario_id.eq(usuario_id))
            .count()
            .await
    })
    .await?;
    assert_eq!(vinculos, 2);

    for tabela in tabelas_com_tenant().await? {
        if tabela == "vinculos_loja_usuario" {
            continue;
        }
        let sql = format!("SELECT * FROM {tabela}");
        let erro = na_plataforma(async |tx| {
            tx.query(AssertSqlSafe(sql)).select().await?;
            Ok(())
        })
        .await
        .expect_err("a plataforma não lê tabelas de loja além de vínculos");
        assert!(erro.to_string().contains("permission denied"), "{tabela}: {erro}");
    }

    Ok(())
}

// O papel de loja só altera as colunas de autenticação de users (login e logout do framework).
#[laravel::test]
async fn o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios(_app: Application) -> laravel::Result<()> {
    let usuario = criar_usuario().await?;
    let id = usuario.id as i64;

    db::transaction(async |tx| {
        db::query!(tx, "SET LOCAL ROLE lancheiro_app_loja").statement().await?;
        db::query!(
            tx,
            "UPDATE users SET remember_token = 'novo', updated_at = now() WHERE id = {id}"
        )
        .update()
        .await?;
        db::query!(tx, "SET LOCAL ROLE NONE").statement().await?;
        Ok(())
    })
    .await?;

    let erro = db::transaction(async |tx| {
        db::query!(tx, "SET LOCAL ROLE lancheiro_app_loja").statement().await?;
        db::query!(tx, "UPDATE users SET email = 'outro@lancheria.test' WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    })
    .await
    .expect_err("o papel de loja não troca o e-mail");
    assert!(erro.to_string().contains("permission denied"), "{erro}");

    Ok(())
}

// H145 CA1: com loja ativa, o papel de loja só enxerga quem tem vínculo nela (nem o hash de senha
// de outra loja). CA2: sessão e cache ficam fora do papel de loja.
#[laravel::test]
async fn a_loja_so_enxerga_as_pessoas_dela_e_nao_le_sessao_nem_cache(_app: Application) -> laravel::Result<()> {
    let zé = criar_usuario().await?;
    let centro = criar_usuario().await?;
    let mut lojas = Vec::new();
    for (nome, usuario) in [
        ("Lancheria do Zé", zé.id as i64),
        ("Hamburgueria Centro", centro.id as i64),
    ] {
        let loja = criar_loja(nome).await?;
        let perfil = criar_perfil(loja.id, "Caixa").await?;
        em_loja(loja.id, async |_| {
            create!(Vinculo {
                tenant_id: loja.id,
                usuario_id: usuario,
                perfil_id: perfil.id,
            })
            .await
        })
        .await?;
        lojas.push(loja.id);
    }

    let (do_ze, de_fora) = (zé.id as i64, centro.id as i64);
    let vistos = em_loja(lojas[0], async |tx| {
        let proprio = db::query!(tx, "SELECT count(*) FROM users WHERE id = {do_ze}")
            .scalar::<i64>()
            .await?;
        let senha_de_fora = db::query!(tx, "SELECT password FROM users WHERE id = {de_fora}")
            .select_as::<(String,)>()
            .await?;
        Ok((proprio, senha_de_fora.len()))
    })
    .await?;
    assert_eq!(vistos, (Some(1), 0));

    for tabela in ["sessions", "cache", "cache_locks"] {
        let sql = format!("SELECT * FROM {tabela}");
        let erro = em_loja(lojas[0], async |tx| {
            tx.query(AssertSqlSafe(sql)).select().await?;
            Ok(())
        })
        .await
        .expect_err("o papel de loja não lê sessão nem cache");
        assert!(erro.to_string().contains("permission denied"), "{tabela}: {erro}");
    }

    Ok(())
}
