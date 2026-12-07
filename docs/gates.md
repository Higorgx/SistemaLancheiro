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

## Gate 4 — Arquitetura
Data: 2026-12-07
Resultado: aprovado (aprovação antecipada do usuário, condicionada a todos os itens passarem, exceto os que dependem de itens adiados)
Aprovado por: usuário proprietário do projeto (aprovação antecipada); conferência item a item pelo agente em 2026-12-07
Documentos: docs/arquitetura.md v0.2 (revisão de 2026-12-07), docs/decisoes.md (D-01 a D-12), docs/laravel-rust-capacidades.md, docs/rotas-e-paginas.md, docs/design.md, docs/provas/service-worker.md
Critérios não atendidos: nenhum bloqueante. Dois itens dependem de itens adiados pelo usuário (D-05 e Q-07) e estão marcados assim.
Ressalvas:
- Laravel Rust em beta 0.x; risco aceito pelo usuário (R-01). Versão fixada em 0.2.0.
- D-05 (tempo real em produção) segue [A], adiada pelo usuário; desenvolvimento usa Reverb local.
- Custos de hospedagem dependem da Q-07, adiada pelo usuário.

Checklist oficial (references/gates.md), conferido em 2026-12-07:

| # | Item | Resultado | Evidência |
|---|---|---|---|
| 1 | Documentação oficial consultada; versão e data registradas | Atendido | `docs/laravel-rust-capacidades.md`, cabeçalho: Laravel for Rust 0.2.0, consulta em 2026-12-07; URLs por recurso na matriz |
| 2 | Projeto descartável criado com `laravel new`; `Cargo.toml`, `Cargo.lock`, `package.json` e estrutura registrados | Atendido | `laravel-rust-prova/` (Cargo.toml, Cargo.lock, package.json, src/, database/); matriz, seções "Resultado da prova descartável" e "Resultado da terceira prova descartável" |
| 3 | Recursos críticos provados no projeto descartável e no banco | Atendido | RLS e duas conexões: `laravel-rust-prova/tests/tenant_probe_rls.rs` (4 testes); PWA offline e atualização: `docs/provas/service-worker.md` (3/3 e 3/3) |
| 4 | RLS provada com models, query builder e SQL direto usando `set_config(..., $1, true)` em transação | Atendido | `tenant_probe_rls.rs`: `set_config` por SQL direto (`db::query!(tx, ...)` com parâmetro vinculado), leitura por query builder do model (`TenantProbe::query()`), escrita por model (`create!`) recusada pela RLS, falha fechada sem tenant e tenant não herdado entre transações. O sistema real repete a prova na H08, incluindo leitura por SQL direto sob RLS |
| 5 | Matriz cobre todos os recursos; nenhum "Não verificado" sem decisão `[D]` | Atendido | Itens "Não verificado" da matriz e a decisão que os cobre: `task::background` → D-04 (fila persistente); tipos TS → arquitetura seção 3 (tipos manuais); webhooks → arquitetura 11.2 (rota sem sessão, verificação no adaptador, D-06); XML fiscal → Fase 13 adiada; escopo global por tenant → D-02; pt-BR → localização explícita no código (matriz); feature flags, OpenAPI e workflows → não usados (sem requisito) |
| 6 | Requisito dependente de recurso não confirmado ou com ressalva tem `[D]` do usuário | Atendido, exceto item adiado | Tempo real (RNF-14, "Documentado com ressalva") depende da D-05, adiada pelo usuário em 2026-12-07 com instrução de usar Reverb local atrás de camada única no frontend |
| 7 | Usuário informado do beta e aceitou; versão fixada no projeto real | Atendido | PRD R-01; ressalva do Gate 4 original; projeto real fixa `laravel-rust = "=0.2.0"` (arquitetura seção 3) |
| 8 | Caminho padrão do framework: um repositório, Inertia + React + TypeScript + Vite + Tailwind | Atendido | Arquitetura seções 1, 3 e 4; RT-01 e RT-02; projeto real gerado por `laravel new --rust` |
| 9 | `docs/design.md` existe e segue `frontend-design` | Atendido | `docs/design.md` (paleta, tipografia Archivo, comanda, trilho, wireframes, componentes) |
| 10 | Tokens de cor, tipografia e espaço em um único lugar | Atendido (regra); implementação na H07 | `docs/design.md` seção 7; arquivo único `resources/css/app.css` (`@theme`), definido na H07 |
| 11 | Banco escolhido com critérios respondidos | Atendido | D-01 |
| 12 | Autenticação, autorização, troca de loja e P-05 definidos | Atendido | Arquitetura seções 6.4 e 7; D-03; D-10 |
| 13 | Lista `multi-loja.md` passou por completo | Atendido | Tenant e RLS: arquitetura 6.1 a 6.4; chave composta ou validação no serviço: seção 5; jobs e webhooks: 6.4; tempo real por loja: seção 9 (canais privados por loja e teste negativo); admin cross-loja: 6.4; testes de cruzamento: 6.3 |
| 14 | Offline não contradiz Inertia | Atendido | D-07; arquitetura 8.1 a 8.6 (estado local permitido, servidor como autoridade) |
| 15 | Consumidores externos com autenticação de dispositivo, rotas próprias e decisão de hospedagem do código | Atendido | Sincronização: arquitetura 8.4; agente: seção 10 (pareamento, token com hash) e D-12 (binário do mesmo pacote) |
| 16 | `docs/rotas-e-paginas.md` cobre fases 0 e 1 com props tipadas | Atendido | `docs/rotas-e-paginas.md`, revisão de 2026-12-07 alinhada às fases do PRD |
| 17 | Rotas públicas com identificador seguro da loja | Atendido | D-09; arquitetura 6.4 (cardápio público) |
| 18 | Webhooks sem CSRF, com segredo por loja e idempotência | Atendido | Arquitetura 11.2 e 6.4 |
| 19 | Tempo real com canal, autorização por loja e teste negativo | Atendido (definição); prova na H11 | Arquitetura seção 9, "Canais e autorização" |
| 20 | API JSON tem consumidor externo que a justifica | Atendido | Sincronização do PDV e agente de impressão (D-03) |
| 21 | Cada decisão registra alternativas, motivo, aprovador e data | Atendido | `docs/decisoes.md` D-01 a D-12 |
| 22 | Cada elemento aponta para o requisito que o justifica | Atendido | "Requisitos atendidos" em cada decisão; seção 5 da arquitetura (coluna Regras) |
| 23 | Custos estimados cabem no orçamento | Depende de item adiado | Q-07 (hospedagem) e D-05 adiadas pelo usuário; arquitetura seção 13 lista o que compõe o custo |

