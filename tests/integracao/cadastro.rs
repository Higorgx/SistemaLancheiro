//! H16: proprietário cria conta e loja com modelo pronto (RF-01, RN-02, UC-01).

use app::lojas::{self, Cadastro, NovaLoja};
use app::models::{ConfiguracaoLoja, Loja, Modelo, Modulos, Perfil, User, Vinculo};
use app::tenant::{em_loja, na_plataforma};
use laravel::db;
use laravel::hash::Password;
use laravel::testing::prelude::*;

fn formulario<'a>(email: &'a str, loja: &'a str, modelo: &'a str) -> Vec<(&'static str, &'a str)> {
    vec![
        ("nome", "José Almeida"),
        ("email", email),
        ("password", "senha-da-loja"),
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

async fn loja_chamada(nome: &str) -> laravel::Result<Loja> {
    let nome = nome.to_string();
    na_plataforma(async move |_| Loja::query().filter(Loja::nome.eq(&nome)).first().await)
        .await?
        .ok_or_else(|| laravel::Error::msg("loja não encontrada"))
}

async fn totais() -> laravel::Result<(u64, u64)> {
    na_plataforma(async |_| Ok((User::query().count().await?, Loja::query().count().await?))).await
}

// CA1: usuário, loja com identificador público, quatro perfis padrão e vínculo de proprietário.
#[laravel::test]
async fn cadastro_cria_usuario_loja_perfis_e_vinculo_de_proprietario(app: Application) -> laravel::Result<()> {
    let resposta = app
        .post("/cadastro")
        .form(formulario("Ze@Lancheria.test", "Lancheria do Zé", "balcao_mesas"))
        .await;

    resposta.assert_redirect_to("/");
    let usuario = User::query()
        .filter(User::email.eq("ze@lancheria.test"))
        .first()
        .await?
        .expect("usuário criado");
    resposta.assert_authenticated_as(&usuario);
    assert_eq!(usuario.name, "José Almeida");
    assert!(laravel::hash::check("senha-da-loja", &usuario.password).await);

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
        app.post("/cadastro")
            .form(formulario(&email, &nome, chave))
            .await
            .assert_redirect_to("/");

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

    app.post("/cadastro")
        .form(formulario("outro@loja.test", "Loja X", "modelo_que_nao_existe"))
        .await
        .assert_invalid(&["modelo"]);

    Ok(())
}

// CA3: e-mail repetido é recusado no campo e erro no meio não deixa nada pela metade.
#[laravel::test]
async fn erro_no_cadastro_nao_deixa_nada_pela_metade(app: Application) -> laravel::Result<()> {
    app.post("/cadastro")
        .form(formulario("ze@lancheria.test", "Lancheria do Zé", "balcao_mesas"))
        .await
        .assert_redirect_to("/");
    let antes = totais().await?;
    assert_eq!(antes, (1, 1));

    app.post("/cadastro")
        .form(formulario("ze@lancheria.test", "Outra Lancheria", "so_delivery"))
        .await
        .assert_invalid_messages(&[("email", "Este e-mail já tem conta. Entre com ele ou use outro.")])
        .assert_guest();
    assert_eq!(totais().await?, antes);

    // Falha depois de o usuário já ter sido inserido (nome de loja maior que a coluna): tudo volta.
    let senha = Password::from("senha-da-loja".to_string());
    let erro = lojas::criar(NovaLoja {
        nome_pessoa: "Ana Souza",
        email: "ana@lancheria.test",
        senha: &senha,
        nome_loja: &"x".repeat(121),
        modelo: Modelo::SoDelivery,
    })
    .await;
    assert!(erro.is_err());
    assert_eq!(totais().await?, antes);

    // Falha no último passo (a configuração): usuário, loja, perfis e vínculo também voltam.
    db::query!(
        "CREATE FUNCTION falhar_configuracao() RETURNS trigger LANGUAGE plpgsql
            AS $$ BEGIN RAISE EXCEPTION 'falha simulada'; END $$;
         CREATE TRIGGER falhar BEFORE INSERT ON configuracoes_loja
            FOR EACH ROW EXECUTE FUNCTION falhar_configuracao();"
    )
    .unprepared()
    .await?;
    let erro = lojas::criar(NovaLoja {
        nome_pessoa: "Ana Souza",
        email: "ana@lancheria.test",
        senha: &senha,
        nome_loja: "Lanches da Ana",
        modelo: Modelo::SoDelivery,
    })
    .await;
    assert!(erro.is_err());
    assert_eq!(totais().await?, antes);
    let sobras = db::query!("SELECT count(*) FROM perfis WHERE tenant_id NOT IN (SELECT id FROM lojas)")
        .scalar::<i64>()
        .await?;
    assert_eq!(sobras, Some(0));

    Ok(())
}

// A plataforma só insere perfil na loja que o cadastro marcou na mesma transação.
#[laravel::test]
async fn plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando(_app: Application) -> laravel::Result<()> {
    let senha = Password::from("senha-da-loja".to_string());
    let Cadastro::Criada { loja, .. } = lojas::criar(NovaLoja {
        nome_pessoa: "Dono",
        email: "dono@loja.test",
        senha: &senha,
        nome_loja: "Loja existente",
        modelo: Modelo::SoDelivery,
    })
    .await?
    else {
        panic!("cadastro recusado");
    };
    let alvo = loja.id;

    let sem_marca = na_plataforma(async |tx| {
        // Nos testes tudo roda numa transação externa, e a marca do `criar` acima ainda vale;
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
            .form(formulario(&email, &format!("Loja {indice}"), "so_delivery"))
            .await
            .assert_redirect_to("/");
    }
    app.post("/cadastro")
        .form(formulario("dono5@limite.test", "Loja 5", "so_delivery"))
        .await
        .assert_status(429);

    Ok(())
}

// CA4: a loja nova só enxerga os próprios dados.
#[laravel::test]
async fn loja_nova_nao_enxerga_dados_de_outra_loja(_app: Application) -> laravel::Result<()> {
    let senha = Password::from("senha-da-loja".to_string());
    let mut lojas_criadas = Vec::new();
    for (email, nome) in [
        ("ze@lancheria.test", "Lancheria do Zé"),
        ("ma@centro.test", "Hamburgueria Centro"),
    ] {
        let Cadastro::Criada { loja, .. } = lojas::criar(NovaLoja {
            nome_pessoa: "Dono",
            email,
            senha: &senha,
            nome_loja: nome,
            modelo: Modelo::HamburgueriaCompleta,
        })
        .await?
        else {
            panic!("cadastro recusado");
        };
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

// Endereço da loja obrigatório no cadastro; a localização que o navegador achou vai junto.
#[laravel::test]
async fn cadastro_exige_o_endereco_da_loja(app: Application) -> laravel::Result<()> {
    let sem_endereco: Vec<_> = formulario("sem@endereco.test", "Loja Sem Rua", "so_delivery")
        .into_iter()
        .filter(|(campo, _)| !campo.starts_with("endereco"))
        .collect();
    app.post("/cadastro")
        .form(sem_endereco)
        .await
        .assert_invalid(&["endereco"]);
    let mut em_branco = formulario("branco@endereco.test", "Loja Em Branco", "so_delivery");
    for campo in &mut em_branco[5..11] {
        campo.1 = "";
    }
    app.post("/cadastro").form(em_branco).await.assert_invalid(&[
        "endereco.cep",
        "endereco.logradouro",
        "endereco.numero",
    ]);

    let mut cep_errado = formulario("cep@errado.test", "Loja CEP", "so_delivery");
    cep_errado[5].1 = "123";
    app.post("/cadastro")
        .form(cep_errado)
        .await
        .assert_invalid(&["endereco.cep"]);
    assert_eq!(totais().await?, (0, 0));

    app.post("/cadastro")
        .form(formulario("com@endereco.test", "Loja Com Rua", "so_delivery"))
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
