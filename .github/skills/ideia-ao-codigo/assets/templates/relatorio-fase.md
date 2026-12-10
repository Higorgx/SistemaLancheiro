# Fase N — <nome>

Período: <início e fim, pelo git log>
Histórias: <HXX a HYY>, <feitas> feitas, <parciais> parciais (motivo)
Tag: `fase-N` · Commit: <hash>

## O que mudou para o usuário

- <em linguagem do usuário, sem jargão>

## Critério de aceite × teste

| História | Critério | Teste | Estado |
|---|---|---|---|
| HXX | CA-1 | `tests/...::nome_do_teste` | ok · parcial (motivo) |

## Revisão independente

Revisor: <subagente ou pessoa> · Diff: `fase-(N-1)..fase-N`

| # | Pergunta | Achados (arquivo:linha) | Correção |
|---|---|---|---|
| 1 | Critério sem teste ou feito pela metade | | |
| 2 | Teste que passaria pelo motivo errado | | |
| 3 | Código, job, fila ou agendamento sem chamador real | | |
| 4 | Isolamento entre empresas | | |
| 5 | Status, plano e decisões batem com o código | | |
| 6 | Interface (design.md, dois temas, computador e celular) | | |

Seção vazia reprova o fechamento: "nenhum achado" precisa dizer o que foi conferido.

## Atalhos deliberados

| Onde | Atalho | Teto | Sai na fase |
|---|---|---|---|

## Decisões e pedidos

- Decisões `[A]` novas (em `decisoes-para-aprovar.md`): <D-xx, com a marca dinheiro · permissão · dado pessoal · isolamento>
- Pedidos recebidos durante a fase: <pedido → história criada>
- Pendências do usuário abertas: <PU-xx>

## Suíte

| Etapa | Tempo | Resultado |
|---|---|---|
| Rust | | |
| Frontend (tipos e lint) | | |
| Navegador | | |
| Total (meta: <x> s) | | |

## Como testar

1. <passo> → <resultado esperado> (RF-xx)

Preste atenção especial em: <o que os testes automáticos não cobrem>

## Capturas

`docs/relatorios/telas/fase-N/`: telas novas nos dois temas, no computador e no celular.
