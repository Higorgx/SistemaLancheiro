# Pendencias do usuario

Atualizado em: 2026-12-07

## Pendencias abertas

| Id | Pendencia | Bloqueia | Estado |
|---|---|---|---|
| PU-001 | Skill frontend-design e web-design-guidelines nao estavam no projeto; instaladas e copiadas para .github/skills em 2026-12-07 | Resolvida | Fechada |
| PU-002 | Definir provedor fiscal de producao (Q-03) | Fase 13 em producao (sandbox segue) | Pendente |
| PU-003 | Definir provedor Pix/link de producao (Q-04) | Fase 12 em producao (sandbox segue) | Pendente |
| PU-004 | Definir provedor de cobranca da assinatura (Q-05) | Fase 15 antes da primeira loja pagante | Pendente |
| PU-005 | Validar obrigacoes fiscais reais com contador (Q-08) | Uso real da Fase 13 | Pendente |
| PU-006 | D-07 bloqueada: prova offline com service worker nao sustentou recarga da rota `/` com servidor desligado (falha 3/3) | Fase 0 e Gate 5 (H02) | Fechada |
| PU-007 | Validar PWA offline no Safari e Firefox | Nao bloqueia; valida cobertura cross-browser da Fase 9 | Pendente |
| PU-008 | Validar troca de service worker em espera com fila vazia e fila pendente | Nao bloqueia; valida RNF-16 em cenarios de update na Fase 9 | Pendente |
| PU-009 | Validar fluxo com PDV real e IndexedDB (fila de vendas pendentes) | Nao bloqueia; validacao operacional da Fase 9 | Pendente |

## Itens adiados por decisao

- Tempo real em producao (D-05) permanece decisao em aberto apos Fase 0.
- Homologacao de iFood e apps externos (INT-04) fica fora do MVP.

## Evidencia de fechamento da PU-006 (D-07)

- Fonte oficial: docs/provas/service-worker.md.
- Prova offline da rota `/` passou em 3 de 3, com `status=200` e `fromServiceWorker=true` apos primeiro acesso online.
- Prova de mudanca de versao com controle de fila pendente passou em 3 de 3.
- O bloqueio deixa de impedir Fase 0 e Gate 5.

## Itens nao bloqueantes para Fase 9

- PU-007: Safari e Firefox.
- PU-008: troca de service worker em espera.
- PU-009: PDV real com IndexedDB.
