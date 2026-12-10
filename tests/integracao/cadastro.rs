//! H16: proprietário cria a conta e, no primeiro acesso, os dados da loja com modelo pronto
//! (RF-01, RN-02, UC-01; conta e loja em duas telas por pedido do usuário, 2026-12-10).

use app::lojas;
use app::models::{ConfiguracaoLoja, Loja, Modelo, Modulos, Perfil, User, Vinculo};
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::hash::Password;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

fn conta(email: &str) -> Vec<(&'static str, &str)> {
    vec![
        ("nome", "José Almeida"),
        ("email", email),
        ("password", "senha-da-loja"),
    ]
}

fn dados_da_loja<'a>(loja: &'a str, modelo: &'a str) -> Vec<(&'static str, &'a str)> {
    vec![
        ("loja", loja),
        ("modelo", modelo),
        ("endereco[cep]", "90010-000"),
        ("endereco[logradouro]", "Rua dos Andradas"),
        ("endereco[numero]", "1000"),
        ("endereco[bairro]", "Centro Histórico"),
        ("endereco[cidade]", "Porto Alegre"),
        ("endereco[uf]", "RS"),
        ("endereco[latitude]", "-30.0277"),
        ("endereco[longitude]", "-51.2287"),
    ]
}

/// Cadastro e, logo depois, os dados da loja, como a pessoa faz nas duas telas.
async fn cadastrar_com_loja(app: &Application, email: &str, loja: &str, modelo: &str) -> TestResponse {
    let sessao = app.post("/cadastro").form(conta(email)).await;
    sessao.assert_redirect_to("/lojas/nova");
    let resposta = app
        .post("/lojas")
        .with_cookies_from(&sessao)
        .form(dados_da_loja(loja, modelo))
        .await;
    resposta.assert_redirect_to("/");
    resposta
}

/// Conta e loja direto pelo código, para os testes de banco.
async fn dono_com_loja(email: &str, nome_loja: &str, modelo: Modelo) -> laravel::Result<(User, Loja)> {
    let senha = Password::from("senha-da-loja".to_string());
    let usuario = lojas::criar_conta("Dono", email, &senha).await?.expect("conta criada");
    let loja = lojas::criar_para(&usuario, nome_loja, modelo).await?;
    Ok((usuario, loja))
}

async fn loja_chamada(nome: &str) -> laravel::Result<Loja> {
    let nome = nome.to_string();
    na_plataforma(async move |_| Loja::query().filter(Loja::nome.eq(&nome)).first().await)
        .await?
        .ok_or_else(|| laravel::Error::msg("loja não encontrada"))
}

async fn totais() -> laravel::Result<(u64, u64)> {
    na_plataforma(async |_| Ok((User::query().count().await?, Loja::query().count().await?))).await
}

