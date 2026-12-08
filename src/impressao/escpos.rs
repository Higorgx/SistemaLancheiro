//! ESC/POS mínimo para impressora térmica: inicializa, escreve as linhas e corta o papel.

const INICIAR: [u8; 2] = [0x1B, 0x40];
const AVANCAR_E_CORTAR: [u8; 4] = [0x1D, 0x56, 0x42, 0x03];

/// Converte texto para ESC/POS. Caracteres fora de ASCII viram a letra sem acento, porque a página
/// de código da impressora varia por modelo.
pub fn renderizar(conteudo: &str) -> Vec<u8> {
    let mut bytes = INICIAR.to_vec();
    for linha in conteudo.lines() {
        bytes.extend(linha.chars().map(sem_acento));
        bytes.push(b'\n');
    }
    bytes.extend(AVANCAR_E_CORTAR);
    bytes
}

fn sem_acento(letra: char) -> u8 {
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
}
