# Plano de desenvolvimento — Sistema Lancheiro

Referente ao PRD v1.3, a `docs/requisitos.md` e à arquitetura 0.4 (revisão de 2026-12-07).

Numeração global de histórias: H01 a H05 são as histórias de documentação já feitas antes do projeto real. Os nomes de H06 a H14 do pré-backlog antigo foram substituídos por este plano; nenhum código foi feito com eles.

## Definição de feito

História pronta quando:
- cada critério de aceite tem teste automático que falha se o comportamento quebrar;
- o conjunto rápido passa (`scripts/rapido.sh`: `cargo fmt --check`, testes Rust de unidade e integração, verificação de tipos do frontend), mais o teste de navegador da própria história; a suíte inteira (`scripts/suite.sh`: o conjunto rápido mais lint, build do Vite e todos os testes de navegador com as capturas) roda no fim da fase (docs/relatorios/tempo-da-suite.md);
- toda tabela de loja criada tem `tenant_id`, RLS forçada e entra no teste de cruzamento entre duas lojas;
- `docs/rotas-e-paginas.md`, `docs/status.md`, `docs/diario.md` e o bloco de dados do painel estão atualizados;
- telas novas ou alteradas seguem `docs/design.md` (carregando, vazio, erro, sucesso) e foram revisadas com `web-design-guidelines`;
- tela nova usa a estrutura do aplicativo (moldura Retaguarda ou Operação, docs/design.md, 12), funciona nos dois temas, segue a seção de movimento (15) e entra no menu só quando existe, filtrada pelo perfil;
- um commit `HXX: descrição (RF-xx)`.

História com critério de aceite pela metade não conta como feita: fica "parcial" em `docs/status.md`, aqui e no painel, com o que falta e em qual fase entra, até o critério inteiro ter teste (regra do usuário, 2026-12-08).

Teste de navegador novo prepara os próprios dados ou roda em loja própria (`lojaPropria` em `e2e/ajuda.ts`), sem depender do que outro teste deixou no banco (C-011). Os testes de navegador rodam em paralelo, cada processo com servidor e banco próprios (`e2e/base.ts`); teste que falha no paralelo revela estado compartilhado e é corrigido no teste, nunca tirado do paralelo.

Fase pronta quando: todas as histórias feitas, suíte completa passando, revisão independente por subagente registrada em `docs/relatorios/fase-N.md` com correções aplicadas, tag `fase-N`.

Checklist de interface de cada fase (no relatório):
- [ ] toda tela nova usa a estrutura do aplicativo;
- [ ] funciona nos dois temas, com capturas em computador e celular salvas em `docs/relatorios/telas/`;
- [ ] segue a seção de movimento de `docs/design.md` (tokens, menos movimento conferido);
- [ ] revisada com `web-design-guidelines`, com achados e correções no relatório.

Modo de execução: autônomo, por decisão do usuário de 2026-12-07. Ao fim de cada fase o agente escreve o relatório e segue para a próxima fase sem esperar validação; o usuário valida depois pelos relatórios.

## Visão das fases
| Fase | Objetivo | Histórias | O que o usuário verá | Estado |
|---|---|---|---|---|
| F0 | Fundação e prova técnica no projeto real | H06–H15, H99 | Login, PDV abrindo sem servidor, canal da cozinha por loja, fila de impressão simulada | Feita (tag fase-0, relatório em docs/relatorios/fase-0.md) |
| F1 | Criar loja, login e configuração inicial | H16–H18 | Cadastro próprio da loja com modelo pronto e configurações | Feita (tag fase-1, relatório em docs/relatorios/fase-1.md) |
| F2 | Usuários, perfis e permissões | H19–H25 | Convites, perfis, limites e autorização na hora | Feita (tag fase-2, relatório em docs/relatorios/fase-2.md) |
| F3 | Produtos, categorias, adicionais e combos | H26–H30 | Cadastro de produto com opções e combos | Feita (tag fase-3, relatório em docs/relatorios/fase-3.md) |
| F4 | PDV de balcão | H31–H35 | Venda rápida com opções, observação e comanda na cozinha | Feita (tag fase-4, relatório em docs/relatorios/fase-4.md) |
| F5 | Caixa e recebimento local | H36–H40, H100–H102 | Abrir caixa, receber (inclusive Pix pela chave), sangria, suprimento e fechar com diferença | Feita (tag fase-5, relatório em docs/relatorios/fase-5.md) |
| F6 | Impressão de comanda, pontos e estações | H41–H46 | Impressoras, pontos, estações, fila e reimpressão | Feita com a H42 parcial (C-010); tag fase-6, relatório em docs/relatorios/fase-6.md |
| F7 | Cliente e correções de venda | H47–H51 | Cadastro de cliente e cancelamento/estorno/reabertura auditados | Feita (tag fase-7, relatório em docs/relatorios/fase-7.md) |
| F8 | Estoque, fornecedores, compras e ficha técnica | H52–H58 | Compras, ficha técnica, baixa automática, perdas, inventário | Feita (tag fase-8, relatório em docs/relatorios/fase-8.md) |
| F9 | Operação com internet instável | H59–H63 | Venda sem internet reconciliada sem duplicar | Feita com a H59 parcial (C-013); tag fase-9, relatório em docs/relatorios/fase-9.md |
| F10 | Cardápio digital e delivery próprio | H64–H69 | Cardápio por link/QR e delivery com taxa e status | Feita (tag fase-10, relatório em docs/relatorios/fase-10.md) |
| F11 | Mesa e WhatsApp | H70–H74, H95–H98 | Mesas, comandas, divisão de conta e modos de WhatsApp, inclusive conexão por QR Code | Feita (tag fase-11, relatório em docs/relatorios/fase-11.md) |
| F12 | Pix e link de pagamento em sandbox | H75–H77 | Cobrança Pix/link com baixa automática | Adiada (Q-04) |
| F13 | NFC-e em sandbox | H78–H83 | Emissão, cancelamento, contingência e inutilização | Adiada (Q-03, Q-08) |
| F14 | Financeiro e relatórios | H84–H90 | Contas, fluxo e relatórios por perfil | Feita (tag fase-14, relatório em docs/relatorios/fase-14.md) |
| F15 | Administração SaaS e assinatura | H91–H94 | Planos, teste grátis, suspensão e suporte | Absorvida pela F22 (pedido do usuário, 2026-12-10) |
| F16 | Polimento e ligações entre telas (pedido do usuário, 2026-12-09) | H104–H111 | PDV mais rápido, conversas do WhatsApp com cadastro rápido, busca, cozinha com som e atraso | Feita |
| F17 | Números que ajudam a decidir e operação do dia (pedido do usuário, 2026-12-09) | H112–H114 | Painel comparado, acerto do entregador, compra preenchida pelo estoque baixo | Feita |
| F18 | Sem sair da tela: PDV, compras e WhatsApp (pedido do usuário, 2026-12-09) | H115–H119 | Caixa e cliente abertos no PDV, compra a prazo, fornecedor com histórico, pedido do WhatsApp no PDV | Feita |
| F19 | Balcão, cozinha e entrega (pedido do usuário, 2026-12-09) | H140–H144 | Desfazer o pronto, painel de senha, link do entregador, PDV no celular, duração do estoque | Feita |
| F20 | Cardápio digital: funcionamento e mesa (pedido do usuário, 2026-12-09) | H120–H125 | Horário e pausa, pedido mínimo, chamar o garçom, prévia do link, pedir de novo, taxa de serviço | Feita |
| F21 | Decisões sensíveis respondidas (Q&A com o usuário, 2026-12-10) | H145–H149 | RLS no login, aviso da chave Pix, pessoa "Cardápio online" e limites, conta ligada ao fornecedor, status do pedido a quem já falou com a loja | Feita |
| F22 | Painel da plataforma (pedido do usuário, 2026-12-10) | H150–H159 | Equipe com papéis, lojas com retrato de uso, planos e funcionalidades, assinatura com teste, inadimplência, suporte auditado, ações controladas, métricas, comunicados; Asaas real depois da PU-004 | Em andamento |
| F23 | iFood por integração direta (D-100) | H160–H165 | Pedidos do iFood entram no PDV e na cozinha; status volta ao iFood | Planejada, depois da F13; depende de CNPJ do usuário |

Ordem de execução combinada com o usuário: F0 a F11, depois F14. F12, F13 e F15 ficam planejadas e adiadas; a interface dos adaptadores e os provedores falsos entram na H13.

## O que o usuário precisa providenciar
| Item | Para qual fase | Estado |
|---|---|---|
| Conta sandbox em provedor fiscal (Q-03) | F13 | Pendente (PU-002) |
| Conta sandbox em provedor Pix/link (Q-04) | F12 | Pendente (PU-003) |
| Provedor de cobrança da assinatura (Q-05) | F15 | Pendente (PU-004) |
| Validação com contador das obrigações fiscais reais (Q-08) | F13 em produção | Pendente (PU-005) |
| Impressora térmica ESC/POS física | Validação física da F6 | Pendente (PU-012) |
| Papel `lancheiro_dev` válido no PostgreSQL da máquina | Nenhuma (container local em uso) | Pendente (PU-010) |

## Fase F0 — Fundação e prova técnica
Objetivo: criar o projeto real e provar nele os riscos técnicos (RT-06, RT-07): login multi-loja com RLS, PDV abrindo sem servidor, tempo real por loja, fila de impressão, adaptadores fiscal e Pix e sincronização idempotente.
O que o usuário verá: tela de login, painel da loja, troca de loja, PDV que abre com o servidor desligado e aviso de nova versão adiado com vendas pendentes.
O que os testes automáticos não cobrem: impressora física (PU-012), Safari/Firefox (PU-007), latência real da cozinha em piloto (PU-013).
Riscos e resposta: framework beta (R-01) → versão fixada e falha registrada em `docs/erros.md`; RLS com o pool do framework → teste de cruzamento desde a H08.
Concluída quando: todas as histórias feitas, suíte completa verde, revisão independente registrada, tag `fase-0`.

### Épico: Projeto e base visual

#### H06 Projeto real, versão fixada e suíte completa
Requisitos: fundação (RT-01, RT-02, RT-04; base de RF-01 a RF-25).
Depende de: Gate 4.
Como responsável técnico, quero o projeto real na raiz com a versão fixada e uma suíte única para que toda história tenha o mesmo critério de pronto.
Critérios de aceite:
  CA1. `Cargo.toml` fixa `laravel-rust = "=0.2.0"`; `Cargo.lock` versionado.
  CA2. `scripts/suite.sh` roda formatação, testes Rust, tipos, build e testes de navegador, e para no primeiro erro.
  CA3. A rota `/up` responde 200 e a aplicação abre no navegador sem erro de script (a exigência de login entra na H09, CA5).
  CA4. `.env` fora do Git; `.env.example` sem segredo.
Tarefas:
  1. Gerar com `laravel new --rust` em pasta temporária e trazer para a raiz, preservando `docs/`, `dashboard/`, `.github/` e `.claude/`.
  2. Fixar versão, configurar bancos `lancheiro_desenvolvimento`, `lancheiro_teste` e `lancheiro_e2e` e os papéis da aplicação (`scripts/preparar-banco.sh`).
  3. Escrever `scripts/suite.sh` e o workflow de CI equivalente.
Testes automáticos: integração (`/up`), verificação do `Cargo.toml` e do `Cargo.lock` (exigem `0.2.0`), verificação do `.gitignore` e do `.env.example`, navegador (`e2e/projeto.spec.ts`).
Feito quando: definição de feito + commit `H06: projeto real e suíte completa`.

#### H07 Tokens de design, fonte Archivo e layouts base
Requisitos: RF-23 (CA6: o trilho mostra pendências), RNF-01, RNF-07; fundação de telas (`docs/design.md`).
Depende de: H06.
Como operador, quero telas com a identidade da lanchonete legíveis no balcão para errar menos no pico.
Critérios de aceite:
  CA1. Cores, tipografia e espaço definidos só em `resources/css/app.css` (`@theme`); nenhuma outra folha define cor.
  CA2. Fonte Archivo vem do build (`@fontsource-variable/archivo`), sem fonte externa.
  CA3. Layout de operação com o trilho (loja e caixa, conexão, vendas a sincronizar, operador) e layout de retaguarda com menu.
  CA4. Componentes base: botão principal, secundário, destrutivo, campo, selo, aviso, comanda.
Tarefas:
  1. Tokens e fonte. 2. Layouts e componentes. 3. Página de erro com os estados.
Testes automáticos: verificação de build (nenhuma URL de fonte externa no CSS gerado, `woff2` presente); verificação de tipos; navegador: trilho visível na tela do PDV.
Feito quando: definição de feito + commit `H07: tokens, fonte e layouts base`.

### Épico: Lojas, acesso e isolamento

#### H08 Lojas, usuários, perfis e vínculos com RLS forçada
Requisitos: RN-01, RNF-02, RF-19 (base de perfis), D-02, D-10.
Depende de: H06.
Como dono de loja, quero que nenhuma outra loja veja ou altere meus dados.
Critérios de aceite:
  CA1. Papéis de banco separados: dono das tabelas (migrações), `lancheiro_app_loja` (requisições de loja) e `lancheiro_app_plataforma` (login, troca de loja, convites, administração).
  CA2. Toda tabela com `tenant_id` tem RLS habilitada e forçada com a política padrão; um teste lista as tabelas do banco e falha se alguma com `tenant_id` não tiver RLS forçada.
  CA3. Consulta de loja sem loja ativa falha (falha fechada).
  CA4. Com a loja A ativa, leitura, escrita, atualização e exclusão de linhas da loja B não acontecem, por model, query builder e SQL direto.
  CA5. O papel de plataforma não lê tabelas de loja que não sejam vínculos e convites.
Tarefas:
  1. Migrations: `lojas`, `users`, `perfis`, `vinculos_loja_usuario`, função de política e papéis.
  2. Ponto único `tenant::em_loja(tenant_id, |tx| ...)` que abre a transação e aplica `set_config` com parâmetro.
  3. Teste de cruzamento (`tests/integracao/cruzamento_lojas.rs`), que cresce a cada tabela de loja nova.
Testes automáticos: integração no banco de teste (CA1 a CA5).
Feito quando: definição de feito + commit `H08: lojas, usuários e isolamento por RLS`.

#### H09 Login, bloqueio por tentativas, logout e troca de loja
Requisitos: RNF-12, RN-01, RF-19.
Depende de: H07, H08.
Como operador, quero entrar com e-mail e senha e escolher a loja em que vou trabalhar.
Critérios de aceite:
  CA1. Senha guardada com hash bcrypt; senha errada não entra e mostra erro no campo.
  CA2. Após 5 falhas em um minuto para o mesmo e-mail e IP, a resposta é 429.
  CA3. Sessão expira conforme `SESSION_LIFETIME` e logout encerra a sessão.
  CA4. Usuário com vínculo em duas lojas troca a loja ativa e deixa de ver dados da anterior.
  CA5. Troca para loja sem vínculo responde 404; rota de loja sem login redireciona para `/login`.
Tarefas:
  1. Páginas `Auth/Login` e `Lojas/Escolher`; handlers `sessions`, `lojas_ativas`.
  2. Middleware que resolve a loja ativa da sessão e confere o vínculo a cada requisição.
Testes automáticos: integração CA1 a CA5; navegador: login e troca de loja.
Feito quando: definição de feito + commit `H09: login, bloqueio e troca de loja`.

