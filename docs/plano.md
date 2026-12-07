# Plano de desenvolvimento — Sistema Lancheiro

Referente ao PRD v1.0 e à arquitetura de 2026-12-07.

## Visão das fases
| Fase | Objetivo | Histórias | O que o usuário verá | Estado |
|---|---|---|---|---|
| F0 | Prova técnica final, baseline de execução e validação offline | H01-H05 | Evidências técnicas consolidadas e checklist de arquitetura fechado | Em andamento |
| F1 | Criar loja, login e configuração inicial | H06-H10 | Primeira loja criada e acesso inicial funcional | Pendente |
| F2 | Usuários, perfis e permissões | H11-H14 | Convite de usuário e controle de perfil por loja | Pendente |
| F3 | Catálogo de produtos, adicionais e combos | H15-H20 | Cadastro de produto com variações e combos | Pendente |
| F4 | PDV de balcão e fluxo de venda | H21-H28 | Venda completa no caixa com fechamento de pedido | Pendente |
| F5 | Caixa e recebimento | H29-H34 | Abertura/fechamento de caixa e registro de recebimentos | Pendente |
| F6 | Impressão por ponto e comanda | H35-H40 | Comandas e fichas por estação | Pendente |
| F7 | Cliente e correções de venda | H41-H46 | Cadastro de cliente e operações de cancelamento/estorno/reabertura | Pendente |
| F8 | Estoque, compras e ficha técnica | H47-H56 | Controle de estoque com baixa automática e compras | Pendente |
| F9 | Operação com internet instável | H57-H64 | Fluxo local-first validado com reconciliação | Pendente |
| F10 | Cardápio digital e delivery próprio | H65-H72 | Cardápio público com carrinho e pedido | Pendente |
| F11 | Mesa e WhatsApp | H73-H78 | Comandas de mesa e entrada de pedido por WhatsApp | Pendente |
| F12 | Pix e link de pagamento | H79-H84 | Cobrança por Pix/link em sandbox | Adiada |
| F13 | Nota fiscal (NFC-e) | H85-H92 | Emissão fiscal em sandbox e trilha de contingência | Adiada |
| F14 | Financeiro e relatórios | H93-H98 | Relatórios básicos e visão financeira mínima | Pendente |
| F15 | Administração SaaS e assinatura | H99-H106 | Gestão de plano, assinatura e visão da plataforma | Adiada |

## O que o usuário precisa providenciar
| Item (conta, credencial, domínio, acesso) | Para qual fase | Estado |
|---|---|---|
| Conta sandbox em provedor fiscal (Q-03) | F13 | Pendente |
| Conta sandbox em provedor Pix/link (Q-04) | F12 | Pendente |
| Provedor de cobrança da assinatura (Q-05) | F15 | Pendente |
| Validação com contador das obrigações fiscais reais (Q-08) | F13 | Pendente |
| Impressora térmica ESC/POS para prova física | F6 | Pendente |

## Fase F0 — Prova técnica final
Objetivo: fechar evidências técnicas do Gate 4 e concluir validações pendentes de operação local-first.
O que o usuário verá: painel e documentação com status consolidado de arquitetura e plano.
O que os testes automáticos não cobrem: experiência real de operação com servidor desligado e prova física de impressão.
Riscos e resposta: risco principal é divergência offline/PWA; resposta é checklist com evidência executável e registro de resultado.
Concluída quando: evidências de offline, atualização e checklist técnico estiverem registradas e revisadas.

### Épico: Consolidação de arquitetura

#### H01 Estruturar plano por fases
Requisitos: RF-01 a RF-25, D-01 a D-09.
Depende de: Gate 4 aprovado.
Como responsável do projeto, quero um plano faseado para executar o desenvolvimento sem perder prioridade de negócio.
Critérios de aceite:
  CA1. docs/plano.md criado com fases, objetivo e estado.
  CA2. Itens dependentes do usuário listados por fase.
Tarefas:
  1. Criar estrutura de fases e mapear requisitos por macro-etapas.
  2. Registrar itens pendentes do usuário por fase.
Testes automáticos:
  - Não se aplica.
Feito quando: plano inicial versionado e consistente com status/gates.

#### H02 Provar comportamento offline com servidor desligado
Requisitos: RF-23.
Depende de: build frontend com service worker.
Estado: concluida (evidencia em docs/provas/service-worker.md).
Como operador de caixa, quero abrir a tela essencial sem internet para não parar venda no pico.
Critérios de aceite:
  CA1. Primeiro acesso com servidor ativo instala os assets.
  CA2. Reabertura com servidor desligado retorna tela utilizável de prova.
