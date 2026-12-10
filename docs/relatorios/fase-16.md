# Relatório da Fase 16 — Polimento e ligações entre telas

Data: 2026-12-10. Histórias: H104 a H111. Tag: `fase-16`.

Origem: primeira leva de `docs/relatorios/ideias-e-polimento.md`, pedido do usuário em 2026-12-09. As histórias foram feitas em 09/12; o fechamento (revisão, suíte e tag) saiu junto com as Fases 17 a 21.

## O que ficou pronto

- PDV mais rápido (H104):
  - Enter na busca põe o primeiro produto disponível;
  - mais e menos em cada linha, com botões de 44 px;
  - F9 lança o pagamento aberto e conclui; no Pix vira "Confirmar Pix";
  - troco enquanto digita, Esc volta aos produtos;
  - cancelar o pedido pode ser desfeito até o próximo item.
- Conversas do WhatsApp por número (H105): mensagens agrupadas por número, com o nome do perfil; "Salvar cliente" liga as mensagens antigas ao cliente novo.
- Busca em Vendas e Clientes (H106): vendas por número, cliente, telefone e dia; clientes por nome ou telefone; no PDV, a busca do cliente funciona sem internet.
- Cliente, venda e PDV ligados (H107): da ficha do cliente para a venda, para "Nova venda" no PDV e para a conversa.
- Entregas com mapa e WhatsApp (H108): o endereço abre no mapa e o telefone abre a conversa.
- Cozinha que avisa (H109): bipe e destaque no pedido novo, espera grande com cor depois de 10 e 20 minutos, tipo do pedido na comanda.
- Painel com os últimos pedidos (H110): os 8 mais recentes do dia; "Primeiros passos" só enquanto a loja nunca vendeu.
- Fechamento do caixa sem susto (H111): confirmação com o resumo; falta em vermelho e sobra em amarelo; justificativa só com diferença.

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10. Entre como a dona da Lancheria do Zé.

1. Abra o caixa e vá ao PDV. Digite parte do nome de um produto na busca e tecle Enter: o produto entra e a busca limpa. Use mais e menos na linha.
2. Tecle F9 com o dinheiro aberto e digite um valor maior que o total: o troco aparece enquanto digita. F9 de novo conclui.
3. Monte outro pedido e use "Cancelar pedido". Use "Desfazer": os itens voltam.
4. Em Vendas, busque pelo número da venda e pelo telefone de um cliente. Abra a venda e siga o link do cliente. Na ficha, use "Nova venda".
5. Em Mensagens, veja as conversas por número. Num número sem cliente, use "Salvar cliente".
6. Faça uma venda para a cozinha. Na Cozinha, ligue o som: o pedido novo toca e fica destacado.
7. Feche o caixa com um valor menor que o esperado: a falta aparece em vermelho, a justificativa é pedida e a confirmação mostra o resumo.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H104 CA1 a CA5 | `e2e/pdv.spec.ts` (H104) |
| H105 CA1 a CA4 | `tests/integracao/whatsapp.rs` `conversas_por_numero_e_salvar_cliente_liga_as_mensagens`; `servico.test.ts` (nome do perfil); `e2e/whatsapp.spec.ts` (H105); `cruzamento_lojas.rs` |
| H106 CA1 e CA2 | `cliente_na_venda.rs` `vendas_buscam_por_numero_cliente_telefone_e_dia`; `e2e/clientes.spec.ts` (H106 e H107) |
| H107 CA1 e CA2 | `e2e/clientes.spec.ts` (H106 e H107) |
| H108 CA1 | `e2e/delivery-pdv.spec.ts` (H108) |
| H109 CA1 a CA4 | `cozinha.rs` (saída do pedido); `e2e/pdv.spec.ts` (H109) |
| H110 CA1 e CA2 | `painel.rs`; `e2e/painel.spec.ts` (H110) |
| H111 CA1 e CA2 | `e2e/caixa.spec.ts` (H39 com H111); `financeiro.spec.ts` e `pix.spec.ts` |

## Tempo por história

Medido pelos horários dos commits (`git log`), do commit anterior ao da história.

| História | Commit | Minutos |
|---|---|---|
| H104 | 09/12 21:13 | primeira da fase; o intervalo não mede a história |
| H105 | 09/12 21:20 | 7 |
| H106 e H107 | 09/12 21:26 | 6 |
| H108 e H109 | 09/12 21:30 | 4 |
| H110 | 09/12 21:38 | 8 |
| H111 | 09/12 21:41 | 3 |

## Problemas conhecidos e replanejamento

- Desfazer o "Pronto" da cozinha ficou fora da H109 e saiu na H140 (Fase 19).
- O Painel mostra os 8 pedidos mais recentes; o resto fica em Vendas.

## Revisão, suíte e fechamento

Ver `docs/relatorios/fase-21.md`, seção "Fechamento das Fases 16 a 21": uma revisão independente cobriu as Fases 16 a 18 e outra as Fases 19 a 21, e a suíte completa rodou uma vez para as seis.
