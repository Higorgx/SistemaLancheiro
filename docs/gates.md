# Registro de gates — Sistema Lancheiro

## Gate 1 — Descoberta
Data: 2026-12-07
Resultado: aprovado
Aprovado por: usuário proprietário do projeto
Documentos: docs/descoberta.md v1.0
Critérios não atendidos: nenhum bloqueante
Ressalvas:
- Objetivo quantitativo permanece pendente.
- Fiado permanece pendente.
- Provedor fiscal, Pix e link de pagamento permanecem pendentes.
- País confirmado como Brasil.

## Mudanças
| Data | Mudança | Tipo | Gates reabertos | PRD de → para | Aprovado por |
|---|---|---|---|---|---|
| 2026-12-07 | Incluídos itens restaurados de configuração e novos requisitos de produto e delivery próprio | Esclarecimento | Nenhum | não criado | usuário |

## Gate 2 — Requisitos
Data: 2026-12-07
Resultado: aprovado
Aprovado por: usuário proprietário do projeto
Documentos: docs/requisitos.md v1.0
Critérios não atendidos: nenhum bloqueante
Ressalvas:
- Q-03 a Q-07 seguem como hipóteses revisáveis para a arquitetura ou fatia correspondente.
- Q-08 depende de contador antes da fatia fiscal e será feita com sandbox até lá.
- INT-04 iFood e apps futuros seguem fora do MVP.

## Mudanças
| Data | Mudança | Tipo | Gates reabertos | PRD de → para | Aprovado por |
|---|---|---|---|---|---|
| 2026-12-07 | Registro da aprovação do Gate 2 e atualização do estado do projeto para PRD. | Aprovação | Nenhum | não criado | usuário |

## Gate 3 — PRD
Data: 2026-12-07
Resultado: aprovado
Aprovado por: usuário proprietário do projeto
Documentos: docs/prd.md v1.0
Critérios não atendidos: nenhum bloqueante
Ressalvas:
- Efeito fiscal de cancelamento, estorno e devolução fica confirmado na Fase 13; a Fase 7 cobre efeitos operacionais em caixa e estoque.

## Mudanças
| Data | Mudança | Tipo | Gates reabertos | PRD de → para | Aprovado por |
|---|---|---|---|---|---|
| 2026-12-07 | Registro da aprovação do Gate 3. | Aprovação | Nenhum | não criado | usuário |

## Gate 4 — Arquitetura (checklist técnico da Etapa A)
Data: 2026-12-07
Resultado: aprovado antecipadamente (modo autônomo)
Aprovado por: usuário proprietário do projeto
Documentos: docs/arquitetura.md v0.2, docs/laravel-rust-capacidades.md, docs/rotas-e-paginas.md
Critérios não atendidos: nenhum bloqueante
Ressalvas:
- Laravel Rust está em beta 0.x; risco de mudanças de API permanece aceito no plano de execução.
- D-05 (tempo real) permanece [A] para decisão após Fase 0, sem bloquear o Gate 5.

Checklist da Etapa A (fechado):
- [x] Documentação oficial consultada com fonte de bind parametrizado no db::query!.
- [x] Projeto Laravel Rust de prova existente com Cargo.toml, Cargo.lock, package.json e estrutura gerada.
- [x] Provas críticas executadas com testes automáticos para RLS + set_config em transação.
- [x] Prova de duas conexões com papéis distintos no framework (default e conexão nomeada).
- [x] Linhas de CSRF, cache e seeders atualizadas na matriz de capacidades.
- [x] docs/rotas-e-paginas.md refeito com foco em fases 0 e 1.
- [x] Checklist multi-loja consolidado para aprovação da arquitetura.
- [x] Aprovação explícita do usuário registrada.
- [x] Prova D-07 concluída: recarga offline 3/3 e atualização controlada 3/3 registradas em docs/provas/service-worker.md.

## Mudanças
| Data | Mudança | Tipo | Gates reabertos | PRD de → para | Aprovado por |
|---|---|---|---|---|---|
| 2026-12-07 | Registro do andamento técnico do Gate 4 com evidências da Etapa A. | Progresso | Nenhum | 1.0 → 1.0 | pendente |
| 2026-12-07 | Gate 4 aprovado antecipadamente em modo autônomo; decisões D-01 a D-04 e D-06 a D-09 consolidadas como [D]. | Aprovação | Nenhum | 1.0 → 1.0 | usuário |
| 2026-12-07 | Início do Gate 5 com criação de docs/plano.md e definição inicial de histórias da Fase 0. | Progresso | Nenhum | 1.0 → 1.0 | agente |
| 2026-12-07 | H02 testada: recarga com servidor desligado retornou erro de conexão; service worker registrado com escopo `/build/` e sem controle da rota raiz. | Progresso | Nenhum | 1.0 → 1.0 | agente |
| 2026-12-07 | H02 retestada após correções: escopo do SW em `/` com controlador ativo, runtime cache separado para HTML e `X-Inertia`, porém cache de navegação da rota `/` não foi populado; offline falhou 3/3 com `net::ERR_CONNECTION_REFUSED` e `chrome-error://chromewebdata/`. | Progresso | Nenhum | 1.0 → 1.0 | agente |
| 2026-12-07 | Continuidade autônoma: pré-backlog inicial de F1/F2 (H06-H14) adicionado ao plano em paralelo ao bloqueio da D-07. | Progresso | Nenhum | 1.0 → 1.0 | agente |
| 2026-12-07 | Fechamento da D-07 com evidência automatizada: offline 3/3 e mudança de versão 3/3 em docs/provas/service-worker.md; checklist do Gate 4 encerrado. | Progresso | Nenhum | 1.0 → 1.0 | agente |
