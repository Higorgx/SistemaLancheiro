# Relatório da Fase 17 — Números que ajudam a decidir e operação do dia

Data: 2026-12-10. Histórias: H112 a H114. Tag: `fase-17`.

Origem: `docs/relatorios/ideias-e-polimento.md` (Partes 1, 3 e 4), pedido do usuário em 2026-12-09. As histórias foram feitas em 09/12; o fechamento saiu junto com as Fases 16 a 21.

## O que ficou pronto

- Painel comparado com a semana passada (H112): vendas e pedidos de hoje ao lado do mesmo dia da semana passada, até a mesma hora, com a diferença em texto. Sem venda na semana passada, o painel diz que não há comparação.
- Acerto do entregador (H113): Entregas mostra, por entregador, as entregas do dia e a soma das taxas; canceladas e estornadas ficam fora.
- Estoque baixo leva à compra preenchida (H114): o aviso do Painel e a lista de insumos abrem a Compra com os insumos abaixo do mínimo e a quantidade que falta; o usuário muda antes de salvar.

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10.

1. Numa loja nova, o Painel diz que não há comparação com a semana passada. Na Lancheria do Zé, com vendas da demonstração, aparece a diferença em texto.
2. Lance uma entrega no PDV, escolha o entregador em Entregas e avance até "entregue". O acerto do entregador mostra 1 entrega e a taxa. Cancele outra entrega: ela não entra.
3. Em Insumos, deixe um insumo abaixo do mínimo. No Painel, siga o aviso de estoque baixo: a Compra abre com o insumo e a quantidade que falta. Mude a quantidade e salve.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H112 CA1 e CA2 | `painel.rs` (mesmo dia até a mesma hora, sem canceladas); `e2e/painel.spec.ts` (H110 e H112) |
| H113 CA1 e CA2 | `entregas.rs` (acerto com a entregue, sem a cancelada); `e2e/delivery-pdv.spec.ts` (H113) |
| H114 CA1 e CA2 | `estoque_minimo.rs` (o que falta por insumo); `e2e/estoque.spec.ts` (H114) |

## Tempo por história

| História | Commit | Minutos |
|---|---|---|
| H112 | 09/12 21:47 | 6 |
| H113 | 09/12 21:50 | 3 |
| H114 | 09/12 21:56 | 6 |

## Problemas conhecidos e replanejamento

- O acerto conta só as entregas marcadas como entregues hoje.
- Na compra sugerida, o custo é o custo médio atual e o fornecedor é o primeiro da lista.
- Mais vendidos e vendas por hora (relatório de tendências) ficaram fora da fase.

## Revisão, suíte e fechamento

Ver `docs/relatorios/fase-21.md`, seção "Fechamento das Fases 16 a 21".