### Épico: Prova técnica no projeto real

#### H10 PDV instalável que abre sem servidor e atualização adiada
Requisitos: RF-23 (CA2 base), RNF-15, RNF-16.
Depende de: H07, H09.
Como operador de caixa, quero abrir o PDV mesmo com o servidor fora do ar e não perder venda quando sai versão nova.
Critérios de aceite:
  CA1. Manifesto, ícones e `/sw.js` com escopo `/` são gerados no build.
  CA2. Depois de um primeiro acesso online, `/pdv` recarrega com o servidor desligado (cache só da rota do PDV).
  CA3. Outras rotas não são servidas do cache sem rede.
  CA4. Com venda pendente, mudança de versão não recarrega a página; o aviso "Nova versão disponível" aparece; com a fila vazia, a atualização acontece.
Tarefas:
  1. `vite-plugin-pwa` com a configuração da arquitetura, seção 4.
  2. `resources/js/pwa.ts` e fila local mínima no IndexedDB para contar pendências.
  3. Playwright como dependência de desenvolvimento; testes `e2e/pdv-offline.spec.ts` e `e2e/atualizacao-versao.spec.ts`.
Testes automáticos: navegador (CA1 a CA4).
Feito quando: definição de feito + commit `H10: PDV offline e atualização segura`.

#### H11 Tempo real local: canal da cozinha por loja
Requisitos: RF-02 (comanda na cozinha), RNF-14, RT-07.
Depende de: H09.
Como cozinheiro, quero receber o pedido sem recarregar a tela, só da minha loja.
Critérios de aceite:
  CA1. Usuário com vínculo ativo na loja A assina `loja.{A}.cozinha`.
  CA2. Usuário da loja A não assina `loja.{B}.cozinha` (recusa).
  CA3. Evento de pedido confirmado é transmitido no canal da própria loja, com payload mínimo.
  CA4. Frontend usa uma camada única de atualização (`resources/js/tempo-real.ts`).
Tarefas:
  1. Canais em `src/routes/channels.rs`; evento `PedidoConfirmado`. 2. Camada única no frontend com Echo/Reverb local.
Testes automáticos: integração (autorização do canal, `broadcast::fake`).
Feito quando: definição de feito + commit `H11: canal da cozinha por loja`.

#### H12 Fila de impressão e agente com impressora simulada
Requisitos: RF-06 (CA4), RF-18 (CA4), RNF-06, INT-05, R-03.
Depende de: H08.
Como operador, quero que uma comanda não se perca quando a impressora falha.
Critérios de aceite:
  CA1. Documento de impressão nasce na fila com UUID, loja, tipo, conteúdo e estado `pendente`.
  CA2. O agente autenticado por token da loja busca só documentos da própria loja.
  CA3. A impressora simulada grava o ESC/POS em arquivo; sucesso marca `impresso`.
  CA4. Falha marca `falha`, mantém o documento na fila para nova tentativa e conta tentativas.
  CA5. Documento repetido (mesmo UUID) não imprime duas vezes no agente.
Tarefas:
  1. Tabelas `agentes_impressao` (token com hash) e `documentos_impressao` com RLS. 2. Rotas `/agente/*`. 3. Binário `examples/agente_impressao.rs` com saída em arquivo.
Testes automáticos: integração (CA1 a CA4), unidade do agente (CA3, CA5).
Feito quando: definição de feito + commit `H12: fila de impressão e agente simulado`.

#### H13 Adaptadores fiscal e Pix/link com provedor falso
Requisitos: RF-11 (interface), RF-14 (interface), D-06, RT-07.
Depende de: H08.
Como responsável técnico, quero trocar provedor fiscal ou de pagamento sem mexer em venda, caixa ou estoque.
Critérios de aceite:
  CA1. Traits `ProvedorFiscal` (autorizar, cancelar, inutilizar, consultar) e `ProvedorPagamento` (criar cobrança, consultar, cancelar, verificar webhook).
  CA2. Provedores falsos determinísticos implementam os traits sem rede.
  CA3. Cobrança repetida com a mesma chave de idempotência devolve a mesma cobrança.
  CA4. Nenhuma credencial real é lida; o provedor ativo vem da configuração e o padrão é o falso.
Tarefas:
  1. `src/adapters/fiscal`, `src/adapters/pagamentos`. 2. Testes de contrato que rodam contra o provedor falso.
Testes automáticos: unidade (CA1 a CA4).
Feito quando: definição de feito + commit `H13: adaptadores fiscal e Pix com provedor falso`.

#### H14 Sincronização idempotente de eventos do aparelho
Requisitos: RF-23 (CA3, CA5), D-07, D-09.
Depende de: H09.
Como operador, quero que a venda feita sem internet seja enviada uma vez só quando a conexão voltar.
Critérios de aceite:
  CA1. `POST /sync/eventos` recebe lote com UUID, tipo, aparelho, sequência e dados; responde o estado de cada evento.
  CA2. Evento com UUID repetido devolve o resultado anterior sem novo efeito.
  CA3. Evento de tipo desconhecido fica `rejeitado` com motivo; nenhum evento é descartado em silêncio.
  CA4. Evento de outra loja ou sem sessão é recusado.
Tarefas:
  1. Tabela `eventos_sincronizacao` com RLS. 2. Serviço de aplicação por tipo (tipos entram nas fases seguintes). 3. Cliente no PDV que envia a fila local.
Testes automáticos: integração (CA1 a CA4).
Feito quando: definição de feito + commit `H14: sincronização idempotente`.

#### H15 Dados de demonstração: duas lojas e usuários de cada perfil
Requisitos: fundação (RF-19 CA1, RF-01); pedido do usuário.
Depende de: H08, H09.
Como usuário que vai testar, quero entrar com usuários prontos de cada perfil em duas lojas.
Critérios de aceite:
  CA1. `laravel db:seed` cria "Lancheria do Zé" e "Hamburgueria Centro" com proprietário, gerente, vendedor e contador em cada uma; o contador é o mesmo login nas duas.
  CA2. O seeder pode rodar duas vezes sem duplicar.
Tarefas: seeder em `database/seeders/`, ampliado a cada fase com os dados novos.
Testes automáticos: integração (CA1, CA2).
Feito quando: definição de feito + commit `H15: dados de demonstração`.

#### H99 Estrutura do aplicativo, temas e movimento (pedido do usuário)
Requisitos: pedido do usuário "MUDANÇA DE INTERFACE" de 2026-12-07; D-19; docs/design.md, 12 a 15.
Depende de: H07, H09.
Como pessoa da loja, quero uma interface profissional e igual em todas as telas, no tema claro ou escuro.
Critérios de aceite:
  CA1. Retaguarda com barra superior fixa (recolher menu, loja com troca, conexão e vendas a sincronizar, tema, menu da pessoa), menu lateral recolhível lembrado por pessoa, em grupos, filtrado por perfil e sem link morto; gaveta no celular.
  CA2. PDV em modo de operação: só o trilho fixo; o botão Menu do trilho abre a mesma navegação como gaveta.
  CA3. Temas claro, escuro e seguir o sistema, por pessoa, aplicados antes da primeira pintura; contraste de 4,5:1 nos dois temas.
  CA4. Painel com indicadores do dia, primeiros passos com progresso, avisos, últimos pedidos e atalho; esqueleto enquanto carrega.
  CA5. Avisos rápidos, confirmação de ação destrutiva com foco no botão seguro, páginas próprias de erro, "R$" e datas brasileiras.
  CA6. Movimento por tokens; com menos movimento, nada se desloca: só esmaece.
  CA7. Dados de exemplo com nomes de pessoa (o cardápio de exemplo entra na F3, D-22).
Testes automáticos: navegador (CA1 a CA6, capturas nos dois temas em computador e celular), integração (perfil compartilhado, PDV fechado ao contador, seeder).
Feito quando: definição de feito + commit `H99: estrutura do aplicativo, temas e movimento`.

## Fase F1 — Criar loja, login e configuração inicial
Objetivo: proprietário cria a própria loja, escolhe um modelo pronto e ajusta a configuração (RF-01, UC-01).
O que o usuário verá: tela de cadastro, escolha entre "Só delivery", "Balcão + mesas" e "Hamburgueria completa", configurações da loja e o botão de instalar o aplicativo.
O que os testes automáticos não cobrem: instalação em Safari iPhone/iPad e Android real (RNF-15).
Riscos e resposta: o conteúdo de cada modelo não está detalhado nos requisitos → mapeamento registrado como [A] em `docs/decisoes.md`, alterável depois pelo proprietário (RF-01 CA3).
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-1`.

### Épico: Autoatendimento

#### H16 Proprietário cria conta e loja com modelo pronto
Requisitos: RF-01 (CA1, CA2, erro), RN-02, UC-01.
Depende de: F0.
Como proprietário, quero criar minha loja sozinho escolhendo um modelo pronto.
Critérios de aceite:
  CA1. Cadastro cria usuário, loja com identificador público não sequencial, vínculo de proprietário e os quatro perfis padrão, tudo numa transação.
  CA2. O modelo escolhido aplica a configuração inicial (módulos ativáveis e valores padrão).
  CA3. Erro em qualquer passo não deixa loja, usuário ou vínculo pela metade; e-mail já cadastrado é recusado no campo.
  CA4. A loja nova não enxerga dados de outra loja (cruzamento).
Tarefas: rotas `/cadastro`, serviço `lojas::criar`, página `Cadastro/Create`.
Testes automáticos: integração CA1 a CA4; navegador: cadastro completo.
Feito quando: definição de feito + commit `H16: criar loja com modelo pronto (RF-01)`.

#### H17 Proprietário altera configuração e reaplica modelo sem duplicar
Requisitos: RF-01 (CA3).
Depende de: H16.
Como proprietário, quero mudar a configuração inicial depois.
Critérios de aceite:
  CA1. Proprietário altera nome, telefone e módulos ativáveis (mesa, WhatsApp, cardápio, impressão, Pix, link, delivery, fiscal, perfis personalizados, cozinha por estação).
  CA2. Reaplicar um modelo altera a configuração sem duplicar perfis nem registros.
  CA3. Gerente, vendedor e contador recebem 403 na configuração geral (RN-14).
Tarefas: `/configuracoes`, `/configuracoes/modelo`, página `Configuracoes/Edit`.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H17: alterar configuração da loja (RF-01)`.

#### H18 Instalar o aplicativo e painel inicial com estados
Requisitos: RF-01 (entrega da fase), RNF-15.
Depende de: H10, H16.
Como proprietário, quero instalar o sistema no computador do caixa e ver por onde começar.
Critérios de aceite:
  CA1. Quando o navegador oferece instalação, o painel mostra "Instalar o Lancheiro"; instalado, o botão some.
  CA2. Painel mostra o próximo passo quando a loja não tem produtos (estado vazio) e o nome da loja ativa.
Tarefas: componente de instalação; painel `Painel/Index` com estados.
Testes automáticos: integração (props do painel); navegador (botão de instalação com evento simulado, estado vazio).
Feito quando: definição de feito + commit `H18: instalação e painel inicial (RF-01)`.

## Fase F2 — Usuários, perfis e permissões
Objetivo: convites, perfis padrão e personalizados, limites e autorização sensível na hora (RF-19, RN-02 a RN-04).
O que o usuário verá: lista de usuários, convite por e-mail (registrado no log em desenvolvimento), perfis editáveis, segundo fator do proprietário.
O que os testes automáticos não cobrem: entrega real de e-mail (transporte `log` em desenvolvimento).
Riscos e resposta: matriz de permissões extensa → um único ponto de verificação no Rust, testado por perfil.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-2`.

#### H19 Perfis padrão e matriz de permissões no servidor
Requisitos: RF-19 (CA1), RNF-03, matriz de permissões.
Depende de: H16.
Como proprietário, quero que cada perfil só faça o que a matriz permite.
Critérios de aceite:
  CA1. Loja nova tem Proprietário, Gerente, Vendedor e Contador com as permissões da matriz.
  CA2. Toda rota de loja verifica a permissão no servidor; sem permissão, 403 sem dados.
  CA3. Permissões chegam à página só como conveniência para esconder botões.
Testes automáticos: unidade (matriz por perfil), integração (403 por perfil em rotas existentes).
Feito quando: definição de feito + commit `H19: perfis padrão e permissões (RF-19)`.

#### H20 Convite por e-mail e aceite
Requisitos: RF-19 (comportamento, erro).
Depende de: H19.
Como proprietário, quero convidar uma pessoa e atribuir um perfil.
Critérios de aceite:
  CA1. Proprietário convida por e-mail com perfil; token aleatório com validade; e-mail enviado pela fila.
  CA2. Aceite com token válido cria ou vincula o usuário à loja com o perfil.
  CA3. Token inválido, vencido ou usado é recusado.
  CA4. Gerente só convida vendedor; vendedor e contador não convidam (403).
Testes automáticos: integração CA1 a CA4 (`mail::fake`).
Feito quando: definição de feito + commit `H20: convite e aceite (RF-19)`.

#### H21 Convite de contador para várias lojas
Requisitos: RF-19 (CA3).
Depende de: H20.
Como contador, quero usar o mesmo login para atender várias lojas.
Critérios de aceite:
  CA1. Convite de contador aceito por login já existente vincula a nova loja sem criar outro usuário.
  CA2. O contador troca de loja e só vê a loja ativa.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H21: contador em várias lojas (RF-19)`.

#### H22 Perfis personalizados e limites
Requisitos: RF-19 (CA2), RN-04.
Depende de: H19.
Como proprietário, quero criar perfis com ações e limites próprios.
Critérios de aceite:
  CA1. Proprietário cria perfil escolhendo permissões e limite de desconto percentual.
  CA2. Usuário com perfil personalizado só faz o que o perfil permite.
  CA3. Módulo "perfis personalizados" desligado impede criar perfil novo.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H22: perfis personalizados (RF-19)`.

#### H23 Gestão de usuários e último proprietário
Requisitos: RF-19, RN-02.
Depende de: H20.
Como proprietário, quero mudar o perfil ou remover um usuário sem deixar a loja sem dono.
Critérios de aceite:
  CA1. Proprietário altera perfil e desativa vínculo de usuário.
  CA2. O último proprietário não pode ser removido nem rebaixado.
  CA3. Gerente cria e edita vendedores, mas não gerentes ou proprietários.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H23: gestão de usuários e último proprietário (RF-19, RN-02)`.

#### H24 Autorização sensível na hora com registro do autorizador
Requisitos: RF-19 (CA4), RN-03, RNF-04.
Depende de: H19.
Como vendedor, quero pedir a senha do gerente na hora para uma ação acima do meu limite.
Critérios de aceite:
  CA1. Autorização exige e-mail e senha de Gerente ou Proprietário ativo da mesma loja, no momento da ação.
  CA2. Auditoria registra ação, usuário, autorizador, motivo e data/hora.
  CA3. Autorizador sem perfil adequado, de outra loja ou com senha errada é recusado e não deixa auditoria de sucesso.