Tarefas:
  1. Escopo em raiz com `sw.js` gerado em `public/` e registro em `/sw.js`.
  2. Runtime cache de navegacao para HTML em `NetworkFirst` e respostas `X-Inertia` sem cache.
  3. Prova com ordem controlada: ativar controlador, recarregar online, desligar servidor e recarregar 3 vezes.
Testes automáticos:
  - Obrigatorio Fase 0: `node e2e/offline-sw.test.cjs` com aprovacao 3/3.
Feito quando: evidência de prova offline registrada.

#### H03 Validar atualização de versão com PDV aberto
Requisitos: RNF-16.
Depende de: H02.
Como operador, quero atualização segura para não perder venda em andamento.
Critérios de aceite:
  CA1. Comportamento de recarregamento documentado.
  CA2. Condição de segurança para recarga registrada.
Tarefas:
  1. Testar reação do Inertia a mudança de versão.
  2. Registrar política de recarga segura.
Testes automáticos:
  - Obrigatorio Fase 0: `node e2e/version-update.test.cjs` com aprovacao 3/3.
Feito quando: política de atualização registrada com evidência.

#### H04 Consolidar checklist técnico de arquitetura
Requisitos: Gate 4.
Depende de: H02 e H03.
Como responsável técnico, quero checklist fechado para iniciar implementação com risco controlado.
Critérios de aceite:
  CA1. Checklist técnico atualizado sem itens bloqueantes.
  CA2. Pendências não bloqueantes apontam para documento de pendências.
Tarefas:
  1. Revisar docs/gates.md item a item.
  2. Atualizar docs/laravel-rust-capacidades.md e dashboard.
Testes automáticos:
  - Não se aplica.
Feito quando: checklist fechado e rastreável.

#### H05 Preparar entrada do Gate 5
Requisitos: metodologia da skill.
Depende de: H01-H04.
Como responsável de produto, quero backlog inicial por história para iniciar codificação com critérios claros.
Critérios de aceite:
  CA1. Próximas fases com histórias iniciais mapeadas.
  CA2. Plano pronto para revisão de Gate 5.
Tarefas:
  1. Definir histórias candidatas das fases F1 e F2.
  2. Anexar cobertura de requisitos no plano.
Testes automáticos:
  - Não se aplica.
Feito quando: plano pronto para revisão do Gate 5.

### Pré-backlog inicial (paralelo ao bloqueio D-07)

F1 — Criar loja, login e configuração inicial:
- H06 Criar loja por autoatendimento com validações mínimas de cadastro. (em andamento: migration e model iniciais criados em laravel-rust-prova)
- H07 Criar usuário proprietário inicial e sessão autenticada.
- H08 Configurar dados básicos da loja (nome fiscal, endereço, telefone, timezone).
- H09 Garantir isolamento de tenant no onboarding da loja.
- H10 Tela de confirmação de ambiente pronto para operar.

F2 — Usuários, perfis e permissões:
- H11 Convidar usuário por email com token de aceitação.
- H12 Aceitar convite e vincular usuário à loja.
- H13 Perfis base (proprietário, gerente, operador de caixa).
- H14 Regras de autorização por ação crítica (caixa, estorno, catálogo, relatórios).

## Trilhas transversais
- Integrações externas: adaptadores substituíveis por provedor.
- Dados de teste e ambientes: sandbox para fiscal e Pix.
- Infraestrutura e deploy: validar custos e risco de tempo real.
- Dados iniciais / migração: sem migração legada confirmada até o momento.
- Atualização do framework (história própria quando ocorrer): pendente.
- API JSON para consumidores externos (se aprovada no Gate 4): aprovada para sincronização e agente de impressão.

## Cobertura
| Requisito | Histórias |
|---|---|
| RF-01 a RF-25 | Pendente de detalhamento em histórias de F1-F15 |
| RF-23 | H02, H03 |
| RNF-16 | H03 |

## Testes obrigatórios por fase

Fase 0 (obrigatórios):
- Teste de navegador offline: `e2e/offline-sw.test.cjs` aprovado em 3/3.
- Teste de navegador de mudança de versão: `e2e/version-update.test.cjs` aprovado em 3/3.

Fase 9 (obrigatórios):
- Reexecução dos dois testes de navegador em cenário de operação com internet instável.
- Complemento não bloqueante: Safari e Firefox; troca de service worker em espera; PDV real com IndexedDB.

## Histórias de correção e pendências aceitas
| Id | Origem (fase, relato) | Descrição | Fase em que será feita |
|---|---|---|---|
| C-001 | Gate 4 | Prova offline com servidor desligado aprovada e registrada em docs/provas/service-worker.md | F0 |
| C-002 | Gate 4 | Política de atualização Inertia com fila pendente aprovada e registrada em docs/provas/service-worker.md | F0 |
| C-003 | H02 | Pendências não bloqueantes para Fase 9: Safari/Firefox, SW em espera e PDV real com IndexedDB | F9 |
