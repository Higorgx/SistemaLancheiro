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