Tarefas: serviço `autorizacao::sensivel`; tabela `auditorias` com RLS; componente de autorização em painel lateral (sem janela modal no PDV).
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H24: autorização sensível (RF-19, RN-03)`.

#### H25 Segundo fator opcional para o proprietário
Requisitos: RNF-12 (RF-19).
Depende de: H09.
Como proprietário, quero ativar um segundo fator no meu login.
Critérios de aceite:
  CA1. Proprietário ativa código de aplicativo autenticador (TOTP) confirmando um código válido.
  CA2. Com o fator ativo, o login pede o código e recusa código errado.
  CA3. Outros perfis não são obrigados a usar o fator.
Testes automáticos: integração CA1 a CA3 (código gerado no teste a partir do segredo).
Feito quando: definição de feito + commit `H25: segundo fator do proprietário (RNF-12)`.

## Fase F3 — Produtos, categorias, adicionais e combos
Objetivo: catálogo completo com opções e combos, versionado para o PDV (RF-03, RF-04, RF-12).
O que o usuário verá: cadastro de categorias, produtos, grupos de opções e combos.
O que os testes automáticos não cobrem: uso em tablet real.
Riscos e resposta: composição complexa → validação central no serviço de catálogo.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-3`.

#### H26 Categorias
Requisitos: RF-12 (CA1).
Depende de: F2.
Como gerente, quero organizar produtos em categorias.
Critérios de aceite:
  CA1. Proprietário e gerente criam, editam e ordenam categorias; vendedor e contador só veem.
  CA2. Categoria com produto não pode ser excluída.
Testes automáticos: integração CA1, CA2, cruzamento.
Dados de demonstração (pedido do usuário em 2026-12-07): a partir desta história, o seeder dá à "Lancheria do Zé" um cardápio de exemplo (categorias, e depois produtos, adicionais e combos), ampliado a cada história da fase.
Feito quando: definição de feito + commit `H26: categorias (RF-12)`.

#### H27 Produtos com categoria, preço e disponibilidade
Requisitos: RF-12 (CA1).
Depende de: H26.
Como gerente, quero cadastrar produtos com preço e disponibilidade.
Critérios de aceite:
  CA1. Produto exige categoria da mesma loja, nome e preço maior ou igual a zero.
  CA2. Produto pode ficar indisponível para venda.
  CA3. Produto apontando para categoria de outra loja é recusado.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H27: produtos (RF-12)`.

#### H28 Grupos de opções: obrigatórias, adicionais pagos e grátis
Requisitos: RF-03 (CA1 a CA3, erro), RN-05.
Depende de: H27.
Como gerente, quero configurar ponto da carne, extras pagos e grátis por produto.
Critérios de aceite:
  CA1. Grupo tem mínimo e máximo de escolhas; mínimo maior que zero torna o grupo obrigatório.
  CA2. Opção tem preço adicional (zero para grátis).
  CA3. Grupo com mínimo maior que o máximo ou com menos opções que o mínimo impede publicar o produto.
  CA4. Serviço de preço: adicional pago altera o preço do item; grátis não altera.
Testes automáticos: unidade (validação e preço), integração.
Feito quando: definição de feito + commit `H28: grupos de opções (RF-03)`.

#### H29 Combos com itens, escolhas e preço próprio
Requisitos: RF-04 (CA1, CA3, erro).
Depende de: H28.
Como gerente, quero vender lanche, porção e bebida como combo.
Critérios de aceite:
  CA1. Combo tem itens fixos e grupos de escolha com produtos da loja e preço próprio.
  CA2. Escolha obrigatória do combo é validada; combo incompleto não confirma.
  CA3. Preço do combo vale para o conjunto; adicionais pagos dentro do combo somam.
Testes automáticos: unidade (validação e preço do combo), integração.
Feito quando: definição de feito + commit `H29: combos (RF-04)`.

#### H30 Catálogo versionado para o PDV
Requisitos: RF-03 (CA4), RF-23 (catálogo carregado), D-07.
Depende de: H29, H14.
Como operador, quero o catálogo guardado no aparelho para vender sem esperar o servidor.
Critérios de aceite:
  CA1. Toda alteração de catálogo aumenta a versão da loja.
  CA2. `GET /sync/catalogo?versao=N` devolve o catálogo completo quando há versão mais nova e 204 quando não há.
  CA3. Catálogo de uma loja nunca contém itens de outra.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H30: catálogo versionado (RF-03, RF-23)`.

## Fase F4 — PDV de balcão
Objetivo: venda rápida por busca ou catálogo, com opções, observações e comanda na cozinha (RF-02, RF-03 CA4, RF-04 CA2).
O que o usuário verá: PDV no layout da `docs/design.md` 6.1 e a tela da cozinha recebendo o pedido.
O que os testes automáticos não cobrem: cronometragem de 30 vendas no piloto (RNF-05).
Riscos e resposta: resposta em menos de 200 ms → PDV grava primeiro no aparelho.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-4`.

#### H31 PDV: busca e catálogo a partir do catálogo local
Requisitos: RF-02 (CA1), RNF-07.
Depende de: H30, H10.
Como vendedor, quero achar o produto pela busca ou pela categoria.
Critérios de aceite:
  CA1. Busca por nome filtra os produtos carregados no aparelho; categorias filtram a grade.
  CA2. Tocar no produto sem opções coloca o item na comanda do pedido imediatamente.
  CA3. Produto indisponível aparece desativado com o motivo.
Testes automáticos: navegador CA1 a CA3.
Feito quando: definição de feito + commit `H31: PDV busca e catálogo (RF-02)`.

#### H32 PDV: opções obrigatórias, adicionais, combos e observação
Requisitos: RF-02 (CA2, CA3), RF-03 (CA1, CA4), RF-04 (CA1, CA2).
Depende de: H31.
Como vendedor, quero montar o lanche com as opções do cliente sem esquecer o obrigatório.
Critérios de aceite:
  CA1. Produto com grupo obrigatório abre painel lateral; "Adicionar" fica desativado até completar.
  CA2. Adicionais pagos somam ao item; grátis aparecem sem valor.
  CA3. Observação do item aparece na comanda do pedido.
  CA4. Combo pede as escolhas e mostra o conteúdo escolhido.
Testes automáticos: navegador CA1 a CA4.
Feito quando: definição de feito + commit `H32: PDV opções e combos (RF-02, RF-03, RF-04)`.

#### H33 Confirmar venda: grava no aparelho e sincroniza
Requisitos: RF-02, RF-23 (CA3), RF-03 (CA1 no servidor), RF-04 (CA1 no servidor).
Depende de: H32, H14.
Como vendedor, quero confirmar o pedido e seguir para o próximo cliente.
Critérios de aceite:
  CA1. Confirmar grava a venda no aparelho com UUID e número de exibição (prefixo do aparelho + sequência) e enfileira `venda_criada`.
  CA2. O servidor valida opções obrigatórias e preços pelo catálogo da versão informada; venda inválida fica `rejeitada` com motivo.
  CA3. Venda aceita é gravada com itens, opções, observações e preço congelado; reenvio não duplica.
Testes automáticos: integração CA2, CA3; navegador CA1.
Feito quando: definição de feito + commit `H33: confirmar venda (RF-02, RF-23)`.

#### H34 Comanda na cozinha em tempo real
Requisitos: RF-02 (CA3), RF-04 (CA2), RNF-14.
Depende de: H33, H11.
Como cozinheiro, quero ver o pedido com observações assim que é confirmado.
Critérios de aceite:
  CA1. Venda aceita gera comanda de cozinha (documento de impressão) e evento no canal da loja.
  CA2. Tela da cozinha (esquema escuro) lista pedidos do mais antigo para o mais novo com itens, opções e observações; "Pronto" tira o pedido da fila.
  CA3. Usuário de outra loja não vê a cozinha desta loja.
Testes automáticos: integração CA1, CA3; navegador CA2.
Feito quando: definição de feito + commit `H34: comanda na cozinha (RF-02, RF-04)`.

#### H35 Produto indisponível e tempo de lançamento
Requisitos: RF-02 (erro), RN-11, RNF-05.
Depende de: H33.
Como vendedor, quero que um produto indisponível não entre sem perder o pedido aberto.
Critérios de aceite:
  CA1. Produto marcado indisponível depois de carregado não entra no pedido; o pedido aberto continua.
  CA2. Teste de navegador mede venda simples (1 item) abaixo de 10 s e venda típica (3 itens com adicional) abaixo de 20 s em ambiente local.
Testes automáticos: navegador CA1, CA2.
Feito quando: definição de feito + commit `H35: indisponível e tempo de lançamento (RF-02, RN-11)`.

## Fase F5 — Caixa e recebimento local
Objetivo: abertura, movimentos, recebimento e fechamento por forma de pagamento (RF-09, RF-10, com o Pix pela chave da RN-15).
O que o usuário verá: abrir caixa, receber em dinheiro com troco, cartão manual, misto e Pix pela chave (QR Code na tela, confirmação manual), sangria, suprimento e fechamento com diferença e com o Pix pela chave conferido à parte; cadastro da chave Pix pelo Proprietário.
O que os testes automáticos não cobrem: conferência física de dinheiro.
Riscos e resposta: valores → `NUMERIC(12,2)` e `Decimal`, nunca ponto flutuante.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-5`.

#### H36 Abrir caixa
Requisitos: RF-09 (CA1, erro de segunda abertura), UC-02.
Depende de: F4.
Como vendedor, quero abrir o caixa com o valor inicial.
Critérios de aceite:
  CA1. Abertura registra usuário, aparelho, data/hora e valor inicial.
  CA2. Caixa já aberto no aparelho recusa segunda abertura.
  CA3. Abertura exige conexão (rota de servidor).
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H36: abrir caixa (RF-09)`.

#### H37 Sangria e suprimento
Requisitos: RF-09 (CA2, CA3), RF-23 (CA3).
Depende de: H36.
Como vendedor, quero registrar retirada e reforço de dinheiro com motivo.
Critérios de aceite:
  CA1. Sangria e suprimento exigem valor positivo e motivo, registram usuário.
  CA2. Funcionam pela fila do aparelho (`movimento_caixa`) sem duplicar.
  CA3. Caixa fechado recusa movimento.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H37: sangria e suprimento (RF-09)`.

#### H38 Receber venda: dinheiro com troco, cartão manual e misto
Requisitos: RF-10 (CA1 a CA4, erro), UC-04.
Depende de: H36, H33.
Como vendedor, quero receber em uma ou mais formas e ver o troco.
Critérios de aceite:
  CA1. Pagamento misto soma exatamente o total; diferente não fecha a venda.
  CA2. Cartão manual registra crédito ou débito e bandeira informada, sem TEF.
  CA3. Dinheiro acima do total mostra e registra o troco.
  CA4. Pagamento parcial deixa a venda pendente até completar ou cancelar.
  CA5. Caixa fechado rejeita recebimento.
Testes automáticos: unidade (regra de pagamento), integração CA1 a CA5, navegador (receber com teclado numérico).
Feito quando: definição de feito + commit `H38: receber venda (RF-10)`.

#### H39 Fechar caixa com conferência e diferença
Requisitos: RF-09 (CA4, CA5), RNF-08, UC-03.
Depende de: H38, H37.
Como vendedor, quero fechar o caixa conferindo cada forma de pagamento.
Critérios de aceite:
  CA1. Fechamento mostra valor registrado e pede valor conferido por forma.
  CA2. Diferença positiva ou negativa fica registrada por forma.
  CA3. Conferência incompleta impede o fechamento; fila de eventos do aparelho precisa estar vazia.
Testes automáticos: unidade (cálculo), integração CA1 a CA3.
Feito quando: definição de feito + commit `H39: fechar caixa (RF-09)`.

#### H40 Vendedor só opera o caixa atribuído
Requisitos: RF-09, matriz (Caixa: apenas caixa atribuído).
Depende de: H36.
Como gerente, quero que o vendedor só mexa no caixa que abriu.
Critérios de aceite:
  CA1. Vendedor não movimenta, recebe nem fecha caixa de outro usuário; gerente e proprietário podem.
  CA2. Contador não opera caixa.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H40: caixa atribuído (RF-09)`.

#### H100 Chave Pix da loja (Pix pela chave, modo 1)
Requisitos: RF-10 (CA5), RN-15, RN-16, RNF-02, RNF-04, matriz (chave Pix e credenciais), D-23.
Depende de: H17, H19, H24.
Como proprietário, quero cadastrar a chave Pix da loja com segurança.
Critérios de aceite:
  CA1. Proprietário cadastra tipo, chave, nome do recebedor e cidade; a chave é validada conforme o tipo (CPF e CNPJ com dígito verificador, e-mail, telefone `+55` com DDD, chave aleatória como UUID); erro aparece junto ao campo.
  CA2. Salvar ou alterar exige digitar a senha de novo; senha errada não salva nada.
  CA3. A alteração grava auditoria com valor anterior mascarado, valor novo mascarado, usuário e horário.
  CA4. Cada alteração envia e-mail de aviso a todos os proprietários ativos da loja (pela fila; testes com `mail::fake`).
  CA5. Gerente, Vendedor e Contador veem a chave mascarada e não podem alterar (403); a prop enviada a eles já vem mascarada.
  CA6. `chaves_pix` tem `tenant_id`, RLS forçada e entra no teste de cruzamento; a loja escolhe o modo de Pix (pela chave ou automático) na mesma tela.
Testes automáticos: unidade (validação por tipo, máscara), integração CA1 a CA6, navegador (tela de configuração nos dois temas).
Feito quando: definição de feito + commit `H100: chave Pix da loja (RF-10, RN-16)`.

#### H101 QR Code e copia e cola do Pix montados no aparelho
Requisitos: RF-10 (CA6, CA7, CA11, CA12), INT-07, D-23.
Depende de: H100, H38, H12.
Como vendedor, quero mostrar ao cliente o QR Code do Pix com o valor da venda, mesmo sem internet.
Critérios de aceite:
  CA1. Escolher Pix na venda mostra, grande, o QR Code, o copia e cola, o valor e o nome do recebedor.
  CA2. O código tem a chave da loja, o valor exato e o identificador da venda; um decodificador do padrão confere todos os campos e o CRC (vetores em `tests/fixtures/pix.json`, rodados no Rust e no navegador).
  CA3. Funciona sem internet na estação de caixa (sem nenhuma chamada externa).
  CA4. O QR Code e o copia e cola podem ir para a comanda ou o comprovante pela fila de impressão.
  CA5. Loja sem chave: botão Pix desativado com o motivo; para o Proprietário, atalho para cadastrar.
Testes automáticos: unidade (montagem e decodificador em Rust), navegador (mesmos vetores no TypeScript; sem internet; botão desativado por perfil), integração (documento de impressão).
Feito quando: definição de feito + commit `H101: QR Code do Pix pela chave (RF-10)`.

#### H102 Confirmar recebimento do Pix pela chave e conferir no fechamento
Requisitos: RF-10 (CA8, CA9, CA10), RNF-04, RNF-08.
Depende de: H101, H39.
Como vendedor, quero confirmar que o Pix caiu depois de conferir no banco, e o fechamento precisa mostrar o que não foi confirmado.
Critérios de aceite:
  CA1. A tela diz que o sistema não sabe se o pagamento caiu e pede para conferir no aplicativo do banco antes de tocar em "Confirmar recebimento".
  CA2. Confirmar grava usuário e horário em auditoria e funciona pela fila do aparelho sem duplicar.
  CA3. Venda com Pix pela chave não confirmado fica pendente e aparece destacada no fechamento do caixa.
  CA4. No fechamento, o Pix pela chave é uma forma de pagamento própria, separada do Pix automático, com valor registrado e conferido.
Testes automáticos: integração CA2 a CA4, navegador (aviso e confirmação, pendente destacado no fechamento).
Feito quando: definição de feito + commit `H102: confirmação do Pix pela chave (RF-10)`.

## Fase F6 — Impressão de comanda, pontos e estações
Objetivo: impressoras, pontos, documentos ativos, estações, fila e reimpressão (RF-06, RF-07, RF-08, RF-18).
O que o usuário verá: configuração de impressão, comanda separada por estação, aviso de falha e reimpressão.
O que os testes automáticos não cobrem: impressão física (PU-012).
Riscos e resposta: duplicidade entre caminhos → UUID por documento.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-6`.

