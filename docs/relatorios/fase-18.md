# Relatório da Fase 18 — Sem sair da tela: PDV, compras e WhatsApp

Data: 2026-12-10. Histórias: H115 a H119. Tag: `fase-18`.

Origem: `docs/relatorios/ideias-e-polimento.md`, Parte 1 (itens 4, 8, 9 e 11) e Parte 2 (item 2), pedido do usuário em 2026-12-09. As histórias foram feitas em 09/12; o fechamento saiu junto com as Fases 16 a 21.

## O que ficou pronto

- Abrir o caixa sem sair do PDV (H115): com o caixa fechado, o PDV mostra o valor inicial e "Abrir caixa"; o pedido montado continua. Sem internet, fica desativado com o motivo.
- Cliente novo sem sair do PDV (H116): "Novo cliente" abre um painel com nome, telefone e endereço; ao salvar, o cliente fica escolhido.
- Compra a prazo (H117): a compra escolhe "pago agora" ou "a prazo" com vencimento; a prazo cria a conta a pagar na mesma transação. Compra e conta apontam uma para a outra (migração 000065).
- Fornecedor com histórico (H118): a página do fornecedor lista as compras e o último custo por insumo, com a variação contra a compra anterior.
- Pedido do WhatsApp lançado no PDV (H119): "Lançar no PDV" abre o PDV com os itens do pedido pendente; a venda marca o pendente como lançado uma vez só, mesmo com dois aparelhos (migração 000066).

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10.

1. Com o caixa fechado, abra o PDV e monte um pedido. Digite o valor inicial e use "Abrir caixa": o pedido continua na tela.
2. No PDV, use "Novo cliente", preencha nome, telefone e endereço e salve. O cliente fica escolhido; escolha entrega e conclua.
3. Em Compras, lance uma compra "a prazo" com vencimento. Abra a conta a pagar pela compra e volte pela conta.
4. Em Fornecedores, abra o fornecedor da compra: a compra aparece, com o último custo de cada insumo.
5. Com um pedido pendente do WhatsApp, use "Lançar no PDV". Confira os itens e conclua: o pedido sai da lista de pendentes.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H115 CA1 e CA2 | `caixas.rs` (aberto do PDV volta ao PDV); `e2e/caixa.spec.ts` (H38 e H115); `operacao-sem-internet.spec.ts` (H59 CA3) |
| H116 CA1 e CA2 | `clientes.rs` (endereço na mesma transação; incompleto não salva); `e2e/delivery-pdv.spec.ts` (H116) |
| H117 CA1 e CA2 | `compras.rs` (a prazo lança a conta; paga na hora não; data inválida recusa); `e2e/estoque.spec.ts` (H114 e H117) |
| H118 CA1 e CA2 | `compras.rs` (compras do fornecedor, último custo e anterior, 404 em outra loja); `e2e/estoque.spec.ts` |
| H119 CA1 e CA2 | `whatsapp.rs` (pendente no PDV com itens e cliente; duas vendas, o pendente fica com a primeira); `e2e/whatsapp.spec.ts` (H119) |

## Tempo por história

| História | Commit | Minutos |
|---|---|---|
| H115 | 09/12 22:03 | 7 |
| H116 | 09/12 22:10 | 7 |
| H117 | 09/12 22:16 | 6 |
| H118 | 09/12 22:20 | 4 |
| H119 | 09/12 22:28 | 8 |

## Problemas conhecidos e replanejamento

- Endereço novo para cliente que já existe continua na tela Clientes.
- Parcelar a compra fica para depois; a prazo pede a permissão de lançar contas.
- O pedido do WhatsApp casa os itens pelo id do catálogo, não pelo nome; produto com opções fica para o operador escolher.

## Revisão, suíte e fechamento

Ver `docs/relatorios/fase-21.md`, seção "Fechamento das Fases 16 a 21".
