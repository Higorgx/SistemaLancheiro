# Relatório da Fase 20 — Cardápio digital: funcionamento e mesa

Data: 2026-12-10. Histórias: H120 a H125. Tag: `fase-20`.

Origem: lote do cardápio digital pedido pelo usuário em 2026-12-09; a taxa de serviço (H125) veio da resposta à PU-027. As histórias foram feitas entre 09/12 e 10/12; o fechamento saiu junto com as Fases 16 a 21.

## O que ficou pronto

- Horário e pausa (H120): horário por dia da semana, que passa da meia-noite quando fecha antes de abrir; pausa de 30 min, 1 h ou até retomar. O cardápio diz se está aberto, fechado ou pausado e desativa o confirmar com o motivo; o servidor recusa o pedido. O pedido da mesa não segue o horário (migração 000060). Desde a H180, horário e abertura ficam em Configurações, e pausar ou retomar pedem confirmação.
- Pedido mínimo na entrega (H121): o cardápio mostra quanto falta; abaixo do mínimo, a entrega é recusada. Retirada e mesa não têm mínimo.
- Chamar o garçom e pedir a conta pelo QR (H122): um chamado aberto por mesa; a tela Mesas recebe na hora, com selo, e "Atendido" limpa (migração 000061).
- Prévia do link (H123): `/cardapio/{loja}` manda `og:title`, `og:description` e `og:image` no HTML do servidor.
- Pedir de novo (H124): o acompanhamento põe os mesmos itens no carrinho, tira os indisponíveis e diz quais saíram.
- Taxa de serviço (H125): o dono liga e escolhe a porcentagem (0 a 30) em Configurações; a conta da mesa mostra a taxa separada; o operador tira a taxa se o cliente não aceitar, antes do primeiro pagamento (migração 000062).

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10. O link público do cardápio está em Cardápio digital.

1. Em Configurações, na abertura da loja, ponha um horário que já passou hoje. Abra o cardápio público: diz "Fechado" e o confirmar fica desativado. Volte o horário.
2. Use "Pausar" por 30 min e confirme. O cardápio diz quando os pedidos voltam. Use "Retomar".
3. Ponha pedido mínimo de R$ 50 na entrega. No cardápio, um pedido menor mostra quanto falta; mudar para retirada libera.
4. Abra o cardápio pelo QR de uma mesa aberta e use "Chamar garçom". Na tela Mesas aparece o selo; use "Atendido".
5. Cole o link do cardápio numa conversa do WhatsApp: a prévia mostra nome e imagem da loja.
6. Faça um pedido pelo cardápio. Desative um dos produtos e use "Pedir de novo" no acompanhamento: o carrinho vem sem ele, com o aviso.
7. Em Configurações, ligue a taxa de serviço com 10%. Lance itens numa mesa: a conta mostra a taxa. Use "Cliente não aceita a taxa" e veja o total voltar aos itens.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H120 CA1 a CA3 | unidade `src/funcionamento.rs`; `cardapio.rs` (horário inválido, vendedor sem permissão, fechado recusa, mesa pede, pausa); `e2e/cardapio.spec.ts` (H120) |
| H121 CA1 e CA2 | `entregas.rs` (mínimo negativo recusado, entrega abaixo recusada, retirada passa); `e2e/cardapio.spec.ts` (H121) |
| H122 CA1 e CA2 | `cardapio.rs` (um chamado e um aviso no canal da mesa, atendido libera, outra loja não atende); `cruzamento_lojas.rs`; `e2e/mesas.spec.ts` (H122) |
| H123 CA1 | `cardapio.rs` (Open Graph no HTML) |
| H124 CA1 | `e2e/cardapio.spec.ts` (H124) |
| H125 CA1 a CA3 | `mesas.rs` (vendedor não configura, acima de 30% recusado, taxa na conta, recusa e volta, conta fecha com a taxa); `e2e/mesas.spec.ts` (H125) |

## Tempo por história

| História | Commit | Minutos |
|---|---|---|
| H120 | 09/12 23:02 | 7 |
| H121 | 09/12 23:05 | 3 |
| H122 | 09/12 23:11 | 6 |
| H125 | 09/12 23:26 | 15 |
| H123 | 10/12 00:34 | 4 (depois da H145, de outra frente) |
| H124 | 10/12 00:37 | 3 |

## Problemas conhecidos e replanejamento

- O pedido mínimo compara os itens, sem a taxa de entrega, e vale só no cardápio digital.
- Chamar de novo com um chamado aberto não abre outro nem avisa de novo.
- Dividir a conta por item soma só os itens; a taxa de serviço fica no que falta.
- A taxa de serviço saiu de Mesas e foi para Configurações (`PUT /configuracoes/taxa-de-servico`).

## Revisão, suíte e fechamento

Ver `docs/relatorios/fase-21.md`, seção "Fechamento das Fases 16 a 21".