#### H41 Impressoras e pontos de impressão
Requisitos: RF-06 (CA1, CA3), RN-14.
Depende de: H12, F5.
Como gerente, quero cadastrar impressoras de 58 e 80 mm e ligá-las a caixa, balcão e cozinha.
Critérios de aceite:
  CA1. Impressora tem nome, conexão (USB ou rede), endereço e largura (58 ou 80 mm).
  CA2. Ponto (caixa, balcão, cozinha) usa uma impressora; cupom fiscal vai para térmica não fiscal do caixa.
  CA3. Proprietário e gerente editam; vendedor e contador recebem 403; isso não dá acesso à configuração geral.
Testes automáticos: integração CA1 a CA3, cruzamento.
Feito quando: definição de feito + commit `H41: impressoras e pontos (RF-06)`.

#### H42 Documentos ativos por ponto
Requisitos: RF-06 (CA2), RF-18 (CA1, CA2).
Depende de: H41.
Como proprietário, quero escolher quais documentos cada ponto imprime.
Critérios de aceite:
  CA1. Caixa: fiscal, pagamento, fechamento, sangria e suprimento, cada um ativável.
  CA2. Balcão: ficha, retirada e pré-conta, cada um ativável.
  CA3. Documento só é gerado para o ponto em que está ativo.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H42: documentos por ponto (RF-06, RF-18)`.
Estado: parcial (C-010). Pagamento, fechamento, sangria, suprimento, ficha, retirada (F10) e pré-conta (F11) são gerados e testados; só o cupom fiscal aparece desativado, com a etapa em que chega (F13).

#### H43 Estações e comanda separada por categoria
Requisitos: RF-07 (CA1 a CA5, erro), RF-18 (CA3), RN-07, RN-08.
Depende de: H42, H34.
Como dono, quero que a chapa receba só o que é da chapa.
Critérios de aceite:
  CA1. Separação começa desligada; desligada, sai uma comanda única.
  CA2. Ligada, itens vão para a estação da categoria; categoria sem estação vai para a estação padrão.
  CA3. Cada estação recebe apenas seus itens; duas estações podem usar a mesma impressora.
  CA4. Comanda traz estação, número do pedido, mesa/comanda e observações.
  CA5. Estação sem impressora mantém o documento na fila.
Testes automáticos: unidade (separação), integração CA1 a CA5.
Feito quando: definição de feito + commit `H43: comanda por estação (RF-07)`.

#### H44 Pareamento do agente e os dois caminhos sem duplicar
Requisitos: RF-06, RF-18, D-08.
Depende de: H12, H41.
Como gerente, quero ligar o programa de impressão do caixa à loja.
Critérios de aceite:
  CA1. Gerente gera código de pareamento de uso único; o agente troca o código por token; o servidor guarda só o hash.
  CA2. Token revogado deixa de funcionar.
  CA3. Documento recebido pelo caminho local e pelo servidor imprime uma vez.
Testes automáticos: integração CA1, CA2; unidade do agente CA3.
Feito quando: definição de feito + commit `H44: pareamento do agente (RF-06)`.

#### H45 Falha de impressão: aviso e fila
Requisitos: RF-06 (CA4, erro), RF-18 (CA4), RN-09, RNF-06.
Depende de: H44.
Como operador, quero ser avisado quando a comanda não sai.
Critérios de aceite:
  CA1. Falha deixa o documento em `falha` na fila e aparece no PDV com "Tentar de novo".
  CA2. Documento falho só sai da fila por impressão ou descarte autorizado com motivo.
Testes automáticos: integração CA1, CA2; navegador (aviso no PDV).
Feito quando: definição de feito + commit `H45: falha e fila de impressão (RF-06, RF-18)`.

#### H46 Reimpressão auditada
Requisitos: RF-08 (CA1, CA2, erro), RF-18 (CA5).
Depende de: H45.
Como vendedor, quero imprimir de novo um documento meu.
Critérios de aceite:
  CA1. Reimpressão cria documento novo ligado ao original e registra usuário e data/hora.
  CA2. Documento falho pode voltar para a fila.
  CA3. Vendedor só reimprime documentos próprios; contador recebe recusa.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H46: reimpressão (RF-08, RF-18)`.

#### H103 Impressora Bluetooth do aparelho, sem app (pedido do usuário, 2026-12-09)
Requisitos: RF-06 (CA5), D-68.
Depende de: H45.
Como operador no celular Android, quero imprimir na impressora Bluetooth pareada com o aparelho, sem instalar app nem agente.
Critérios de aceite:
  CA1. Página de teste em Impressoras: mostra se o navegador tem Web Serial e Web Bluetooth, conecta pela serial (Bluetooth clássico) ou pelo BLE e imprime um cupom com acentos, QR Code e corte em cada página de código (sem acento, CP850, CP860).
  CA2. No iPhone e no iPad, e em navegador sem as duas APIs, a página avisa que não funciona e aponta o agente.
  CA3. Impressora "Bluetooth deste aparelho" na tela Impressoras, com a página de código escolhida no teste; o PDV pede a impressora uma vez, lembra e reconecta.
  CA4. O documento do ponto ligado a essa impressora sai pelo navegador; sem conexão com ela, o documento volta para a fila do agente e o operador é avisado (RF-06 CA4).
Testes automáticos: navegador CA1 e CA2 (porta serial falsa, agente de usuário de iPhone); navegador CA3 e CA4 com a porta falsa.
Feito quando: definição de feito + commit `H103: impressora Bluetooth do aparelho (RF-06)`.
Estado: andamento. CA1 e CA2 feitos (`/impressoras/teste-bluetooth`, `e2e/impressoras.spec.ts`). CA3 e CA4 esperam o usuário confirmar a impressão de teste numa impressora real (pendência do usuário).

## Fase F7 — Cliente e correções de venda
Objetivo: cadastro de cliente e correções de venda com efeito em caixa e auditoria (RF-24, RF-25).
O que o usuário verá: clientes com endereços, vínculo na venda, cancelamento, estorno, devolução e reabertura com motivo e autorização.
O que os testes automáticos não cobrem: efeito fiscal (Fase 13, adiada).
Riscos e resposta: dupla reversão → estado da venda e trava na transação.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-7`.

#### H47 Cadastro de cliente com telefone e CPF/CNPJ validados
Requisitos: RF-25 (CA1, CA2, erro).
Depende de: F2.
Critérios de aceite:
  CA1. Cliente tem nome e telefone obrigatórios; CPF ou CNPJ opcional.
  CA2. Telefone, CPF ou CNPJ inválido impede salvar e mostra erro no campo.
Testes automáticos: unidade (validação de CPF/CNPJ/telefone), integração, cruzamento.
Feito quando: definição de feito + commit `H47: cadastro de cliente (RF-25)`.

#### H48 Vários endereços por cliente
Requisitos: RF-25 (CA3).
Depende de: H47.
Critérios de aceite:
  CA1. Cliente tem um ou mais endereços (logradouro, número, bairro, cidade, referência).
  CA2. Endereço de cliente de outra loja não é acessível.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H48: endereços do cliente (RF-25)`.

#### H49 Cliente na venda e histórico
Requisitos: RF-25 (CA4, CA5), RN-10.
Depende de: H48, H33.
Critérios de aceite:
  CA1. Venda registra o cliente vinculado (no PDV e na sincronização).
  CA2. Histórico do cliente lista compras sem qualquer indicação de fiado.
  CA3. Vendedor vê clientes, mas o histórico mostra só as vendas que ele pode ver.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H49: cliente na venda (RF-25)`.

#### H50 Exportar e excluir dados do cliente com rastreio
Requisitos: RNF-10 (RF-25).
Depende de: H49.
Critérios de aceite:
  CA1. Proprietário exporta os dados de um cliente em JSON.
  CA2. Exclusão anonimiza nome, telefone, documento e endereços, mantém as vendas para a obrigação fiscal e registra a ação em auditoria.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H50: LGPD do cliente (RNF-10, RF-25)`.

#### H51 Cancelar, estornar, devolver e reabrir venda
Requisitos: RF-24 (CA1, CA2, CA3, CA6, erro), RN-03, UC-09.
Depende de: H24, H38.
Critérios de aceite:
  CA1. As quatro ações exigem motivo; vendedor precisa de autorização na hora de gerente ou proprietário.
  CA2. Cancelamento e estorno lançam no caixa a saída correspondente por forma de pagamento; devolução lança o valor dos itens devolvidos.
  CA3. Reabertura volta a venda para aberta e desfaz o efeito no caixa.
  CA4. Auditoria registra usuário, motivo, autorizador, data/hora e estado anterior.
  CA5. Venda já revertida não é processada de novo; a ação exige conexão.
Testes automáticos: unidade (efeitos), integração CA1 a CA5.
Feito quando: definição de feito + commit `H51: correções de venda (RF-24)`.

## Fase F8 — Estoque, fornecedores, compras e ficha técnica
Objetivo: compras com custo, ficha técnica com baixa automática, perdas, ajustes, inventário e mínimo (RF-12, RF-13, RF-24 CA4).
O que o usuário verá: insumos, fichas técnicas, fornecedores, compras, movimentos e alertas.
O que os testes automáticos não cobrem: contagem física de inventário.
Riscos e resposta: quantidades → `NUMERIC(12,3)`.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-8`.

#### H52 Insumos e ficha técnica
Requisitos: RF-13 (base), RF-12.
Depende de: F3.
Critérios de aceite:
  CA1. Insumo tem nome, unidade, custo médio, saldo e estoque mínimo.
  CA2. Produto e opção têm ficha técnica com insumo e quantidade.
Testes automáticos: integração, cruzamento.
Feito quando: definição de feito + commit `H52: insumos e ficha técnica (RF-13)`.

#### H53 Fornecedores
Requisitos: RF-12 (CA2).
Depende de: F2.
Critérios de aceite:
  CA1. Proprietário e gerente cadastram fornecedor com nome, documento opcional e contato; vendedor não acessa.
Testes automáticos: integração, cruzamento.
Feito quando: definição de feito + commit `H53: fornecedores (RF-12)`.

#### H54 Compra e entrada de mercadoria
Requisitos: RF-12 (CA2 a CA4, erro).
Depende de: H52, H53.
Critérios de aceite:
  CA1. Compra liga itens (insumo, quantidade, custo unitário) a um fornecedor.
  CA2. Confirmar a entrada soma ao saldo e recalcula o custo médio ponderado.
  CA3. Quantidade ou custo menor ou igual a zero impede confirmar.
Testes automáticos: unidade (custo médio), integração CA1 a CA3.
Feito quando: definição de feito + commit `H54: compras e entrada (RF-12)`.

#### H55 Baixa por ficha técnica e reversão
Requisitos: RF-13 (CA1), RF-24 (CA4).
Depende de: H54, H51.
Critérios de aceite:
  CA1. Venda aceita baixa os insumos do produto e de cada adicional escolhido.
  CA2. Cancelamento ou devolução reverte a baixa dos itens afetados.
  CA3. Venda sem internet baixa mesmo com saldo insuficiente e gera alerta (arquitetura 8.6).
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H55: baixa por ficha técnica (RF-13, RF-24)`.

#### H56 Perdas e ajustes
Requisitos: RF-13 (CA2, CA3).
Depende de: H52.
Critérios de aceite:
  CA1. Perda registra motivo, quantidade e usuário.
  CA2. Ajuste registra saldo anterior, novo saldo e usuário.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H56: perdas e ajustes (RF-13)`.

#### H57 Inventário
Requisitos: RF-13 (CA4).
Depende de: H56.
Critérios de aceite:
  CA1. Inventário registra a contagem por insumo e gera a diferença por item; ao concluir, ajusta os saldos.
Testes automáticos: integração.
Feito quando: definição de feito + commit `H57: inventário (RF-13)`.

#### H58 Estoque mínimo e estoque insuficiente
Requisitos: RF-13 (CA5, erro).
Depende de: H55.
Critérios de aceite:
  CA1. Saldo abaixo do mínimo gera alerta visível na retaguarda.
  CA2. Configuração da loja escolhe bloquear ou avisar quando o estoque é insuficiente em venda online.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H58: mínimo e insuficiente (RF-13)`.

## Fase F9 — Operação com internet instável
Objetivo: endurecer a operação sem internet já construída (RF-23, RNF-13, RNF-16).
O que o usuário verá: trilho com "Sem internet" e vendas a sincronizar; operações de servidor desativadas com motivo; reconciliação sem duplicar.
O que os testes automáticos não cobrem: Safari/Firefox (PU-007), aparelho real (PU-008, PU-009).
Riscos e resposta: dados locais apagados pelo navegador → armazenamento persistente e aviso.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-9`.

#### H59 Trilho de conexão e operações que exigem servidor
Requisitos: RF-23 (CA1, CA4, CA6), RNF-07, RNF-13.
Depende de: F5.
Critérios de aceite:
  CA1. Todo toque no PDV tem resposta visual em menos de 200 ms com a rede lenta (medido no navegador).
  CA2. Sem internet, o trilho mostra "Sem internet" e o número de vendas a sincronizar.
  CA3. Abrir/fechar caixa, cancelar, estornar, reabrir, desconto acima do limite, Pix, link e NFC-e aparecem desativados com o motivo.
Testes automáticos: navegador CA1 a CA3.
Feito quando: definição de feito + commit `H59: trilho e operações de servidor (RF-23)`.

#### H60 Limites da operação sem internet
Requisitos: RF-23, D-07 (limites [H] 12 h ou 500 eventos).
Depende de: H59.
Critérios de aceite:
  CA1. Aviso a 80% do limite de eventos pendentes ou de horas sem sincronizar.
  CA2. No limite, novas vendas ficam bloqueadas até sincronizar.
Testes automáticos: navegador (limites reduzidos por configuração de teste).
Feito quando: definição de feito + commit `H60: limites sem internet (RF-23)`.

#### H61 Conflitos visíveis antes de retomar
Requisitos: RF-23 (CA6), arquitetura 8.6.
Depende de: H33.
Critérios de aceite:
  CA1. Venda feita com preço antigo é aceita pelo preço do catálogo usado e marcada para revisão.
  CA2. Produto desativado durante a queda: venda aceita e marcada para revisão.
  CA3. Evento recusado por permissão fica em `conflito`, visível para gerente e proprietário.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H61: conflitos de sincronização (RF-23)`.

#### H62 Venda sem rede de ponta a ponta
Requisitos: RF-23 (CA2, CA3, CA5), RNF-13.
Depende de: H59, H38, H45.
Critérios de aceite:
  CA1. Com o servidor desligado, o operador lança, recebe em dinheiro e gera a comanda.
  CA2. Ao reconectar, vendas, pagamentos e movimentos são aplicados uma vez; reenviar o lote não duplica.
