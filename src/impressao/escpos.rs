//! ESC/POS mínimo para impressora térmica: inicializa, escreve as linhas e corta o papel.

const INICIAR: [u8; 2] = [0x1B, 0x40];
const AVANCAR_E_CORTAR: [u8; 4] = [0x1D, 0x56, 0x42, 0x03];

/// Linha que a impressora desenha como QR Code (H101: Pix na comanda ou no comprovante).
pub const QR: &str = "[qr]";

/// QR Code nativo da impressora (`GS ( k`): modelo 2, módulo 6, correção M.
fn qr_code(dados: &str) -> Vec<u8> {
    let dados: Vec<u8> = dados.chars().map(sem_acento).collect();
    let tamanho = dados.len() + 3;
    let mut bytes = vec![
        0x1D,
        0x28,
        0x6B,
        0x04,
        0x00,
        0x31,
        0x41,
        0x32,
        0x00, // modelo 2
        0x1D,
        0x28,
        0x6B,
        0x03,
        0x00,
        0x31,
        0x43,
        0x06, // tamanho do módulo
        0x1D,
        0x28,
        0x6B,
        0x03,
        0x00,
        0x31,
        0x45,
        0x31, // correção M
        0x1D,
        0x28,
        0x6B,
        (tamanho % 256) as u8,
        (tamanho / 256) as u8,
        0x31,
        0x50,
        0x30,
    ];
    bytes.extend(dados);
    bytes.extend([0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x51, 0x30]);
    bytes
}

/// Converte texto para ESC/POS. Caracteres fora de ASCII viram a letra sem acento, porque a página
/// de código da impressora varia por modelo.
pub fn renderizar(conteudo: &str) -> Vec<u8> {
    let mut bytes = INICIAR.to_vec();
    for linha in conteudo.lines() {
        match linha.strip_prefix(QR) {
            Some(dados) => bytes.extend(qr_code(dados)),
            None => bytes.extend(linha.chars().map(sem_acento)),
        }
        bytes.push(b'\n');
    }
    bytes.extend(AVANCAR_E_CORTAR);
    bytes
}

pub fn sem_acento(letra: char) -> u8 {
    let simples = match letra {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        outra if outra.is_ascii() && !outra.is_ascii_control() => outra,
        _ => '?',
    };
    simples as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inicia_escreve_sem_acento_e_corta() {
        let bytes = renderizar("Pedido A-0123\n1 X-Salada sem tomate\nCoração");

        assert_eq!(&bytes[..2], &INICIAR);
        assert!(bytes.ends_with(&AVANCAR_E_CORTAR));
        let texto = String::from_utf8(bytes[2..bytes.len() - 4].to_vec()).unwrap();
        assert_eq!(texto, "Pedido A-0123\n1 X-Salada sem tomate\nCoracao\n");
    }

    #[test]
    fn linha_qr_vira_qr_code_da_impressora() {
        let bytes = renderizar("Pix\n[qr]000201ABC");
        let guardar = [0x1D, 0x28, 0x6B, 12, 0, 0x31, 0x50, 0x30];
        let inicio = bytes
            .windows(8)
            .position(|janela| janela == guardar)
            .expect("comando de guardar o QR");
        assert_eq!(&bytes[inicio + 8..inicio + 17], b"000201ABC");
        assert!(
            bytes
                .windows(8)
                .any(|janela| janela == [0x1D, 0x28, 0x6B, 0x03, 0x00, 0x31, 0x51, 0x30])
        );
        assert!(!bytes.windows(4).any(|janela| janela == b"[qr]"));
    }
}
