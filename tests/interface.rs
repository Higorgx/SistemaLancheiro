use std::fs;
use std::path::{Path, PathBuf};

const RAIZ: &str = env!("CARGO_MANIFEST_DIR");

fn arquivos(pasta: &Path, saida: &mut Vec<PathBuf>) {
    for entrada in fs::read_dir(pasta).unwrap() {
        let caminho = entrada.unwrap().path();
        if caminho.is_dir() {
            arquivos(&caminho, saida);
        } else {
            saida.push(caminho);
        }
    }
}

fn define_cor(linha: &str) -> bool {
    let hex = linha.match_indices('#').any(|(i, _)| {
        let resto: String = linha[i + 1..].chars().take_while(char::is_ascii_hexdigit).collect();
        matches!(resto.len(), 3 | 4 | 6 | 8)
    });
    // ponytail: cores por nome (red, white...) não são pegas; a lista de nomes colide com texto comum.
    hex || [
        "rgb(",
        "rgba(",
        "hsl(",
        "hsla(",
        "hwb(",
        "lab(",
        "lch(",
        "oklab(",
        "oklch(",
        "color(",
        "color-mix(",
    ]
    .iter()
    .any(|funcao| linha.contains(funcao))
}

#[test]
fn so_o_app_css_define_cor() {
    let mut todos = Vec::new();
    arquivos(&Path::new(RAIZ).join("resources"), &mut todos);
    let css_principal = Path::new(RAIZ).join("resources/css/app.css");

    let infratores: Vec<String> = todos
        .iter()
        .filter(|caminho| **caminho != css_principal)
        .filter(|caminho| {
            matches!(
                caminho.extension().and_then(|e| e.to_str()),
                Some("css" | "ts" | "tsx" | "html")
            )
        })
        .flat_map(|caminho| {
            fs::read_to_string(caminho)
                .unwrap()
                .lines()
                .enumerate()
                .filter(|(_, linha)| define_cor(linha))
                .map(|(numero, linha)| format!("{}:{}: {}", caminho.display(), numero + 1, linha.trim()))
                .collect::<Vec<_>>()
        })
        .collect();

    assert!(
        infratores.is_empty(),
        "cor fora de resources/css/app.css:\n{}",
        infratores.join("\n")
    );
}

#[test]
fn o_app_css_tem_as_cores_do_design_e_desliga_a_paleta_padrao() {
    let css = fs::read_to_string(Path::new(RAIZ).join("resources/css/app.css")).unwrap();

    assert!(css.contains("--color-*: initial;"));
    for (token, valor) in [
        ("balcao", "#eef1f4"),
        ("papel", "#ffffff"),
        ("chapa", "#16202a"),
        ("chapa-suave", "#4a5763"),
        ("linha", "#d5dbe1"),
        ("mostarda", "#f2b705"),
        ("mostarda-escura", "#8a6200"),
        ("ketchup", "#c8281e"),
        // #1e7f4f dava 4,41:1 sobre o balcão (docs/design.md, 13).
        ("alface", "#1b7a4b"),
        ("azulejo", "#2f6db5"),
    ] {
        assert!(
            css.contains(&format!("--color-{token}: {valor};")),
            "falta --color-{token}: {valor}"
        );
    }

    // Tema escuro com os valores de partida de docs/design.md, 13, no mesmo arquivo.
    let escuro = css
        .split(":root[data-tema='escuro'] {")
        .nth(1)
        .and_then(|resto| resto.split('}').next())
        .expect("bloco do tema escuro em app.css");
    for (token, valor) in [
        ("balcao", "#0f161d"),
        ("papel", "#18222c"),
        ("elevada", "#1f2b37"),
        ("chapa", "#e8edf2"),
        ("chapa-suave", "#a7b4c0"),
        ("linha", "#2b3947"),
    ] {
        assert!(
            escuro.contains(&format!("--color-{token}: {valor};")),
            "tema escuro sem --color-{token}: {valor}"
        );
    }
    for token in [
        "--duracao-toque",
        "--duracao-entra",
        "--duracao-tela",
        "--ease-toque",
        "--ease-sai",
    ] {
        assert!(css.contains(&format!("{token}:")), "falta o token de movimento {token}");
    }
    assert!(css.contains("@import '@fontsource-variable/archivo/wdth.css';"));
    assert!(!css.contains("http"), "app.css não pode carregar nada de fora");
}

#[test]
fn a_deteccao_de_cor_reconhece_os_formatos() {
    assert!(define_cor("color: #fff;"));
    assert!(define_cor("className=\"text-[#1b1b18]\""));
    assert!(define_cor("background: rgb(0 0 0)"));
    assert!(define_cor("color: hsla(0 0% 0% / 1)"));
    assert!(define_cor("color: hwb(0 0% 0%)"));
    assert!(define_cor("color: lab(50% 0 0)"));
    assert!(define_cor("background: color-mix(in srgb, white 50%, black)"));
    assert!(!define_cor("<a href=\"#conteudo\">"));
    assert!(!define_cor("className=\"bg-mostarda text-chapa\""));
}