Testes automáticos: navegador CA1, CA2; integração (reenvio do lote).
Feito quando: definição de feito + commit `H62: venda sem rede (RF-23)`.

#### H63 Atualização de versão com o PDV real
Requisitos: RNF-16, RF-23.
Depende de: H62.
Critérios de aceite:
  CA1. Com venda aberta ou evento pendente no PDV real, nova versão não recarrega a página.
  CA2. Com a fila vazia, "Atualizar agora" aplica a versão nova sem perder dados.
Testes automáticos: navegador CA1, CA2.
Feito quando: definição de feito + commit `H63: atualização com PDV real (RNF-16)`.

## Fase F10 — Cardápio digital e delivery próprio
Objetivo: pedido público por link/QR e delivery próprio (RF-05, RF-15).
O que o usuário verá: cardápio no celular, carrinho em formato de comanda, taxa de entrega, painel de entregas.
O que os testes automáticos não cobrem: leitura do QR por câmera real.
Riscos e resposta: abuso do pedido público → limite de requisições por IP e por loja.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-10`.

#### H64 Publicar cardápio por link e QR
Requisitos: RF-15 (CA1).
Depende de: F3.
Critérios de aceite:
  CA1. Proprietário ou gerente publica o cardápio; o link usa o identificador público da loja e o QR aponta para ele.
  CA2. O cardápio mostra só produtos disponíveis da própria loja; identificador inexistente responde 404.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H64: publicar cardápio (RF-15)`.

#### H65 Cliente monta o pedido no cardápio
Requisitos: RF-15 (CA2, CA4, erro), UC-06.
Depende de: H64.
Critérios de aceite:
  CA1. Cliente escolhe adicionais, complementos, combos e observações.
  CA2. Opção obrigatória incompleta impede confirmar.
  CA3. Produto indisponível não pode ser escolhido nem confirmado (validado no servidor).
Testes automáticos: navegador CA1, CA2; integração CA2, CA3.
Feito quando: definição de feito + commit `H65: pedido no cardápio (RF-15)`.

#### H66 Pedido público entra no fluxo interno
Requisitos: RF-15 (CA3), RF-17 (CA3 base).
Depende de: H65, H34.
Critérios de aceite:
  CA1. Pedido confirmado vira venda interna com canal "cardápio", sem digitação.
  CA2. Gera comanda na cozinha e documento de impressão como o balcão.
  CA3. Limite de requisições por IP e por loja na criação do pedido.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H66: pedido do cardápio no fluxo (RF-15)`.

#### H67 Taxa de entrega fixa, por bairro e por distância
Requisitos: RF-05 (CA2), RN-06.
Depende de: H64.
Critérios de aceite:
  CA1. Loja escolhe a regra ativa: fixa, por bairro ou por faixa de distância.
  CA2. A taxa calculada aparece ao cliente antes da confirmação.
  CA3. Bairro não atendido ou distância fora das faixas impede confirmar o delivery.
Testes automáticos: unidade (cálculo), integração CA2, CA3.
Feito quando: definição de feito + commit `H67: taxa de entrega (RF-05)`.

#### H68 Delivery: endereço, estimativa, entregador e status
Requisitos: RF-05 (CA1, CA3 a CA6, erro), UC-07.
Depende de: H67, H66.
Critérios de aceite:
  CA1. Delivery exige endereço completo; retirada não exige endereço nem entregador.
  CA2. Tempo estimado aparece ao operador e ao cliente.
  CA3. Entregador cadastrado é associado ao pedido.
  CA4. Status (recebido, em preparo, saiu para entrega, entregue, retirado) é consultado e atualizado; o cliente consulta pelo link do pedido.
Testes automáticos: integração CA1 a CA4.
Feito quando: definição de feito + commit `H68: delivery próprio (RF-05)`.

#### H69 Delivery lançado no PDV
Requisitos: RF-05 (CA1), RF-02 (delivery no PDV).
Depende de: H68.
Critérios de aceite:
  CA1. No PDV, o canal delivery pede cliente e endereço antes de confirmar; retirada não pede.
Testes automáticos: navegador.
Feito quando: definição de feito + commit `H69: delivery no PDV (RF-05)`.

## Fase F11 — Mesa e WhatsApp
Objetivo: mesa opcional com comanda e divisão, e modos de WhatsApp, inclusive a conexão por QR Code (RF-16, RF-17, D-17).
O que o usuário verá: mapa de mesas, garçom no celular, divisão de conta, entrada de pedido por WhatsApp.
O que os testes automáticos não cobrem: API oficial do WhatsApp real (provedor falso) e conexão real ao WhatsApp por QR Code (Baileys simulado nos testes; leitura de QR com celular fica para teste manual).
Riscos e resposta: mesa exige conexão (D-07). R-12 e R-13 (WhatsApp por QR Code): modo opcional, aviso na ativação, cardápio por link como reserva, versão do Baileys fixada.
Relatório da fase: informa como subir o serviço de WhatsApp junto com o sistema. O teste com número real fica para o usuário (PU-014).
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-11`.

#### H70 Mesas livres e ocupadas
Requisitos: RF-16 (CA1, erro).
Depende de: F4.
Critérios de aceite:
  CA1. Com o módulo mesa ligado, a loja cadastra mesas; mapa mostra livre ou ocupada com a palavra escrita.
  CA2. Mesa ocupada não abre de novo; módulo desligado esconde e recusa as rotas.
Testes automáticos: integração CA1, CA2, cruzamento.
Feito quando: definição de feito + commit `H70: mesas (RF-16)`.

#### H71 Garçom lança itens na comanda da mesa
Requisitos: RF-16 (CA2).
Depende de: H70.
Critérios de aceite:
  CA1. Garçom (vendedor) lança itens com opções na comanda da mesa pelo celular, online.
  CA2. Itens lançados geram comanda na cozinha.
Testes automáticos: integração CA1, CA2; navegador em tela de celular.
Feito quando: definição de feito + commit `H71: garçom na mesa (RF-16)`.

#### H72 Comanda da mesa ou da pessoa
Requisitos: RF-16 (CA3).
Depende de: H71.
Critérios de aceite:
  CA1. Comanda pertence à mesa ou a uma pessoa identificada na mesa.
Testes automáticos: integração.
Feito quando: definição de feito + commit `H72: comanda por pessoa (RF-16)`.

#### H73 Dividir a conta
Requisitos: RF-16 (CA4).
Depende de: H72, H38.
Critérios de aceite:
  CA1. Divisão igual reparte o total em partes que somam o total (centavos restantes na primeira parte).
  CA2. Divisão por item e por pessoa calculam cada parte pelos itens.
  CA3. Cada parte é recebida pelas regras do RF-10; a mesa libera quando tudo é pago.
Testes automáticos: unidade (divisões), integração CA3.
Feito quando: definição de feito + commit `H73: divisão da conta (RF-16)`.

#### H74 Modos de WhatsApp
Requisitos: RF-17 (CA1 a CA4, erro).
Depende de: H66.
Critérios de aceite:
  CA1. Modo desligado recusa pedido externo.
  CA2. Modo manual: operador lança no PDV com canal WhatsApp.
  CA3. Modo link: mensagem pronta com o link do cardápio; o pedido entra pelo cardápio com canal WhatsApp.
  CA4. Modo API oficial: adaptador `ProvedorWhatsApp` com provedor falso cria pedido automático; falha mantém o pedido pendente.
Testes automáticos: integração CA1 a CA4.
Feito quando: definição de feito + commit `H74: WhatsApp (RF-17)`.

As histórias H95 a H98 entraram em 2026-12-07 por pedido do usuário (RF-17 CA5 a CA15, D-17) e rodam depois da H74, na ordem abaixo.

#### H95 Serviço interno de WhatsApp por QR Code
Requisitos: RF-17 (CA10, CA14, erro), INT-06, D-17.
Depende de: H74.
Como responsável técnico, quero um serviço mínimo que só conecte, informe estado, envie uma mensagem e desconecte, para o backend decidir tudo.
Critérios de aceite:
  CA1. `servicos/whatsapp/` em Node com TypeScript, Baileys com versão fixada; a API tem só quatro operações por loja: abrir sessão (devolve o QR Code), estado, enviar uma mensagem a um número, encerrar. Não existe operação de envio em lote.
  CA2. Escuta só em endereço local e recusa chamada sem o segredo compartilhado.
  CA3. Sessão de cada loja guardada cifrada; reinício do serviço reabre a sessão sem novo QR Code; nenhum dado de sessão em texto puro no disco.
  CA4. Reconexão automática com espera crescente; sessão encerrada pelo WhatsApp passa o estado a `desconectado` e avisa o Lancheiro pelo webhook.
  CA5. Mensagem recebida é repassada ao webhook da loja com id da mensagem, telefone e texto, assinada com o segredo da loja.
Tarefas: 1. Projeto Node em `servicos/whatsapp/`. 2. Testes próprios do serviço com a conexão do Baileys simulada. 3. Testes do serviço entram em `scripts/suite.sh`. 4. Nenhum número real é conectado sem o usuário fornecer (PU-014).
Testes automáticos: unidade e integração do serviço com a conexão simulada (CA1 a CA5).
Feito quando: definição de feito + commit `H95: serviço de WhatsApp por QR Code (RF-17, D-17)`.

#### H96 Canal WhatsApp por QR Code no backend e mensagens recebidas
Requisitos: RF-17 (CA7, CA14, CA15), RNF-10.
Depende de: H95.
Como operador, quero ver a mensagem do cliente no sistema, ligada ao cadastro dele.
Critérios de aceite:
  CA1. Adaptador do modo QR Code implementa a mesma interface de canal da API oficial (H74); os dois modos trocam pela configuração.
  CA2. Webhook do serviço por loja, autenticado com o segredo da loja e idempotente pelo id da mensagem.
  CA3. Mensagem recebida aparece no sistema vinculada ao cliente pelo telefone.
  CA4. Tabelas de sessão e mensagens com `tenant_id` e RLS forçada, no teste de cruzamento: mensagem da loja A nunca aparece na loja B.
  CA5. Conteúdo de mensagem guardado pelo mínimo necessário: prazo de retenção definido e testado.
Testes automáticos: integração CA1 a CA5 e cruzamento, com um serviço de WhatsApp falso no lugar do serviço com Baileys.
Feito quando: definição de feito + commit `H96: canal WhatsApp por QR Code (RF-17)`.

#### H97 Conectar e desconectar pelo QR Code
Requisitos: RF-17 (CA5, CA6, CA12).
Depende de: H96.
Como Proprietário, quero conectar o WhatsApp da loja lendo um QR Code e desconectar quando quiser.
Critérios de aceite:
  CA1. Antes de ativar, a tela mostra o aviso (não oficial, pode cair ou levar ao bloqueio do número, cardápio por link segue sem ela) e exige confirmação; o aceite fica em auditoria.
  CA2. Só o Proprietário vê e usa conectar e desconectar; outros perfis recebem 403.
  CA3. A tela de configuração mostra o QR Code e o estado; o trilho da operação mostra conectado, reconectando ou desconectado em texto.
  CA4. Queda da sessão gera aviso e não trava pedido nenhum.
Testes automáticos: integração CA1, CA2, CA4; navegador CA1, CA3.
Feito quando: definição de feito + commit `H97: conectar WhatsApp por QR Code (RF-17)`.

#### H98 Respostas e avisos automáticos com limites
Requisitos: RF-17 (CA8 a CA11, CA13).
Depende de: H97.
Como Proprietário, quero que o cliente receba o link do cardápio e o status do próprio pedido, sem risco de envio indevido.
Critérios de aceite:
  CA1. Resposta automática com o link do cardápio digital para quem escreveu; configurável e desligável.
  CA2. Aviso de status (confirmado, saiu para entrega, pronto para retirada) só para o cliente daquele pedido.
  CA3. O único caminho de envio exige que o número tenha escrito à loja nas últimas 24 horas (mensagem ou pedido pela própria conversa; o telefone digitado no cardápio não basta, D-66); não existe tela, rota nem função de envio em massa (teste varre rotas do backend e do serviço).
  CA4. Intervalo mínimo e variável entre envios automáticos e limite de mensagens por minuto por loja.
  CA5. Com o serviço fora do ar, o sistema segue e as mensagens ficam na fila até o prazo de validade; vencidas não são enviadas.
Testes automáticos: unidade (limites), integração CA1 a CA5, com o serviço de WhatsApp falso.
Feito quando: definição de feito + commit `H98: respostas e avisos de WhatsApp (RF-17)`.

## Fase F12 — Pix e link de pagamento em sandbox (espera o usuário: conta de teste no Mercado Pago, PU-003)
Objetivo: cobrança Pix/link com reconciliação idempotente (RF-11, modo 2 da RN-15). A interface e o provedor falso já existem pela H13. Cadastrar ou alterar credenciais do provedor segue a RN-16, com o mesmo fluxo da H100 (só Proprietário, senha de novo, auditoria mascarada, e-mail aos proprietários).
O que os testes automáticos não cobrem: sandbox real do provedor.
Concluída quando: Q-04 resolvida, histórias feitas com sandbox, tag `fase-12`.

#### H75 Criar cobrança Pix ou link por loja
Requisitos: RF-11 (CA1).
Depende de: H13, H38, PU-003.
Critérios de aceite: CA1. Venda cria cobrança com credencial da própria loja; nenhuma credencial é compartilhada. CA2. Sem internet, o PDV não oferece Pix automático nem link: só Pix pela chave, dinheiro e cartão na maquininha física, cada um com o vendedor confirmando que recebeu (pedido do usuário, 2026-12-10).
Testes automáticos: integração com provedor falso e sandbox; navegador sem rede (CA2).
Feito quando: definição de feito + commit `H75: cobrança Pix/link (RF-11)`.

#### H76 Webhook assinado baixa a venda uma vez
Requisitos: RF-11 (CA2, CA3).
Depende de: H75.
Critérios de aceite: CA1. Webhook com assinatura válida baixa a venda; replay e reconexão não criam segundo pagamento.
Testes automáticos: integração (assinatura, replay, idempotência).
Feito quando: definição de feito + commit `H76: webhook de pagamento (RF-11)`.

#### H77 Falha e expiração mantêm a venda pendente
Requisitos: RF-11 (CA4, erro).
Depende de: H76.
Critérios de aceite: CA1. Expirado ou rejeitado não baixa; operador é avisado.
Testes automáticos: integração.
Feito quando: definição de feito + commit `H77: falha de pagamento (RF-11)`.

## Fase F13 — NFC-e em sandbox (espera o usuário: contador, PU-005, e conta de teste na Focus NFe, PU-002; D-97)
Objetivo: emissão fiscal por adaptador (RF-14, RF-24 CA5). Interface e provedor falso pela H13.
Concluída quando: Q-03 resolvida para sandbox, histórias feitas, tag `fase-13`.

#### H78 Dados fiscais e certificado por loja
Requisitos: RF-14 (CA1). Depende de: H13, PU-002.
Critérios de aceite: CA1. Certificado e dados fiscais cifrados e isolados por loja; só o proprietário edita.
Testes automáticos: integração, cruzamento. Feito quando: commit `H78: dados fiscais (RF-14)`.

#### H79 Emissão com XML guardado
Requisitos: RF-14 (CA2), UC-05. Depende de: H78.
Critérios de aceite: CA1. Emissão aprovada guarda XML e protocolo em disco privado; vendedor emite na venda.
Testes automáticos: integração. Feito quando: commit `H79: emissão NFC-e (RF-14)`.

