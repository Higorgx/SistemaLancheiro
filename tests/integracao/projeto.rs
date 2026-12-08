use laravel::testing::prelude::*;

#[laravel::test]
async fn a_rota_de_saude_responde(app: Application) {
    app.get("/up").await.assert_ok();
}

#[test]
fn a_versao_do_framework_fica_fixada() {
    let manifesto = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let linha = manifesto
        .lines()
        .find(|linha| linha.starts_with("laravel-rust ="))
        .expect("dependência laravel-rust no Cargo.toml");

    assert!(
        linha.contains("\"=0.2.0\""),
        "laravel-rust precisa estar fixado em =0.2.0: {linha}"
    );
}

#[test]
fn o_lockfile_registra_a_versao_fixada() {
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.lock")).unwrap();

    assert!(lock.contains("name = \"laravel-rust\"\nversion = \"0.2.0\""));
}

#[test]
fn o_env_fica_fora_do_git_e_o_exemplo_nao_tem_segredo() {
    let raiz = env!("CARGO_MANIFEST_DIR");
    for arquivo in [".env", ".env.testing"] {
        let ignorado = std::process::Command::new("git")
            .args(["check-ignore", "-q", arquivo])
            .current_dir(raiz)
            .status()
            .unwrap();
        assert!(ignorado.success(), "{arquivo} precisa estar no .gitignore");
    }

    let exemplo = std::fs::read_to_string(format!("{raiz}/.env.example")).unwrap();
    for linha in exemplo.lines().filter(|linha| !linha.starts_with('#')) {
        let Some((chave, valor)) = linha.split_once('=') else {
            continue;
        };
        let secreta = ["KEY", "SECRET", "SENHA", "TOKEN", "PASSWORD"]
            .iter()
            .any(|parte| chave.contains(parte));
        if secreta {
            assert!(
                valor.is_empty() || valor.starts_with("\"${"),
                "{chave} não pode ter valor no .env.example"
            );
        }
        if let Some((_, resto)) = valor.split_once("://")
            && let Some((credencial, _)) = resto.split_once('@')
            && let Some((_, senha)) = credencial.split_once(':')
        {
            assert_eq!(
                senha, "SENHA",
                "{chave} precisa usar o marcador SENHA no lugar da senha"
            );
        }
    }
}

#[test]
fn a_suite_roda_todas_as_etapas_e_para_no_primeiro_erro() {
    let suite = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/suite.sh")).unwrap();
    assert!(suite.contains("set -euo pipefail"));

    let etapas = [
        "cargo fmt --check",
        "cargo test",
        "npm run types:check",
        "npm run check",
        "npm run build",
        "npx playwright test",
    ];
    let posicoes: Vec<usize> = etapas
        .iter()
        .map(|etapa| suite.rfind(etapa).unwrap_or_else(|| panic!("falta a etapa {etapa}")))
        .collect();
    assert!(posicoes.is_sorted(), "etapas fora de ordem em scripts/suite.sh");
}

/// Custo mínimo seguro do bcrypt fora dos testes (padrão do Laravel).
const CUSTO_SEGURO_DE_SENHA: u32 = 12;

// O custo baixo de senha (4) vale só nos testes: o padrão do framework e o `.env.example` ficam no
// valor seguro, e só a configuração dos testes Rust e o servidor dos testes de navegador baixam.
#[test]
fn o_custo_de_senha_fora_dos_testes_e_seguro() {
    use laravel::config::Env;
    use laravel::config::hashing::Hashing;

    let padrao = Hashing::from_env(&Env::from_iter(std::iter::empty::<(&str, &str)>()));
    assert!(
        padrao.rounds >= CUSTO_SEGURO_DE_SENHA,
        "sem BCRYPT_ROUNDS o custo é {}",
        padrao.rounds
    );

    let raiz = env!("CARGO_MANIFEST_DIR");
    let exemplo = std::fs::read_to_string(format!("{raiz}/.env.example")).unwrap();
    let custo: u32 = exemplo
        .lines()
        .find_map(|linha| linha.strip_prefix("BCRYPT_ROUNDS="))
        .expect("BCRYPT_ROUNDS no .env.example")
        .trim()
        .parse()
        .unwrap();
    assert!(custo >= CUSTO_SEGURO_DE_SENHA, "o .env.example usa custo {custo}");

    // Só estes arquivos podem mexer no custo, e só eles valem para testes.
    let permitidos = ["scripts/servidor-e2e.sh", "src/testing.rs"];
    let mut mexem = Vec::new();
    for pasta in ["src", "scripts", "database", "bootstrap", "config"] {
        let Ok(entradas) = std::fs::read_dir(format!("{raiz}/{pasta}")) else {
            continue;
        };
        let mut pilha: Vec<_> = entradas.flatten().map(|entrada| entrada.path()).collect();
        while let Some(caminho) = pilha.pop() {
            if caminho.is_dir() {
                pilha.extend(
                    std::fs::read_dir(&caminho)
                        .unwrap()
                        .flatten()
                        .map(|entrada| entrada.path()),
                );
                continue;
            }
            let Ok(texto) = std::fs::read_to_string(&caminho) else {
                continue;
            };
            if texto.contains("BCRYPT_ROUNDS") || texto.contains("hashing.rounds") {
                mexem.push(
                    caminho
                        .strip_prefix(raiz)
                        .unwrap()
                        .to_string_lossy()
                        .trim_start_matches('/')
                        .to_string(),
                );
            }
        }
    }
    mexem.sort();
    assert_eq!(mexem, permitidos, "custo de senha configurado fora dos testes");
    let testes = std::fs::read_to_string(format!("{raiz}/src/testing.rs")).unwrap();
    assert!(
        testes.contains(".for_testing("),
        "src/testing.rs só monta o aplicativo de testes"
    );
}

// A otimização das dependências vale só no perfil de desenvolvimento e testes; o de release fica
// com o padrão do Cargo (docs/relatorios/tempo-da-suite.md).
#[test]
fn a_otimizacao_leve_fica_fora_do_release() {
    let manifesto = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let mut secao = String::new();
    let mut onde = Vec::new();
    for linha in manifesto.lines() {
        if linha.starts_with('[') {
            secao = linha.trim().to_string();
        } else if linha.trim_start().starts_with("opt-level") {
            onde.push((secao.clone(), linha.trim().to_string()));
        }
    }
    assert_eq!(
        onde,
        vec![("[profile.dev.package.\"*\"]".to_string(), "opt-level = 1".to_string())]
    );
    assert!(
        !manifesto.contains("[profile.release"),
        "o perfil de release não é alterado"
    );
}