// O cadastro pede só nome, e-mail e senha; o primeiro acesso obriga os dados da loja.
#[laravel::test]
async fn cadastro_cria_a_conta_e_o_primeiro_acesso_pede_os_dados_da_loja(app: Application) -> laravel::Result<()> {
    let sessao = app.post("/cadastro").form(conta("Ze@Lancheria.test")).await;
    sessao.assert_redirect_to("/lojas/nova");
    let usuario = User::query()
        .filter(User::email.eq("ze@lancheria.test"))
        .first()
        .await?
        .expect("usuário criado");
    sessao.assert_authenticated_as(&usuario);
    assert_eq!(usuario.name, "José Almeida");
    assert!(laravel::hash::check("senha-da-loja", &usuario.password).await);
    assert_eq!(totais().await?, (1, 0));

    // Sem loja, qualquer tela da loja leva aos dados dela.
    app.get("/")
        .with_cookies_from(&sessao)
        .await
        .assert_redirect_to("/lojas");
    app.get("/lojas")
        .with_cookies_from(&sessao)
        .await
        .assert_redirect_to("/lojas/nova");
    app.get("/lojas/nova")
        .with_cookies_from(&sessao)
        .await
        .assert_inertia()
        .component("Lojas/Create")
        .equals("primeira", true);

    // CA1: loja com identificador público, quatro perfis padrão e vínculo de proprietário.
    let resposta = app
        .post("/lojas")
        .with_cookies_from(&sessao)
        .form(dados_da_loja("Lancheria do Zé", "balcao_mesas"))
        .await;
    resposta.assert_redirect_to("/");
    let loja = loja_chamada("Lancheria do Zé").await?;
    assert!(!loja.public_id.is_nil());
    let usuario_id = usuario.id as i64;
    let (perfis, vinculo) = em_loja(loja.id, async |_| {
        let perfis = Perfil::query().order_by(Perfil::id.asc()).get().await?;
        let vinculo = Vinculo::query()
            .filter(Vinculo::usuario_id.eq(usuario_id))
            .first()
            .await?;
        Ok((perfis, vinculo))
    })
    .await?;
    let chaves: Vec<_> = perfis
        .iter()
        .map(|perfil| perfil.chave.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(chaves, ["proprietario", "gerente", "vendedor", "contador"]);
    let vinculo = vinculo.expect("vínculo criado");
    assert_eq!(vinculo.perfil_id, perfis[0].id);
    assert!(vinculo.ativo);

    // Já entra na loja nova: o painel abre sem passar pela escolha de loja.
    app.get("/").with_cookies_from(&resposta).await.assert_ok();

    Ok(())
}

// CA2: cada modelo aplica a sua configuração inicial.
#[laravel::test]
async fn cada_modelo_aplica_a_configuracao_inicial(app: Application) -> laravel::Result<()> {
    for (indice, (chave, modelo)) in [
        ("so_delivery", Modelo::SoDelivery),
        ("balcao_mesas", Modelo::BalcaoMesas),
        ("hamburgueria_completa", Modelo::HamburgueriaCompleta),
    ]
    .into_iter()
    .enumerate()
    {
        let (email, nome) = (format!("dono{indice}@loja.test"), format!("Loja {indice}"));
        cadastrar_com_loja(&app, &email, &nome, chave).await;

        let loja = loja_chamada(&nome).await?;
        let configuracao = em_loja(loja.id, async |_| ConfiguracaoLoja::query().first().await)
            .await?
            .expect("configuração criada");
        assert_eq!(configuracao.modelo, modelo);
        assert_eq!(configuracao.modulos, modelo.modulos());
    }

    let base = Modulos {
        impressao: true,
        pix: true,
        ..Modulos::default()
    };
    assert_eq!(Modelo::BalcaoMesas.modulos(), Modulos { mesa: true, ..base });
    assert_eq!(
        Modelo::SoDelivery.modulos(),
        Modulos {
            delivery: true,
            cardapio: true,
            whatsapp: true,
            ..base
        }
    );
    assert!(Modelo::HamburgueriaCompleta.modulos().cozinha_por_estacao);
    assert!(!Modelo::HamburgueriaCompleta.modulos().fiscal);

    let sessao = app.post("/cadastro").form(conta("outro@loja.test")).await;
    app.post("/lojas")
        .with_cookies_from(&sessao)
        .form(dados_da_loja("Loja X", "modelo_que_nao_existe"))
        .await
        .assert_invalid(&["modelo"]);

    Ok(())
}

// CA3: e-mail repetido é recusado no campo e erro no meio da loja não deixa nada pela metade.
#[laravel::test]
async fn erro_no_cadastro_nao_deixa_nada_pela_metade(app: Application) -> laravel::Result<()> {
    cadastrar_com_loja(&app, "ze@lancheria.test", "Lancheria do Zé", "balcao_mesas").await;
    let antes = totais().await?;
    assert_eq!(antes, (1, 1));

    app.post("/cadastro")
        .form(conta("ze@lancheria.test"))
        .await
        .assert_invalid_messages(&[("email", "Este e-mail já tem conta. Entre com ele ou use outro.")])
        .assert_guest();
    assert_eq!(totais().await?, antes);

    let senha = Password::from("senha-da-loja".to_string());
    let ana = lojas::criar_conta("Ana Souza", "ana@lancheria.test", &senha)
        .await?
        .expect("conta criada");
    let com_ana = (antes.0 + 1, antes.1);

    // Falha depois de a loja já ter sido inserida (nome maior que a coluna): a loja não fica.
    assert!(
        lojas::criar_para(&ana, &"x".repeat(121), Modelo::SoDelivery)
            .await
            .is_err()
    );
    assert_eq!(totais().await?, com_ana);

    // Falha no último passo (a configuração): loja, perfis e vínculo também voltam.
    db::query!(
        "CREATE FUNCTION falhar_configuracao() RETURNS trigger LANGUAGE plpgsql
            AS $$ BEGIN RAISE EXCEPTION 'falha simulada'; END $$;
         CREATE TRIGGER falhar BEFORE INSERT ON configuracoes_loja
            FOR EACH ROW EXECUTE FUNCTION falhar_configuracao();"
    )
    .unprepared()
    .await?;
    assert!(
        lojas::criar_para(&ana, "Lanches da Ana", Modelo::SoDelivery)
            .await
            .is_err()
    );
    assert_eq!(totais().await?, com_ana);
    let sobras = db::query!("SELECT count(*) FROM perfis WHERE tenant_id NOT IN (SELECT id FROM lojas)")
        .scalar::<i64>()
        .await?;
    assert_eq!(sobras, Some(0));

    Ok(())
}

// A plataforma só insere perfil na loja que o cadastro marcou na mesma transação.
#[laravel::test]
async fn plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando(_app: Application) -> laravel::Result<()> {
    let (_, loja) = dono_com_loja("dono@loja.test", "Loja existente", Modelo::SoDelivery).await?;
    let alvo = loja.id;

    let sem_marca = na_plataforma(async |tx| {
        // Nos testes tudo roda numa transação externa, e a marca do `criar_para` acima ainda vale;
        // em produção cada `na_plataforma` começa sem ela.
        db::query!(tx, "SELECT set_config('app.loja_em_criacao', '', true)")
            .scalar::<String>()
            .await?;
        db::query!(
            tx,
            "INSERT INTO perfis (tenant_id, nome, created_at, updated_at) VALUES ({alvo}, 'Intruso', now(), now())"
        )
        .insert()
        .await
    })
    .await;
    assert!(sem_marca.is_err(), "inseriu sem marca de loja em criação");

    let outra_marca = na_plataforma(async |tx| {
        let marca = (alvo + 1).to_string();
        db::query!(tx, "SELECT set_config('app.loja_em_criacao', {marca}, true)")
            .scalar::<String>()
            .await?;
        db::query!(
            tx,
            "INSERT INTO perfis (tenant_id, nome, created_at, updated_at) VALUES ({alvo}, 'Intruso', now(), now())"
        )
        .insert()
        .await
    })
    .await;
    assert!(outra_marca.is_err(), "inseriu em loja diferente da marcada");

    Ok(())
}

// Mais de 5 cadastros no mesmo minuto pelo mesmo IP: o sexto recebe 429.
#[laravel::test]
async fn cadastro_tem_limite_por_ip(app: Application) -> laravel::Result<()> {
    for indice in 0..5 {
        let email = format!("dono{indice}@limite.test");
        app.post("/cadastro")
            .form(conta(&email))
            .await
            .assert_redirect_to("/lojas/nova");
    }
    app.post("/cadastro")
        .form(conta("dono5@limite.test"))
        .await
        .assert_status(429);

    Ok(())
}

// CA4: a loja nova só enxerga os próprios dados.
#[laravel::test]
async fn loja_nova_nao_enxerga_dados_de_outra_loja(_app: Application) -> laravel::Result<()> {
    let mut lojas_criadas = Vec::new();
    for (email, nome) in [
        ("ze@lancheria.test", "Lancheria do Zé"),
        ("ma@centro.test", "Hamburgueria Centro"),
    ] {
        let (_, loja) = dono_com_loja(email, nome, Modelo::HamburgueriaCompleta).await?;
        lojas_criadas.push(loja.id);
    }

    for loja in lojas_criadas {
        let (perfis, vinculos, configuracoes) = em_loja(loja, async |_| {
            Ok((
                Perfil::query().get().await?,
                Vinculo::query().get().await?,
                ConfiguracaoLoja::query().get().await?,
            ))
        })
        .await?;
        assert_eq!((perfis.len(), vinculos.len(), configuracoes.len()), (4, 1, 1));
        assert!(perfis.iter().all(|perfil| perfil.tenant_id == loja));
        assert!(vinculos.iter().all(|vinculo| vinculo.tenant_id == loja));
        assert!(configuracoes.iter().all(|configuracao| configuracao.tenant_id == loja));
    }

    Ok(())
}

// Os dados da loja exigem o endereço; a localização que o navegador achou vai junto.
#[laravel::test]
async fn dados_da_loja_exigem_o_endereco(app: Application) -> laravel::Result<()> {
    let sessao = app.post("/cadastro").form(conta("sem@endereco.test")).await;
    let loja = |campos: Vec<(&'static str, &'static str)>| app.post("/lojas").with_cookies_from(&sessao).form(campos);
    let sem_endereco: Vec<_> = dados_da_loja("Loja Sem Rua", "so_delivery")
        .into_iter()
        .filter(|(campo, _)| !campo.starts_with("endereco"))
        .collect();
    loja(sem_endereco).await.assert_invalid(&["endereco"]);
    let mut em_branco = dados_da_loja("Loja Em Branco", "so_delivery");
    for campo in &mut em_branco[2..8] {
        campo.1 = "";
    }
    loja(em_branco)
        .await
        .assert_invalid(&["endereco.cep", "endereco.logradouro", "endereco.numero"]);
    let mut cep_errado = dados_da_loja("Loja CEP", "so_delivery");
    cep_errado[2].1 = "123";
    loja(cep_errado).await.assert_invalid(&["endereco.cep"]);
    assert_eq!(totais().await?, (1, 0));

    loja(dados_da_loja("Loja Com Rua", "so_delivery"))
        .await
        .assert_redirect_to("/");
    let loja = loja_chamada("Loja Com Rua").await?;
    let (cidade, cep, latitude) = em_loja(loja.id, async |tx| {
        Ok(db::query!(
            tx,
            "SELECT endereco ->> 'cidade', endereco ->> 'cep', latitude::float8 FROM configuracoes_loja"
        )
        .select_as::<(String, String, f64)>()
        .await?
        .remove(0))
    })
    .await?;
    assert_eq!((cidade.as_str(), cep.as_str()), ("Porto Alegre", "90010000"));
    assert!((latitude + 30.0277).abs() < 1e-6);
    Ok(())
}
