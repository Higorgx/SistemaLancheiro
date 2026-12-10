# Relatório da Fase 19 — Balcão, cozinha e entrega

Data: 2026-12-10. Histórias: H140 a H144. Tag: `fase-19`.

Origem: `docs/relatorios/ideias-e-polimento.md`, Parte 2 (itens 7 e 17), Parte 3 (item 8) e Parte 4 (itens 5 e 16), pedido do usuário em 2026-12-09. As histórias foram feitas em 09/12; o fechamento saiu junto com as Fases 16 a 21.

## O que ficou pronto

- Desfazer o "Pronto" (H140): o pedido pronto fica em "Acabaram de sair" por 5 minutos, com "Voltar para a fila"; volta na mesma posição.
- Painel de senha na TV (H141): `/senhas` mostra em letra grande "Preparando" e "Pronto, pode retirar", com o número e o primeiro nome. O pronto fica 15 minutos; a tela se atualiza sozinha.
- Link do entregador (H142): ao escolher o entregador, a entrega ganha um link sem login, com endereço, mapa, telefone, valor a cobrar, "Saí" e "Entreguei". O link vale só para aquela entrega e para depois de entregue (migração 000070).
- PDV no celular (H143): o rodapé vira uma linha "N itens · Receber R$ X" que abre a comanda e o pagamento; no computador nada muda.
- Quanto dura o estoque (H144): Insumos mostra o consumo médio dos últimos 14 dias e quantos dias o saldo dura; o que acaba em até 3 dias entra na compra sugerida para 7 dias (migração 000071).

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10.

1. Faça uma venda para retirada. Na Cozinha, marque "Pronto": o pedido aparece em "Acabaram de sair". Use "Voltar para a fila".
2. Abra `/senhas` em outra aba. Marque o pedido como pronto de novo: ele passa de "Preparando" para "Pronto, pode retirar" sem recarregar.
3. Lance uma entrega e escolha o entregador em Entregas. Copie o link e abra numa janela anônima. Use "Saí" e depois "Entreguei". Recarregue o link: ele não mostra mais os dados.
4. Abra o PDV com a tela do celular (390 × 844 nas ferramentas do navegador). Adicione itens: o rodapé é uma linha com itens e total, que abre a comanda.
5. Em Insumos, veja o consumo por dia e quantos dias o saldo dura. Lance perdas até sobrar menos de 3 dias: o insumo entra na compra sugerida.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H140 CA1 e CA2 | `cozinha.rs` (pronto aparece, volta para a fila, pronto antigo não volta); `e2e/pdv.spec.ts` (H34 e H140) |
| H141 CA1 e CA2 | `cozinha.rs` (preparando e pronto, cancelada fora, pronto sai depois de 15 minutos); `e2e/pdv.spec.ts` (H141) |
| H142 CA1 e CA2 | `entregas.rs` (link sem login, etapa não pulada, link trocado com o entregador, terminado sem dados); `e2e/delivery-pdv.spec.ts` (H142) |
| H143 CA1 e CA2 | `e2e/pdv.spec.ts` (H143, em 390 × 844 e em 1280) |
| H144 CA1 e CA2 | `estoque_minimo.rs` (consumo de 14 dias; 3 kg pedem 4 kg, 4 kg não pedem nada); `e2e/estoque.spec.ts` (H56 e H144) |

## Tempo por história

| História | Commit | Minutos |
|---|---|---|
| H140 | 09/12 22:34 | 6 |
| H141 | 09/12 22:38 | 4 |
| H142 | 09/12 22:45 | 7 |
| H143 | 09/12 22:50 | 5 |
| H144 | 09/12 22:55 | 5 |

## Problemas conhecidos e replanejamento

- O painel de senha não mostra mesa nem entrega, porque ninguém retira no balcão.
- No celular, sem a linha aberta, os atalhos de teclado do rodapé não valem.
- O consumo por dia conta vendas menos reversões, mais perdas; ajuste e inventário não contam.

## Revisão, suíte e fechamento

Ver `docs/relatorios/fase-21.md`, seção "Fechamento das Fases 16 a 21".