#### H80 Rejeição mantém pendente
Requisitos: RF-14 (CA3, erro). Depende de: H79.
Critérios de aceite: CA1. Rejeição mostra o motivo e o documento fica pendente; indisponibilidade não perde a venda.
Testes automáticos: integração. Feito quando: commit `H80: rejeição fiscal (RF-14)`.

#### H81 Cancelamento fiscal
Requisitos: RF-14 (CA4), RF-24 (CA5). Depende de: H79, H51.
Critérios de aceite: CA1. Proprietário e gerente cancelam com motivo e protocolo; vendedor não cancela.
Testes automáticos: integração. Feito quando: commit `H81: cancelamento NFC-e (RF-14, RF-24)`.

#### H82 Contingência
Requisitos: RF-14 (CA5). Depende de: H80, PU-005.
Critérios de aceite: CA1. Contingência segue a regra configurada e emite na reconexão.
Testes automáticos: integração. Feito quando: commit `H82: contingência (RF-14)`.

#### H83 Inutilização
Requisitos: RF-14 (CA6). Depende de: H79.
Critérios de aceite: CA1. Inutilização registra número e justificativa.
Testes automáticos: integração. Feito quando: commit `H83: inutilização (RF-14)`.

## Fase F14 — Financeiro e relatórios
Objetivo: financeiro mínimo e relatórios por perfil (RF-20, RF-21, RNF-08, RNF-09, RN-13).
O que o usuário verá: contas a pagar e receber, despesas, fluxo e relatórios com exportação.
O que os testes automáticos não cobrem: conferência contábil real.
Riscos e resposta: vazamento de margem → props montadas no servidor conforme a permissão.
Concluída quando: histórias feitas, suíte verde, revisão independente, tag `fase-14`.

#### H84 Contas a pagar e a receber
Requisitos: RF-20 (CA1).
Depende de: F2.
Critérios de aceite:
  CA1. Conta tem tipo (pagar ou receber), valor, vencimento, status e origem; parcelas geram uma conta por vencimento.
  CA2. Vendedor não acessa; contador só lê.
Testes automáticos: integração, cruzamento.
Feito quando: definição de feito + commit `H84: contas (RF-20)`.

#### H85 Baixa parcial e cancelamento com histórico
Requisitos: RF-20 (CA2, CA3, erro).
Depende de: H84.
Critérios de aceite:
  CA1. Baixa parcial registra o valor e o saldo restante.
  CA2. Baixa acima do saldo é recusada.
  CA3. Cancelamento muda o status e mantém o histórico de baixas.
Testes automáticos: unidade, integração.
Feito quando: definição de feito + commit `H85: baixas e cancelamento (RF-20)`.

#### H86 Despesas e fluxo de caixa por período
Requisitos: RF-20 (CA4).
Depende de: H85, F5.
Critérios de aceite:
  CA1. Despesa tem categoria, valor e data.
  CA2. Fluxo por período combina recebimentos de vendas, baixas de contas e despesas.
Testes automáticos: integração.
Feito quando: definição de feito + commit `H86: despesas e fluxo (RF-20)`.

#### H87 Relatório de vendas por canal e forma de pagamento
Requisitos: RF-21 (CA1), RNF-09.
Depende de: F5.
Critérios de aceite:
  CA1. Relatório do período separa canais e formas de pagamento.
  CA2. Mostra correções e cancelamentos por origem.
  CA3. Vendedor vê só as próprias vendas.
Testes automáticos: integração.
Feito quando: definição de feito + commit `H87: relatório de vendas (RF-21)`.

#### H88 Relatório de caixa com conferência e diferença
Requisitos: RF-21 (CA2), RNF-08.
Depende de: H39.
Critérios de aceite: CA1. Cada fechamento mostra conferido, sistema e diferença por forma.
Testes automáticos: integração.
Feito quando: definição de feito + commit `H88: relatório de caixa (RF-21)`.

#### H89 CMV e margem só com liberação
Requisitos: RF-21 (CA3), RN-13.
Depende de: H55, H22.
Critérios de aceite:
  CA1. Proprietário vê CMV e margem; gerente só depois de liberação do proprietário.
  CA2. Contador e vendedor nunca recebem CMV ou margem, nem nas props.
Testes automáticos: integração CA1, CA2.
Feito quando: definição de feito + commit `H89: CMV e margem (RF-21, RN-13)`.

#### H90 Exportação para o contador e estoque
Requisitos: RF-21 (CA4, erro), RF-21 (estoque).
Depende de: H87.
Critérios de aceite:
  CA1. Contador exporta em CSV vendas, caixa e contas do período permitido.
  CA2. Relatório de estoque mostra saldo, mínimo e movimentos.
  CA3. Sem acesso, recusa sem vazamento de dados.
Testes automáticos: integração CA1 a CA3.
Feito quando: definição de feito + commit `H90: exportação e estoque (RF-21)`.

## Fase F15 — Administração SaaS e assinatura (absorvida pela F22: H91 na H152, H92 na H153, H93 na H154, H94 na H155)
Objetivo: planos, assinatura, suspensão e suporte (RF-22). Usa a conexão de plataforma (D-10).
Concluída quando: Q-05 resolvida, histórias feitas, tag `fase-15`.

#### H91 Planos com limites
Requisitos: RF-22 (CA1). Depende de: H08, PU-004.
Critérios de aceite: CA1. Administrador define planos com limites configuráveis.
Testes automáticos: integração. Feito quando: commit `H91: planos (RF-22)`.

#### H92 Assinatura com teste grátis
Requisitos: RF-22 (CA2). Depende de: H91.
Critérios de aceite: CA1. Loja nova inicia teste grátis conforme o plano.
Testes automáticos: integração. Feito quando: commit `H92: teste grátis (RF-22)`.

#### H93 Suspensão e reativação
Requisitos: RF-22 (CA3, CA4, erro). Depende de: H92.
Critérios de aceite: CA1. Falta de pagamento suspende conforme a política; regularização reativa; dados não se perdem.
Testes automáticos: integração. Feito quando: commit `H93: suspensão e reativação (RF-22)`.

#### H94 Suporte auditado
Requisitos: RF-22 (CA5). Depende de: H91.
Critérios de aceite: CA1. Acesso de suporte a uma loja é explícito, define o tenant e fica em auditoria.
Testes automáticos: integração. Feito quando: commit `H94: suporte auditado (RF-22)`.

## Fase F16 — Polimento e ligações entre telas

Origem: `docs/relatorios/ideias-e-polimento.md`, pedido do usuário em 2026-12-09 ("implementa e pesquisa mais"). Primeira leva sugerida no relatório.

#### H104 PDV mais rápido para o operador
Origem: relatório, Parte 2, itens 1, 3, 8, 10 a 14.
Como operador de caixa, quero fechar a venda pelo teclado e corrigir o pedido sem refazer.
Critérios de aceite:
  CA1. Enter na busca coloca o primeiro produto disponível da lista e limpa a busca; o rótulo não promete código.
  CA2. Cada linha do pedido tem mais e menos (de 1 a 99), com botões de 44 px.
  CA3. F9 lança o valor do formulário aberto (dinheiro ou cartão) e conclui quando cobre o total; no Pix, o botão vira "Confirmar Pix" e o F9 confirma. O número e o troco da última venda ficam na comanda até o próximo item.
  CA4. O troco aparece enquanto o operador digita o valor em dinheiro. Esc volta do pagamento ou das opções aos produtos, com o foco na busca; Enter na observação adiciona o item.
  CA5. Cancelar o pedido limpa itens, cliente, entrega e pagamento, e pode ser desfeito até o próximo item. O aviso de caixa fechado aparece antes do primeiro item.
Testes automáticos: navegador (`e2e/pdv.spec.ts`, H104).
Feito quando: definição de feito + commit `H104: PDV mais rápido para o operador`.
Estado: feita.

#### H105 Conversas do WhatsApp por número e cadastro rápido do cliente
Origem: pedido do usuário; relatório, Parte 1, item 1.
Como operador, quero ver as mensagens de cada cliente juntas e salvar o número desconhecido como cliente.
Critérios de aceite:
  CA1. A mensagem recebida guarda o nome do perfil do WhatsApp, quando vem.
  CA2. A tela de mensagens agrupa por número: a conversa com a mensagem mais recente no topo, com o nome (do cliente ou do perfil), o trecho da última e a quantidade.
  CA3. Número sem cliente tem "Salvar cliente", com nome (do perfil, editável) e telefone preenchidos. Ao salvar, as mensagens antigas daquele número passam a apontar para o cliente; cliente anonimizado não é religado.
  CA4. A loja B não vê as conversas da loja A.
Testes automáticos: integração (`whatsapp.rs`: `conversas_por_numero_e_salvar_cliente_liga_as_mensagens`; o cruzamento de lojas já cobre `mensagens_whatsapp`), serviço (`servico.test.ts`, nome do perfil) e navegador (`e2e/whatsapp.spec.ts`, H105).
Estado: feita.

#### H106 Busca em Vendas e Clientes
Origem: relatório, Parte 1, item 2.
Critérios de aceite:
  CA1. Vendas busca por número, cliente ou telefone e filtra pelo dia; deixa de mostrar só as 50 mais recentes sem saída. O Vendedor continua vendo só as próprias.
  CA2. Clientes busca por nome ou telefone. O cliente no PDV é escolhido por busca, que funciona sem internet.
Testes automáticos: integração (`cliente_na_venda.rs`: `vendas_buscam_por_numero_cliente_telefone_e_dia`) e navegador (`e2e/clientes.spec.ts`, H106 e H107).
Estado: feita (commit junto com a H107: as duas mexem na mesma lista e na mesma ficha).

#### H107 Cliente, venda e PDV ligados
Origem: relatório, Parte 1, item 3.
Critérios de aceite:
  CA1. Cada pedido na ficha do cliente leva à venda; a venda mostra cliente (com link) e canal.
  CA2. "Nova venda" na ficha do cliente abre o PDV com o cliente escolhido; "Conversa" leva à conversa do WhatsApp do número.
Testes automáticos: os mesmos da H106.
Estado: feita.

#### H108 Entregas com mapa e WhatsApp
Origem: relatório, Parte 1, item 6.
Critérios de aceite:
  CA1. O endereço da entrega abre no mapa e o telefone abre a conversa no WhatsApp.
Testes automáticos: navegador (`e2e/delivery-pdv.spec.ts`, H108).
Estado: feita (commit junto com a H109, que também mexe na tela Entregas).

#### H109 Cozinha que avisa e mostra o atraso
Origem: relatório, Parte 2, itens 4 a 6, 17 e 18.
Critérios de aceite:
  CA1. Pedido novo toca um bipe curto (com botão para ligar o som) e fica destacado por alguns segundos; o mesmo vale para pedido novo em Entregas.
  CA2. A espera aparece grande e muda de cor depois de 10 e de 20 minutos.
  CA3. A comanda mostra se é balcão, entrega, retirada ou mesa.
  CA4. "Pronto" fica desativado durante o envio; a fila quebra linha em vez de rolar para o lado.
Testes automáticos: integração (`cozinha.rs`, saída do pedido) e navegador (`e2e/pdv.spec.ts`, H109: destaque, som ligado, saída e espera).
Estado: feita. Fora: desfazer o "Pronto" (relatório, Parte 2, item 17), que pede rota nova; fica para depois.

#### H110 Painel com os últimos pedidos
Origem: relatório, Parte 2, itens 9 e 20.
Critérios de aceite:
  CA1. "Últimos pedidos" lista os pedidos do dia, do mais novo para o mais antigo, com link; sem pedidos, o vazio.
  CA2. "Primeiros passos" só aparece enquanto a loja nunca vendeu; o passo do caixa usa o caixa aberto e cada passo tem link.
Testes automáticos: integração (`painel.rs`, pedidos de hoje em ordem, só os próprios para o Vendedor, nada para quem não vende) e navegador (`e2e/painel.spec.ts`, H110: passos com link, caixa feito, venda some os passos e abre pelo painel).
Estado: feita. A lista mostra os 8 mais recentes; o resto fica em Vendas.

#### H111 Fechamento do caixa sem susto
Origem: relatório, Parte 2, item 19.
Critérios de aceite:
  CA1. Fechar o caixa pede confirmação com o resumo do conferido e da diferença.
  CA2. Falta aparece em vermelho e sobra em amarelo; a justificativa só aparece com diferença.
Testes automáticos: navegador (`e2e/caixa.spec.ts`, H39 com H111: cores, justificativa só com diferença, confirmação com resumo e "Voltar e conferir"; `financeiro.spec.ts` e `pix.spec.ts` confirmam o fechamento).
Estado: feita. Também: "Registrar sangria/suprimento" fica desativado enquanto grava no aparelho (relatório, Parte 2, item 19).

## Fase F17 — Números que ajudam a decidir e operação do dia (pedido do usuário, 2026-12-09)
Origem: docs/relatorios/ideias-e-polimento.md (Partes 1, 3 e 4), itens que não esperam o usuário e não tocam cardápio, mesas e produtos (com a outra sessão). Itens de cardápio e mesa (pedido mínimo, taxa de serviço, chamar garçom, prévia do link) e os mais vendidos com vendas por hora (relatório de tendências) ficam com a outra sessão.

#### H112 Painel comparado com a semana passada
Origem: relatório, Parte 3, item 3.
Critérios de aceite:
  CA1. Vendas e pedidos de hoje aparecem ao lado do mesmo dia da semana passada, até a mesma hora, com a diferença em texto ("+12% que terça passada").
  CA2. Sem venda na semana passada, o painel diz que não há comparação.
Testes automáticos: integração (`painel.rs`, só o mesmo dia até a mesma hora, sem canceladas) e navegador (`e2e/painel.spec.ts`, H110 e H112: loja nova sem comparação).
Estado: feita.

#### H113 Acerto do entregador
Origem: relatório, Parte 1, item 10.
Critérios de aceite:
  CA1. Entregas mostra, por entregador, quantas entregas do dia e a soma das taxas.
  CA2. Entregas canceladas ou estornadas ficam fora.
Testes automáticos: integração (`entregas.rs`, acerto com a entregue e sem a cancelada) e navegador (`e2e/delivery-pdv.spec.ts`, H113: entregue entra no acerto com a taxa).
Estado: feita. Conta só as entregas marcadas como entregues hoje.

#### H114 Estoque baixo leva à compra preenchida
Origem: relatório, Parte 1, item 7.
Critérios de aceite:
  CA1. O aviso de estoque baixo do Painel e a lista de insumos levam à Compra com os insumos abaixo do mínimo já na lista.
  CA2. A quantidade sugerida é o que falta para chegar ao mínimo; o usuário muda antes de salvar.
Testes automáticos: integração (`estoque_minimo.rs`, o que falta por insumo) e navegador (`e2e/estoque.spec.ts`, H114: do Painel à compra preenchida, quantidade mudada e saldo acima do mínimo).
Estado: feita. O custo sugerido é o custo médio atual; o fornecedor é o primeiro da lista.

## Fase F18 — Sem sair da tela: PDV, compras e WhatsApp (pedido do usuário, 2026-12-09)
Origem: docs/relatorios/ideias-e-polimento.md, Parte 1 (itens 4, 8, 9 e 11) e Parte 2 (item 2).

