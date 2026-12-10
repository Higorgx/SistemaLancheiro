# Módulo próprio de NFC-e — decisão em aberto

Atualizado em: 2026-12-10
Estado: **em aberto**. O usuário ainda vai decidir. Enquanto isso vale a D-97: o fiscal começa por intermediário, atrás do adaptador que já existe (`src/adapters/fiscal.rs`).

## O que o módulo precisa fazer

- Montar o XML da NFC-e no leiaute oficial.
- Assinar com o certificado A1 da loja.
- Transmitir para a SEFAZ com conexão autenticada pelo certificado.
- Tratar autorização, rejeição e códigos de erro.
- Gerar o QR Code com o CSC e imprimir o cupom.
- Cancelar nota e inutilizar numeração.
- Emitir em contingência quando a SEFAZ ou a internet cair, e transmitir depois.
- Guardar os XMLs pelo prazo legal.

## Dificuldades reais

- **Assinatura de XML em Rust:** há poucas bibliotecas maduras. É o maior risco técnico e deve ser provado primeiro, antes de qualquer história.
- **Teste:** exige CNPJ credenciado na SEFAZ com certificado A1, mesmo em homologação.
- **Manutenção:** notas técnicas e a reforma tributária mudam o leiaute, e alguém precisa atualizar no prazo.
- **Estados:** cada um tem endereço e regras próprias.

## Caminho se o usuário decidir fazer

1. Módulo próprio para SP, começando por uma prova de assinatura e transmissão em homologação.
2. Adaptador de intermediário mantido para abrir os outros estados.
3. Fiscal sem custo por nota, o que ajuda a sustentar o plano mais barato (ver `docs/custo-e-preco.md`).

## Regra permanente

Nenhum código, credencial ou configuração de outro projeto do usuário, ou de empresa onde ele trabalha, entra no Lancheiro (D-104).

## O que falta o usuário responder para decidir

1. Tem experiência com emissão fiscal para assumir a manutenção (notas técnicas, rejeições, reforma tributária)?
2. Quando terá CNPJ com certificado A1 e inscrição estadual credenciada para testar em homologação?

Quando decidir, registrar em `docs/decisoes.md`, tirar o lembrete de `docs/pendencias-do-usuario.md` e da seção "Cobrar do usuário ao iniciar" dos arquivos de instrução.
