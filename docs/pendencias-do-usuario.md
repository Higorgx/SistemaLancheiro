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
| PU-006 | D-07 bloqueada: prova offline com service worker nao sustentou recarga da rota `/` com servidor desligado (falha 3/3) | Fase 0 e Gate 5 (H02) | Pendente |

## Itens adiados por decisao

- Tempo real em producao (D-05) permanece decisao em aberto apos Fase 0.
- Homologacao de iFood e apps externos (INT-04) fica fora do MVP.

## Evidencia do bloqueio PU-006 (D-07)

- Escopo aplicado: registro em `/sw.js` com `scope: /` e service worker ativo/controle confirmado no navegador.
- Cache separado configurado: navegacao HTML em cache dedicado e respostas com `X-Inertia` em cache distinto.
- Ordem de teste executada: carregar online, aguardar service worker ativo, recarregar online com `navigator.serviceWorker.controller = true`, desligar servidor e recarregar 3 vezes.
- Resultado: falha em 3 de 3 tentativas com `page.reload: net::ERR_CONNECTION_REFUSED`; em uma tentativa houve `Timeout ... navigated to chrome-error://chromewebdata/`.
- Diagnostico observado: apenas cache de precache foi criado (`workbox-precache-*`); cache de navegacao da rota `/` nao apareceu.