#### H115 Abrir o caixa sem sair do PDV
Origem: relatório, Parte 2, item 2.
Critérios de aceite:
  CA1. Com o caixa fechado, o PDV mostra o valor inicial e "Abrir caixa" ali mesmo; o pedido montado continua na tela.
  CA2. Sem internet, abrir fica desativado com o motivo.
Testes automáticos: integração (`caixas.rs`, aberto do PDV volta ao PDV) e navegador (`e2e/caixa.spec.ts`, H38 e H115: abre no PDV com o pedido montado; `operacao-sem-internet.spec.ts`, H59 CA3: desativado sem internet).
Estado: feita.

#### H116 Cliente novo sem sair do PDV
Origem: relatório, Parte 1, item 4.
Critérios de aceite:
  CA1. No PDV, "Novo cliente" abre um painel com nome, telefone e endereço; ao salvar, o cliente fica escolhido no pedido.
  CA2. O pedido montado continua; sem internet, o painel fica desativado com o motivo.
Testes automáticos: integração (`clientes.rs`, endereço na mesma transação; incompleto não salva o cliente) e navegador (`e2e/delivery-pdv.spec.ts`, H116: entrega com cliente novo, escolhido com o endereço, e recebida).
Estado: feita. Endereço novo para cliente que já existe continua na tela Clientes.

#### H117 Compra a prazo gera a conta a pagar
Origem: relatório, Parte 1, item 9.
Critérios de aceite:
  CA1. A compra escolhe "pago agora" ou "a prazo" com vencimento; a prazo cria a conta a pagar do fornecedor na mesma transação.
  CA2. A compra mostra a conta, e a conta mostra a compra.
Testes automáticos: integração (`compras.rs`, a prazo lança a conta com o total; paga na hora não lança; data inválida recusa) e navegador (`e2e/estoque.spec.ts`, H114 e H117: compra a prazo, ida e volta entre compra e conta).
Estado: feita. Migração 000065 (`contas.compra_id`, uma conta por compra). A prazo pede a permissão de lançar contas. Parcelar a compra fica para depois.

#### H118 Fornecedor com histórico de compras e custo por insumo
Origem: relatório, Parte 1, item 11.
Critérios de aceite:
  CA1. A página do fornecedor lista as compras dele, da mais nova para a mais antiga.
  CA2. Mostra o último custo pago por insumo e a variação contra a compra anterior.
Testes automáticos: integração (`compras.rs`, compras do fornecedor, último custo e anterior, 404 em outra loja) e navegador (`e2e/estoque.spec.ts`, H114 e H117 com H118: da lista de fornecedores à página com a compra e o custo).
Estado: feita.

#### H119 Pedido do WhatsApp lançado no PDV
Origem: relatório, Parte 1, item 8.
Critérios de aceite:
  CA1. "Lançar no PDV" no pedido pendente abre o PDV com os itens casados pelo nome no catálogo, para conferir item a item; o que não casar aparece para escolher.
  CA2. A venda marca o pendente como lançado, uma vez só, mesmo com dois aparelhos.
Testes automáticos: integração (`whatsapp.rs`, pendente no PDV com itens e cliente pelo telefone; duas vendas, o pendente fica com a primeira) e navegador (`e2e/whatsapp.spec.ts`, H119: do pendente ao PDV, item fora do catálogo avisado, venda tira da lista).
Estado: feita. Migração 000066 (estado `lancado`). A integração manda o produto pelo id, então o casamento é pelo id do catálogo, não pelo nome; produto com opções fica para o operador escolher.

## Fase F19 — Balcão, cozinha e entrega (pedido do usuário, 2026-12-09)
Origem: docs/relatorios/ideias-e-polimento.md, Parte 2 (itens 7 e 17), Parte 3 (item 8) e Parte 4 (itens 5 e 16). Numeração H140–H149 combinada com a outra sessão (H120–H139 são dela).

#### H140 Desfazer o "Pronto" da cozinha
Origem: relatório, Parte 2, item 17.
Critérios de aceite:
  CA1. O pedido marcado como pronto aparece em "Acabaram de sair" por 5 minutos, com "Voltar para a fila".
  CA2. Voltar para a fila devolve o pedido na mesma posição; depois de 5 minutos não volta mais.
Testes automáticos: integração (`cozinha.rs`, pronto aparece em "Acabaram de sair", volta para a fila, pronto antigo não volta) e navegador (`e2e/pdv.spec.ts`, H34 e H140).
Estado: feita. A fila já ordena pela hora do pedido, então voltar é só limpar `pronta_em`.

#### H141 Painel de senha na TV
Origem: relatório, Parte 4, item 5.
Critérios de aceite:
  CA1. /senhas mostra em letra grande "Preparando" e "Pronto, pode retirar", com o número do pedido e o nome quando houver.
  CA2. O pronto fica na tela por 15 minutos; a tela se atualiza sozinha.
Testes automáticos: integração (`cozinha.rs`, preparando e pronto, cancelada fora, pronto sai depois de 15 minutos) e navegador (`e2e/pdv.spec.ts`, H34, H140 e H141).
Estado: feita. Mesa e entrega não entram (ninguém retira no balcão); só o primeiro nome aparece, porque a tela fica à vista. Relê a cada 10 s e a cada pedido no canal da cozinha. Item "Painel de senha" no grupo Pedidos do menu.

#### H142 Link do entregador com "Saí" e "Entreguei"
Origem: relatório, Parte 4, item 16.
Critérios de aceite:
  CA1. Ao escolher o entregador, a entrega ganha um link que abre sem login, com endereço, mapa, telefone, valor a cobrar e os botões "Saí" e "Entreguei".
  CA2. Os botões avançam o status como o operador faria; o link só vale para aquela entrega e para de funcionar depois de entregue.
Testes automáticos: integração (`entregas.rs`, link sem login, etapa não pulada, link trocado com o entregador, terminado sem dados) e navegador (`e2e/delivery-pdv.spec.ts`, H142: link pelo WhatsApp do entregador, Saí e Entreguei em outra sessão sem login).
Estado: feita. Migração 000070 (`vendas.link_do_entregador`). O link vai pelo WhatsApp do entregador (wa.me com o texto) ou é copiado; o endereço do link leva o identificador público da loja.

#### H143 PDV no celular sem rodapé gigante
Origem: relatório, Parte 2, item 7.
Critérios de aceite:
  CA1. No celular, o rodapé vira uma linha "N itens · Receber R$ X" que abre a comanda e o pagamento.
  CA2. No computador, nada muda.
Testes automáticos: navegador (`e2e/pdv.spec.ts`, H143: em 390×844 a linha mostra itens e total, abre a comanda e os botões, volta a ser linha depois de receber; em 1280 os botões de sempre).
Estado: feita. "Celular" é a tela abaixo de 64rem, a mesma em que a comanda desce para baixo dos produtos. Sem a linha aberta, os atalhos de teclado do rodapé não valem; tela estreita com teclado é rara.

#### H144 Quanto dura o estoque e lista de compras
Origem: relatório, Parte 3, item 8.
Critérios de aceite:
  CA1. Insumos mostra o consumo médio por dia dos últimos 14 dias e quantos dias o saldo dura.
  CA2. Insumo que acaba em até 3 dias entra na compra sugerida, com a quantidade para 7 dias.
Testes automáticos: integração (`estoque_minimo.rs`, perdas de 14 dias dão 1 kg/dia, antigas e ajuste fora; 3 kg pedem 4 kg na compra, 4 kg não pedem nada) e navegador (`e2e/estoque.spec.ts`, H56 e H144: dura 69 dias, depois 2 dias com aviso e compra para 7 dias).
Estado: feita. Migração 000071: função `lancheiro_consumo_por_dia` (vendas menos reversões, mais perdas; ajuste e inventário não contam), com o papel de quem chama, então a RLS vale. A compra sugerida pega o maior entre o que falta para o mínimo e o que falta para 7 dias.

## Fase F20 — Cardápio digital: funcionamento e mesa (pedido do usuário, 2026-12-09)
Origem: lote do cardápio que a sessão 3d passou a esta sessão, com H120 em diante e as migrations 000060 a 000064. A taxa de serviço da mesa (H125) veio da resposta do usuário à PU-027.

#### H120 Horário de funcionamento e pausa de pedidos
Critérios de aceite:
  CA1. A loja define o horário por dia da semana (sem horário, sempre aberta; fechar antes de abrir passa da meia-noite) e pausa os pedidos por 30 min, 1 h ou até retomar.
  CA2. O cardápio mostra "Aberto até 23:00", "Fechado. Abre hoje às 18:00" ou "Pedidos pausados. Voltam às 20:30"; fechado, deixa navegar e desativa o confirmar com o motivo.
  CA3. Fora do horário ou em pausa, o servidor recusa o pedido com o motivo; o pedido da mesa não passa por essa regra.
Testes automáticos: unidade (`src/funcionamento.rs`: dentro e fora, amanhã, outro dia, passa da meia-noite, dia inteiro), integração (`cardapio.rs`, horário inválido, vendedor sem permissão, fechado recusa, mesa pede, pausa com hora e até retomar) e navegador (`e2e/cardapio.spec.ts`, H120).
Estado: feita. Migração 000060 (`horarios`, `pausado_ate` e `pedido_minimo_centavos`). Dia e minuto vêm do banco no fuso de São Paulo; a pausa vale antes do horário.

#### H121 Pedido mínimo na entrega
Critérios de aceite:
  CA1. A configuração de entrega tem o pedido mínimo; o cardápio mostra quanto falta.
  CA2. Entrega abaixo do mínimo é recusada com "Pedido mínimo para entrega: R$ X."; retirada e mesa não têm mínimo.
Testes automáticos: integração (`entregas.rs`, mínimo negativo recusado, prop no cardápio, entrega abaixo recusada com a mensagem, retirada passa) e navegador (`e2e/cardapio.spec.ts`, H121).
Estado: feita. O mínimo compara os itens, sem a taxa; vale só no cardápio digital (o PDV não tem mínimo).

#### H122 Chamar o garçom e pedir a conta pelo QR da mesa
Critérios de aceite:
  CA1. O cardápio aberto pelo QR da mesa tem "Chamar garçom" e "Pedir a conta"; um chamado aberto por mesa.
  CA2. A tela Mesas recebe o chamado na hora, com selo escrito na mesa, e "Atendido" o limpa.
Testes automáticos: integração (`cardapio.rs`, mesa inválida e tipo inválido recusados, um chamado e um aviso no canal `loja.{id}.mesas`, atendido libera, outra loja não atende, sem módulo 404; `cruzamento_lojas.rs` com a tabela nova) e navegador (`e2e/mesas.spec.ts`, H122).
Estado: feita. Migração 000061 (`chamados_da_mesa`, RLS e um aberto por mesa por índice parcial). Evento `ChamadoDaMesa` no canal privado `loja.{id}.mesas`; sem tempo real, a tela relê a cada 15 s. Chamar de novo com um aberto não abre outro nem avisa.

#### H123 Prévia do link do cardápio
Critérios de aceite:
  CA1. /cardapio/{loja} manda no HTML do servidor og:title, og:description e og:image (capa ou logo, endereço absoluto).
Estado: feita (commit 8140699).

#### H124 Pedir de novo
Critérios de aceite:
  CA1. O acompanhamento do pedido tem "Pedir de novo", que põe os mesmos itens no carrinho, tira os indisponíveis e diz quais saíram.
Estado: feita (commit afee6ad).

#### H125 Taxa de serviço da mesa
Origem: PU-027, respondida pelo usuário em 2026-12-09 ("parametrizável; o dono configura a porcentagem; cancelável se o cliente não aceitar").
Critérios de aceite:
  CA1. O dono liga ou desliga a taxa de serviço e escolhe a porcentagem.
  CA2. A conta da mesa mostra a taxa separada e soma ao total; o pagamento cobra itens mais taxa.
  CA3. Se o cliente não aceitar, o operador tira a taxa daquela conta, e o total volta aos itens.
Testes automáticos: integração (`mesas.rs`, vendedor não configura, acima de 30% recusado, taxa na venda e na conta, recusa vale para o que vier depois, volta a cobrar, com pagamento não muda, conta fecha com a taxa) e navegador (`e2e/mesas.spec.ts`, H125).
Estado: feita. Migração 000062: porcentagem na loja (0 a 30, zero desliga), `vendas.taxa_servico_centavos` calculada ao lançar e `comandas.sem_taxa_de_servico`. O pagamento soma a taxa como soma a taxa de entrega; a pré-conta mostra a taxa como opcional. Recusar ou voltar só antes do primeiro pagamento da comanda. Dividir por item soma só os itens; a taxa fica no que falta.

## Fase F21 — Decisões sensíveis respondidas (Q&A com o usuário, 2026-12-10)
Origem: respostas do usuário às decisões [A] de dinheiro, permissão, dados pessoais e isolamento (`docs/decisoes-para-aprovar.md`). As aprovadas viraram [D]; estas são as mudanças. A H145 vem antes do resto, a pedido do usuário.
Concluída quando: as cinco histórias feitas, suíte e revisão, tag `fase-21`.

#### H145 Isolamento também no login (D-25)
Critérios de aceite: CA1. O papel de banco da loja não lê usuário de outra loja, nem o hash de senha de quem não tem vínculo com a loja ativa. CA2. Sessão e cache não ficam legíveis por consulta de loja: só pelo caminho do framework. CA3. Login, "lembrar de mim", troca de loja e bloqueio de tentativas continuam iguais.
Testes automáticos: isolamento (`cruzamento_lojas`) e os testes de login existentes.

#### H146 E-mail ao Proprietário quando a chave Pix muda (D-37)
Critérios de aceite: CA1. Trocar a chave Pix manda e-mail a todo Proprietário da loja, com a chave mascarada, quem trocou e quando. CA2. Falha no envio não desfaz a troca.
Testes automáticos: integração com `mail::fake`.
Situação: já existia desde a H100 (CA4): o e-mail `ChavePixAlterada` vai pela fila, depois de gravar, a todo Proprietário ativo, com a chave mascarada, quem trocou e quando. Falha na fila não desfaz a troca. Testes em `tests/integracao/chave_pix.rs` (`assert_queued_where::<ChavePixAlterada>`). Nada a fazer; a D-37 não citava o e-mail.

#### H147 Pessoa "Cardápio online" e limites configuráveis (D-60)
Critérios de aceite: CA1. Pedido do cardápio fica em nome da pessoa técnica "Cardápio online" da loja, que não entra no sistema nem aparece na escolha de pessoas. CA2. A loja ajusta o limite por IP (5 a 30 por minuto, padrão 10) e por loja (10 a 120 por minuto, padrão 30). CA3. Fora da faixa, a tela recusa com a faixa no erro.
Testes automáticos: integração (pedido e limites).

#### H148 Conta a pagar ligada ao fornecedor (D-90)
Critérios de aceite: CA1. A conta a pagar pode apontar para um fornecedor cadastrado; o texto livre fica para o que não é fornecedor (aluguel, luz). CA2. A compra a prazo gera a conta já ligada ao fornecedor da compra. CA3. A página do fornecedor mostra as contas em aberto e o total devido a ele.
Testes automáticos: integração e navegador.