Checklist anterior da Etapa A (mantido como histórico):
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
| 2026-12-07 | Gate 4 conferido pelo checklist oficial, item a item, com evidência; D-11 e D-12 registradas; matriz e arquitetura (PWA, canais) corrigidas. | Progresso | Nenhum | 1.1 → 1.1 | agente (aprovação antecipada do usuário) |

## Gate 5 — Planejamento
Data: 2026-12-07
Resultado: aprovado (aprovação antecipada do usuário: "aprovo antecipadamente se toda história citar o RF que cobre e todo RF tiver história")
Aprovado por: usuário proprietário do projeto (aprovação antecipada); conferência pelo agente
Documentos: docs/plano.md (revisão de 2026-12-07, H06 a H94)
Critérios não atendidos: nenhum
Evidência da condição de aprovação: verificação automática do plano em 2026-12-07 — 89 histórias, nenhuma sem RF citado, nenhum RF-01 a RF-25 sem história (tabela "Cobertura" de docs/plano.md). H06 e H07 são de fundação e citam os RF que sustentam.
Ressalvas:
- F12, F13 e F15 planejadas e adiadas pelo usuário (Q-03, Q-04, Q-05, Q-08); interface e provedores falsos entram na H13.
- Conteúdo dos três modelos prontos não está detalhado nos requisitos: será registrado como [A] na H16 e é alterável pelo proprietário (RF-01 CA3).

## Gate 6 — Autorização
Data: 2026-12-07
Resultado: aprovado
Aprovado por: usuário proprietário do projeto, na instrução de execução autônoma de 2026-12-07
Documentos: docs/plano.md
Modo de execução: autônomo; o agente executa as Fases 0 a 11 e a 14 sem parar entre fases; ao fim de cada fase escreve `docs/relatorios/fase-N.md` com revisão independente por subagente; o usuário valida depois pelos relatórios.
Onde testar: execução local (comando, endereço e usuários de teste em cada relatório de fase).
Ambiente: Rust 1.100.1, Node 23.11.1, Laravel CLI 0.5.2, PostgreSQL 18 em container local (D-11).
Ressalvas: PU-010 (papel no banco da máquina) não bloqueia.

| 2026-12-07 | Plano completo (H06 a H94) gerado; Gates 5 e 6 registrados conforme aprovação antecipada. | Aprovação | Nenhum | 1.1 → 1.1 | usuário (antecipada) |
