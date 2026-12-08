//! H16: proprietário cria conta e loja com modelo pronto (RF-01, RN-02, UC-01).

mod comum;

use app::lojas::{self, Cadastro, NovaLoja};
use app::models::{ConfiguracaoLoja, Loja, Modelo, Modulos, Perfil, User, Vinculo};
use app::tenant::{em_loja, na_plataforma};
use laravel::hash::Password;
use laravel::testing::prelude::*;

fn formulario<'a>(email: &'a str, loja: &'a str, modelo: &'a str) -> [(&'static str, &'a str); 5] {
    [
        ("nome", "José Almeida"),
        ("email", email),
        ("password", "senha-da-loja"),
        ("loja", loja),
        ("modelo", modelo),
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