#### H149 Status do pedido do cardápio a quem já falou com a loja (D-66)
Critérios de aceite: CA1. O cardápio pede o celular com DDD no pedido. CA2. Se esse número já escreveu à loja (mensagem guardada) ou já é cliente com pedido anterior, recebe no WhatsApp "confirmado", "pronto" e "saiu para entrega". CA3. Número sem histórico não recebe nada (protege o número da loja contra bloqueio).
Testes automáticos: integração com a fila do WhatsApp.

## Trilhas transversais
- Integrações externas: adaptadores com provedor falso (H13, H74); provedores reais dependem de PU-002, PU-003, PU-004.
- Dados de teste e ambientes: banco `lancheiro_test` com cópia isolada por teste (framework); seeder de demonstração (H15) ampliado a cada fase.
- Infraestrutura e deploy: ambiente local; hospedagem adiada (Q-07).
- Dados iniciais / migração: não há sistema anterior.
- Atualização do framework: história própria quando ocorrer; a versão 0.2.0 fica fixada.
- API JSON: só sincronização do PDV, agente de impressão e, na F12, webhooks.

## Cobertura
| Requisito | Histórias |
|---|---|
| RF-01 | H15, H16, H17, H18 |
| RF-02 | H11, H31, H32, H33, H34, H35, H69 |
| RF-03 | H28, H30, H32, H33 |
| RF-04 | H29, H32, H33, H34 |
| RF-05 | H67, H68, H69 |
| RF-06 | H12, H41, H42, H44, H45 |
| RF-07 | H43 |
| RF-08 | H46 |
| RF-09 | H36, H37, H39, H40 |
| RF-10 | H38 |
| RF-11 | H13, H75, H76, H77 |
| RF-12 | H26, H27, H52, H53, H54 |
| RF-13 | H52, H55, H56, H57, H58 |
| RF-14 | H13, H78, H79, H80, H81, H82, H83 |
| RF-15 | H64, H65, H66 |
| RF-16 | H70, H71, H72, H73 |
| RF-17 | H66, H74, H95, H96, H97, H98 |
| RF-18 | H12, H42, H43, H45, H46 |
| RF-19 | H08, H09, H19, H20, H21, H22, H23, H24, H25 |
| RF-20 | H84, H85, H86 |
| RF-21 | H87, H88, H89, H90 |
| RF-22 | H91, H92, H93, H94 |
| RF-23 | H10, H14, H30, H33, H37, H59, H60, H61, H62, H63 |
| RF-24 | H51, H55, H81 |
| RF-25 | H47, H48, H49, H50 |
| RNF-12 | H09, H25 |
| RNF-14 | H11, H34 |
| RNF-15 | H10, H18 |
| RNF-16 | H10, H63 |
| Fundação | H06, H07 (RT-01, RT-02, RT-04, RNF-01) |

## Testes obrigatórios por fase
- Desde a Fase 0: os dois testes de navegador da prova reescritos no projeto real com Playwright (`e2e/pdv-offline.spec.ts`, `e2e/atualizacao-versao.spec.ts`) e o teste de cruzamento entre duas lojas (`tests/integracao/cruzamento_lojas.rs`).
- A cada tabela de loja nova: entrada no teste de cruzamento e verificação de RLS forçada.

## Histórias concluídas antes do projeto real
| Id | Descrição | Estado |
|---|---|---|
| H01 | Estruturar plano por fases | Feita |
| H02 | Provar PDV offline com servidor desligado (prova) | Feita (docs/provas/service-worker.md) |
| H03 | Validar atualização de versão com PDV aberto (prova) | Feita (docs/provas/service-worker.md) |
| H04 | Consolidar checklist técnico de arquitetura | Feita (Gate 4) |
| H05 | Preparar entrada do Gate 5 | Feita (este plano) |

## Histórias de correção e pendências aceitas
| Id | Origem (fase, relato) | Descrição | Fase em que será feita |
|---|---|---|---|
| C-003 | H02 | Safari/Firefox, service worker em espera e PDV real com IndexedDB (PU-007 a PU-009) | F9 (validação humana) |
| C-004 | Revisão F0 (F10) | Teste automático do caminho do `sw.js` novo em espera (`SKIP_WAITING` e `controllerchange`) com venda pendente; hoje só o caminho do 409 do Inertia é testado | Resolvida na H63 (`e2e/atualizacao-versao.spec.ts`) |
| C-005 | Revisão F0 (F16) | A cópia do `/pdv` guardada para uso sem internet mantém nome e e-mail do último operador quando a sessão expira sem sair; sem rede, o próximo operador vê o anterior | Aceita como regra no fechamento da F9 (D-59): sem rede desde o vencimento, o PDV guardado segue com a última pessoa; com rede, o login apaga a cópia (teste `e2e/sessao-sem-rede.spec.ts`) |
| C-006 | H99 | Uma visita parcial do Inertia em voo durante o reinício do servidor deixou o cliente com a versão nova sem recarregar (visto no teste de atualização, corrigido no teste); investigar se acontece num deploy real | Resolvida no fechamento da F9: só acontece com `APP_DEBUG` ligado, que relê o manifesto a cada pedido; em produção a versão fica fixa por processo (diário) |
| C-007 | H16 | Quem já tem conta não cria outra loja: `/cadastro` é só para visitante (D-28). Rota autenticada de loja nova com `lojas::criar` e o usuário da sessão | F2 (feita: `/lojas/nova`) |
| C-008 | H24 | Painel lateral de autorização na hora no PDV (e-mail, senha e motivo de quem autoriza, sem janela modal). O serviço `autorizacao::sensivel` já existe; a tela entra com a primeira ação sensível que tem história: cancelamento, estorno e reabertura (H51). O descarte de impressão falha (H45) já usa `autorizacao::sensivel` numa janela e passa para o mesmo painel. O desconto não tem história no plano (PU-016) | F7 (feita na H51: painel lateral na tela Vendas; o descarte de impressão fica na janela do aviso de falha e usa a mesma conferência de quem autoriza, D-45) |
| C-009 | Revisão F3 | As regras de venda do catálogo (`catalogo::preco_do_item`, `catalogo::conferir_escolhas`, `catalogo::preco_do_combo`) têm só teste de unidade: nada as chama até o PDV existir. O PDV usa essas funções, e a venda ganha teste de integração de H28 CA4 e H29 CA2 e CA3 (combo incompleto não confirma; preço do combo vale para o conjunto, sem somar o preço avulso dos itens) | F4 (feita: `tests/integracao/vendas.rs`; a venda usa `preco_do_combo` para combo) |
| C-010 | Revisão F6 (H42 CA1 a CA3, parcial) | Cupom fiscal, retirada e pré-conta ainda não têm quem os gere: aparecem desativados na tela Impressoras, com a etapa em que chegam, e o servidor recusa ligá-los. Retirada nasce com o pedido para retirada, pré-conta com a mesa e cupom fiscal com a NFC-e. Cada história que criar o documento chama `impressao::gerar_se_ativo`, tira o documento de `impressao::DOCUMENTOS_FUTUROS` e ganha o teste de ligado e desligado; a H42 só vira feita depois dos três | Retirada feita na F10 (`vendas::imprimir_retirada`, no PDV e no cardápio) e pré-conta na F11 (botão na mesa), com teste de ligado e desligado; falta o cupom fiscal, na F13 |
| C-011 | Revisão F6 (melhoria) | Testes de navegador antigos dividem a Lancheria do Zé e dependem da ordem: o Painel conta agente pareado por outro teste, a captura do PDV usa a chave Pix cadastrada pelo `pix.spec.ts`. Teste novo roda em loja própria (`lojaPropria` em `e2e/ajuda.ts`); cada teste antigo passa para loja própria ou dados próprios quando o arquivo dele for alterado. Desde a otimização da suíte (docs/relatorios/tempo-da-suite.md), cada processo do Playwright tem banco próprio, copiado do modelo, e a captura do PDV já tem a própria chave Pix; os arquivos de um mesmo processo ainda dividem a Lancheria do Zé daquele banco | Contínuo; os que restarem, na F9 |
| C-012 | Fase 7 (H51) | Venda cancelada ou estornada continua na fila da cozinha até ser marcada como pronta. O RF-24 não pede tirar da fila; decidir com a operação da cozinha se ela some ou aparece riscada | Resolvida no fechamento da F9 (D-58) |
| C-013 | H59 CA3 (parcial) | Sem internet, o PDV ainda não mostra desativados o desconto acima do limite, o link de pagamento, o Pix com confirmação automática e a NFC-e, porque nenhum existe. O Pix pela chave continua funcionando sem internet (D-23). Cada história que criar uma dessas ações desativa a ação sem internet, com o motivo, e ganha o teste de navegador; a H59 só vira feita depois das quatro (D-53) | F12 (link e Pix automático), F13 (NFC-e); desconto sem história (PU-016) |
| C-014 | H69 | Entrega lançada no PDV não cobra taxa: o total da venda e os pagamentos ainda não levam taxa de entrega. O cardápio digital já mostra e grava a taxa (`vendas.taxa_entrega_centavos`) | Resolvida no fechamento da F10 (D-62): o PDV calcula a taxa pela regra da loja ou o operador digita; o pagamento cobre itens e taxa (`entregas.rs::entrega_do_pdv_cobra_a_taxa`, `e2e/delivery-pdv.spec.ts`) |

## Pedidos avulsos do usuário (H170 a H174, H180)

#### H170 Até 3 telefones por cliente, um deles o principal (pedido do usuário, 2026-12-10)
Critérios de aceite: CA1. A ficha do cliente guarda até 3 telefones e marca qual é o principal; o principal é o que vai na entrega e no WhatsApp. CA2. Número inválido ou repetido na mesma ficha é recusado no campo, e o principal não pode ficar em branco. CA3. Os outros números também acham o cliente: busca da lista de clientes, do PDV e de vendas, mensagens e pedidos do WhatsApp. CA4. Exportar os dados (LGPD) leva todos os números, e excluir os dados apaga todos.
Testes automáticos: integração (`tests/integracao/telefones_do_cliente.rs`).

#### H180 Abertura da loja automática ou manual, à vista em toda tela (pedido do usuário, 2026-12-10)
Contexto: o usuário não achou onde abrir a loja (a pausa e o horário ficavam dentro do Cardápio digital).
Critérios de aceite: CA1. Em Configurações, a seção "Abertura da loja" escolhe automática (dias da semana e períodos de horas) ou manual. CA2. No modo manual, "Abrir a loja" e "Fechar a loja" abrem e fecham o cardápio na hora. CA3. O topo de toda tela da loja mostra aberta, fechada ou pausada e leva às ações (abrir, fechar, pausar, retomar) e aos horários. CA4. Abrir, fechar, pausar e retomar pedem confirmação ("Tem certeza?") antes de valer. CA5. A pausa continua valendo sobre os dois modos; pedido da mesa não segue a abertura.
Testes automáticos: integração (`tests/integracao/abertura.rs`).

## Fase F22 — Painel da plataforma (pedido do usuário, 2026-12-10)
Objetivo: o administrador da plataforma vê e administra todas as lojas, os planos e as assinaturas, com ações controladas e auditadas (RF-22; desenho em `docs/pesquisa-painel-da-plataforma.md`; escolhas na D-103). Absorve H91 a H94 da F15.
Concluída quando: H150 a H158 feitas; H159 espera a PU-004.

#### H150 Equipe da plataforma com papéis e painel próprio
Critérios de aceite: CA1. Pessoa da equipe tem papel (dono da plataforma, financeiro, suporte); sem segundo fator ligado, o `/plataforma` não abre. CA2. O painel tem moldura própria, com menu das áreas. CA3. O dono da plataforma convida, muda papel e desativa; tudo vai para a auditoria da plataforma, que não pode ser alterada nem apagada.

#### H151 Lojas com retrato de uso e ficha da loja
Critérios de aceite: CA1. Lista com busca e filtro por estado e plano, último pedido e saúde. CA2. Retrato de uso por loja e dia gravado por trabalho agendado, só com números, sem dado de cliente. CA3. Ficha da loja com plano, assinatura, uso e histórico de ações.

#### H152 Planos com funcionalidades e limites (H91)
Critérios de aceite: CA1. Dono da plataforma cria e altera planos com funcionalidades e limites. CA2. `acesso::pode` resolve interruptor geral, exceção com prazo, plano, estado da assinatura e escolha do dono, nessa ordem. CA3. Limite de pessoas é conferido no servidor. CA4. Exceção por loja tem motivo, autor e prazo.

#### H153 Assinatura com teste grátis e provedor falso (H92)
Critérios de aceite: CA1. Loja nova começa em teste de 14 dias no plano Completo. CA2. Trocar plano passa pelo adaptador de cobrança (provedor falso nos testes). CA3. Webhook de cobrança conferido por token, idempotente pelo id do evento.

#### H154 Inadimplência, suspensão e reativação (H93)
Critérios de aceite: CA1. Em atraso mostra faixa; restrita deixa a retaguarda só leitura e o PDV vendendo; suspensa só na troca do dia. CA2. Pagamento confirmado reativa na hora. CA3. Nenhum dado é apagado.

#### H155 Sessão de suporte auditada (H94)
Critérios de aceite: CA1. Sessão de suporte define a loja, o motivo e dura 30 minutos, só leitura. CA2. Escrita recusada no servidor em modo leitura. CA3. Registro na auditoria da plataforma e na da loja; faixa visível em toda tela.

#### H156 Ações controladas
Critérios de aceite: CA1. Estender teste, liberar funcionalidade por prazo, suspender e reativar manualmente e registrar pagamento por fora, cada uma conforme o papel, com motivo e auditoria.

#### H157 Visão geral com métricas
Critérios de aceite: CA1. Lojas por estado, receita mensal recorrente, testes que viraram pagantes, lojas paradas e inadimplência, calculados a partir das assinaturas e do retrato de uso.

#### H158 Comunicados
Critérios de aceite: CA1. Dono da plataforma publica aviso para todas as lojas ou por plano, com início e fim; aparece como faixa na retaguarda.

#### H159 Asaas real (depende da PU-004)
Critérios de aceite: CA1. Cliente e assinatura criados no sandbox do Asaas; webhook real conferido; conciliação diária.

## Fase F23 — iFood por integração direta (espera o usuário: CNPJ e conta profissional no iFood; D-100)
Objetivo: pedidos do iFood entram no Lancheiro como canal, sem intermediário. **Depende de CNPJ do usuário** e vem depois da F13 (fiscal).
Requisitos levantados (2026-12-10): homologação só com conta profissional (CNPJ); módulos obrigatórios Order e Events; app pronto antes de pedir (o iFood testa o app inteiro); polling de `/events:polling` a cada 30 segundos (mantém a loja aberta no iFood) e acknowledgment só depois de gravar; confirmação assíncrona (202); cancelamento com os motivos do iFood; mostrar bandeira, troco, cupom e quem paga, observações, código de retirada e CPF/CNPJ da nota; deduplicar eventos. Sem prazo oficial de homologação e sem tabela pública de preço da API: perguntar no portal do desenvolvedor.

#### H160 Conta e credenciais do iFood por loja, com provedor falso
#### H161 Polling de eventos e acknowledgment, com deduplicação
#### H162 Pedido do iFood vira venda no PDV e na cozinha, com pagamento, cupom e observações
#### H163 Confirmar, preparar, pronto e despachar refletidos no iFood
#### H164 Cancelamento com os motivos do iFood
#### H165 Homologação no portal do iFood (depende de CNPJ)

