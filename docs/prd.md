# PRD — Sistema Lancheiro

Versão: 1.3 · Data: 2026-12-07 (1.3: Pix em dois modos, RN-15 e RN-16, D-23) · Aprovado por: usuário proprietário do projeto

Estados: `[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto.

## 0. Leia primeiro, agente

1. Leia este documento inteiro antes de começar. Este documento é a fonte de verdade para escopo, ordem das fases e pendências. Para critérios de aceite, regras de negócio, casos de uso e RNFs, a fonte de verdade é docs/requisitos.md; as seções 7 a 10 daqui são resumos. Se houver divergência, pare e relate.
2. Siga a ordem de fases e histórias de `plano.md`.
3. Uma história só está feita quando seus critérios de aceite têm teste automático e todos os testes passam.
4. Itens [P] e [A] não são implementados: pare e pergunte. Itens [H] podem ser implementados somente em sandbox ou ambiente local, usando a hipótese registrada e marcando a decisão como revisável em docs/decisoes.md. Nenhum item [H] vai para produção sem virar [C] ou [D].
5. Em decisão técnica não prevista, escolha a opção mais simples que atende aos requisitos e registre o motivo em `docs/decisoes.md`. Se a decisão muda comportamento visível, regra de negócio, dado guardado ou custo, pare e pergunte.
6. Pare ao fim de cada fase e aguarde a validação humana.
7. Mantenha `status.md` atualizado; ao retomar, comece por ele.
8. Laravel Rust full-stack, com páginas React entregues por Inertia, em projeto único. Antes de implementar, confirme cada recurso na documentação oficial da versão instalada e no código do projeto. Não use sintaxe de Laravel PHP.
9. Regra de negócio e autorização ficam no Rust. A página apresenta o que recebe. Ao mudar rotas, páginas ou props, atualize `docs/rotas-e-paginas.md` e os dois lados na mesma história.

## 1. Visão geral

Sistema SaaS multi-loja para lanchonetes e hamburguerias operarem PDV, caixa, estoque, produtos, impressão, canais próprios e integrações substituíveis no Brasil. Cada loja cria sua própria operação por autoatendimento e permanece isolada das demais.

## 2. Contexto e problema

Ferramentas desconectadas causam pedidos incorretos, comandas perdidas, caixa incompatível, estoque desatualizado e emissão fiscal improvisada. O produto integra canais de venda no mesmo fluxo operacional, com velocidade no atendimento e rastreabilidade.

## 3. Objetivos

- Criar lojas por autoatendimento com configuração inicial própria.
- Registrar vendas rápidas de balcão, mesa e delivery.
- Controlar caixa, pagamentos locais, estoque e compras.
- Emitir fichas e comandas em impressoras térmicas.
- Publicar cardápio digital e receber pedidos próprios.
- Separar usuários, permissões e ações sensíveis.
- Preparar NFC-e, Pix, link e assinatura como integrações substituíveis.
- Entregar pedido típico em até 20 segundos e venda simples em até 10 segundos.

## 4. Público-alvo, personas e perfis

- P-01 Proprietário: administra loja, plano, dados fiscais, usuários e configurações.
- P-02 Gerente: opera vendas, caixa, estoque, compras, fiscal e relatórios.
- P-03 Vendedor: vende, recebe no caixa atribuído e consulta vendas próprias.
- P-04 Contador: consulta e exporta dados financeiros e fiscais permitidos; nunca vê lucro ou margem.
- P-05 Administrador da plataforma: administra planos, assinaturas, suporte e indicadores.
- Cliente final: compra presencial ou por delivery.

## 5. Escopo

### 5.1 Dentro do escopo do MVP

Loja, usuários e permissões; produtos e composição; PDV; caixa e recebimento local; impressão; clientes e correções de venda; estoque e compras; operação offline; cardápio e delivery próprio; mesa e WhatsApp; Pix/link em sandbox; NFC-e em sandbox; financeiro e relatórios; administração SaaS.

### 5.2 Fora do escopo com motivo

| Item | Motivo | Reavaliar quando |
|---|---|---|
| iFood e outros marketplaces | Integração futura não bloqueia o núcleo | Após piloto e homologação |
| TEF e maquininhas integradas | Cartão manual atende o MVP | Após núcleo estável |
| Totem de autoatendimento | Canal futuro reutiliza núcleo | Após primeiro piloto |
| Bar e adega | Segmentos específicos não fazem parte da primeira entrega | Após validar lanchonete/hamburgueria |
| Fiado completo | MVP mantém cadastro de cliente sem crédito ou cobrança | Fase posterior, após piloto |
| Demais itens não listados | O pedido é avaliar caso a caso | Após piloto |

### 5.3 Versões futuras

Integrações iFood, 99Food, Keeta, Rappi, aiqfome, TEF, maquininhas, totem e fiado completo.

## 6. Plano de fatias

### Fase 0 — Prova técnica
RF coberto: RT-06 e RT-07; riscos R-01, R-02 e R-03.
Valida autenticação multi-loja, tempo real PDV-cozinha, fiscal sandbox, Pix sandbox, fila de impressão e PWA/service worker com o PDV abrindo sem servidor antes do núcleo.
Decisão obrigatória: definir armazenamento local, fila de sincronização e idempotência para operação sem internet, registrando a estratégia em docs/decisoes.md.
Entrega: ambiente de prova capaz de validar riscos técnicos principais e operação offline planejada.
Pronto quando: autenticação multi-loja, tempo real, fiscal sandbox, Pix sandbox, fila de impressão e reconciliação offline passam em testes automáticos; R-03 tem solução local definida.
Depende de: nenhuma fase anterior; candidatos de sandbox e solução de impressão local devem estar disponíveis para as provas.

### Fase 1 — Criar loja, login e configuração inicial
RF coberto: RF-01.
Entrega: proprietário cria conta própria, escolhe modelo pronto, ajusta configurações da loja e recebe o PWA com manifesto e instalação.
Pronto quando: teste automático cria uma loja isolada, aplica e altera o modelo inicial sem duplicar dados.
Depende de: Fase 0 e nenhuma pendência bloqueante.

### Fase 2 — Usuários, perfis e permissões
RF coberto: RF-19.
Entrega: proprietário convida usuários, atribui perfis e gerente cria vendedores.
Pronto quando: testes automatizados cobrem convites, limites, autorização sensível e isolamento por perfil e loja.
Depende de: Fases 0 e 1.

### Fase 3 — Produtos, categorias, adicionais, complementos e combos
RF cobertos: RF-03, RF-04 e RF-12; inclui produtos, categorias, adicionais, complementos e combos.
Entrega: operador cadastra produtos e categorias, monta adicionais, opções obrigatórias e combos.
Pronto quando: catálogo aceita configuração válida e rejeita produto, opção ou combo incompleto em testes automáticos.
Depende de: Fases 0, 1 e 2.

### Fase 4 — PDV de balcão
RF coberto: RF-02.
Entrega: vendedor lança produto por busca ou catálogo, opções e observações em venda rápida de balcão.
Pronto quando: venda típica e simples passam nos critérios de tempo, opção obrigatória e comanda em testes locais seguindo a estratégia offline da Fase 0.
Depende de: Fases 0, 1, 2 e 3.

### Fase 5 — Caixa e recebimento local
RF cobertos: RF-09, RF-10 (com o Pix pela chave, modo 1 da RN-15).
Entrega: operador abre caixa, registra movimentos, recebe dinheiro/cartão manual misto e Pix pela chave (QR Code montado no próprio sistema, recebimento confirmado pelo operador) e fecha por forma de pagamento, com o Pix pela chave conferido à parte. O Proprietário cadastra a chave Pix da loja como ação sensível (RN-16).
Pronto quando: abertura, segunda abertura, troco, pagamento misto, sangria, suprimento e diferença passam em testes automáticos seguindo a estratégia offline da Fase 0; o código Pix gerado é validado por decodificador do padrão (com o CRC); confirmação manual auditada; alteração da chave só pelo Proprietário, com senha, auditoria mascarada e e-mail aos proprietários; chave isolada por loja no teste de cruzamento.
Depende de: Fases 0, 1, 2, 3 e 4.

### Fase 6 — Impressão de comanda, pontos e estações
RF cobertos: RF-06, RF-07, RF-08, RF-18.
Entrega: loja configura impressoras e pontos, separa comandas por estação e reimprime documentos próprios permitidos.
Pronto quando: impressão por ponto, categoria padrão, compartilhamento, fila após falha e reimpressão auditada passam em testes; R-03 está implementado seguindo a estratégia offline da Fase 0.
Depende de: Fases 0, 3, 4 e 5; decisão da solução local de impressão R-03.

### Fase 7 — Cliente e correções de venda
RF cobertos: RF-24, RF-25.
Entrega: operador cadastra cliente e cancelamentos, estornos, devoluções e reaberturas preservam caixa, estoque, fiscal e auditoria.
Pronto quando: CPF/CNPJ, endereços, vínculo, autorização, motivo e efeitos operacionais em caixa e estoque passam em testes automáticos.
Depende de: Fases 1, 2, 4, 5 e 6.

### Fase 8 — Estoque, fornecedores, compras e ficha técnica
RF cobertos: RF-12, RF-13; inclui fornecedores, compras e entrada de mercadoria do RF-12.
Entrega: operador cadastra fornecedores, registra compras e entradas, mantem fichas técnicas e controla perdas, ajustes e inventário.
Pronto quando: compra atualiza custo e estoque, venda baixa componentes, perda e ajuste preservam histórico e mínimo gera alerta em testes automáticos.
Depende de: Fases 3, 4, 5 e 7.

### Fase 9 — Testes e endurecimento da operação com internet instável
RF coberto: RF-23.
Entrega: operação já construída é reconciliada com segurança durante quedas, sem duplicar vendas, caixa ou baixa de estoque.
Pronto quando: testes sem rede cobrem operação local, fila, sincronização idempotente, conflitos e bloqueio de operações de servidor.
Depende de: Fases 0, 3, 4, 5, 6 e 8; estratégia offline registrada na Fase 0.

### Fase 10 — Cardápio digital e delivery próprio
RF cobertos: RF-05, RF-15.
Entrega: cliente pede por link/QR e operador registra endereço, taxa, estimativa, entregador e status próprio.
Pronto quando: pedido público entra no fluxo interno sem digitação e entrega/retirada seguem regras em testes automáticos.
Depende de: Fases 3, 4, 7 e 9.

### Fase 11 — Mesa e WhatsApp
RF cobertos: RF-16, RF-17.
Entrega: loja ativa mesa, comanda e divisão configurável e opera WhatsApp desligado, manual, por link, API oficial ou conexão por QR Code (não oficial).
Pronto quando: ocupação, comanda, divisão e cada modo de WhatsApp passam em testes automáticos.
Depende de: Fases 1, 3, 4 e 10.

### Fase 12 — Pix e link de pagamento em sandbox
RF coberto: RF-11 (modo 2 da RN-15, Pix com confirmação automática; sem mudança). Alterar credenciais segue a RN-16.
Entrega: venda gera cobrança em sandbox, reconcilia retorno e não duplica pagamento ou baixa.
Pronto quando: cobrança, confirmação, expiração, falha e reconexão passam em testes de sandbox.
Depende de: Fases 0, 4, 5 e 9; Q-04 resolvida apenas para escolher candidato de sandbox nesta fase.

### Fase 13 — NFC-e em sandbox
RF coberto: RF-14.
Entrega: venda gera solicitação fiscal em sandbox, guarda retorno/rejeição e segue contingência. Inclui o efeito fiscal das correções de venda do RF-24 (cancelamento de NFC-e e devolução).
Pronto quando: emissão, cancelamento, inutilização, rejeição e contingência passam em testes de sandbox.
Depende de: Fases 0, 4, 5, 7 e 12; Q-03 escolhida para sandbox e Q-08 tratada antes de produção real.

### Fase 14 — Financeiro e relatórios
RF cobertos: RF-20, RF-21.
Entrega: proprietário lança despesas e parcelas, consulta fluxo e relatórios permitidos pelo perfil.
Pronto quando: baixa parcial, cancelamento, fluxo, separação de margem e exportação fiscal passam em testes automáticos.
Depende de: Fases 5, 8, 13 e regras de permissão da Fase 2.

### Fase 15 — Administração SaaS e cobrança da assinatura
RF coberto: RF-22.
Entrega: administrador define planos e acompanha teste grátis, suspensão, reativação e suporte.
Pronto quando: limites, assinatura, falta de pagamento, reativação e auditoria passam em testes automáticos.
Depende de: Fases 1 e 2; Q-05 resolvida antes da primeira loja pagar.

## 7. Requisitos funcionais consolidados

Os critérios completos permanecem em `docs/requisitos.md` e cada requisito abaixo é parte desta versão.

- RF-01 Criar loja por autoatendimento: proprietário cria loja, escolhe modelo pronto e ajusta configuração sem interferência externa.
- RF-02 Operar PDV no pico: busca ou catálogo lança produtos, valida opções e registra observações.
- RF-03 Configurar adicionais e complementos: adicionais pagos, gratuitos, obrigatórios e observações variam por produto.
- RF-04 Configurar combo: combina itens, opções e preço próprio.
- RF-05 Registrar pedido de delivery próprio: endereço, taxa, estimativa, entregador e status.
- RF-06 Configurar impressoras: associa térmicas 58/80 mm a pontos e documentos.
- RF-07 Separar comanda por estação: categorias vão às estações configuradas ou à estação padrão.
- RF-08 Reimprimir documento: P-01, P-02 e P-03 em documentos próprios permitidos; registra usuário e hora.
- RF-09 Operar caixa: abertura, sangrias, suprimentos e fechamento por forma de pagamento.
- RF-10 Receber venda: pagamento único ou misto, troco, cartão manual sem TEF e Pix pela chave (BR Code montado no sistema, funciona sem internet, recebimento confirmado pelo operador com auditoria, conferido à parte no fechamento).
- RF-11 Receber Pix e link por API: criação, reconciliação e idempotência por loja (modo 2 do Pix).
- RF-12 Cadastrar produtos e fornecedores: produtos, categorias, fornecedores e compras.
- RF-13 Controlar estoque: baixa por ficha técnica, perdas, ajustes, inventário e mínimo.
- RF-14 Emitir NFC-e: P-01 e P-02 emitam e cancelem; P-03 pode emitir na venda, mas não cancelar.
- RF-15 Publicar cardápio digital: link ou QR, opções, observações e conversão automática em pedido.
- RF-16 Operar mesa opcional: ocupação, garçom, comanda e divisão.
- RF-17 Receber pedido pelo WhatsApp: desligado, manual, link, API oficial ou conexão por QR Code (não oficial, serviço próprio, D-17).
- RF-18 Emitir ficha e documentos por ponto: caixa, balcão e cozinha recebem documentos ativados.
- RF-19 Convidar usuários e gerenciar perfis: convites, perfis padrão e personalizados.
- RF-20 Registrar financeiro mínimo: contas, baixas parciais e fluxo mínimo.
- RF-21 Emitir relatórios: vendas, caixa, CMV, margem, estoque e exportação fiscal.
- RF-22 Administrar SaaS: planos, assinaturas, suspensão, reativação e suporte.
- RF-23 Operar com internet instável: operações locais, fila, sincronização e idempotência; servidor para operações dependentes.
- RF-24 Cancelar, estornar, devolver e reabrir venda: autorização, motivo, efeitos em caixa/estoque/NFC-e e auditoria.
- RF-25 Cadastrar cliente: nome, telefone, CPF/CNPJ opcional, endereços e vínculo com venda.

## 8. Regras de negócio

RN-01 a RN-16, incluindo isolamento por tenant, proprietário mínimo, autorização sensível, produto com composição, entrega, impressão, fiado fora do MVP, métricas, contador sem lucro/margem, configuração de impressão separada, Pix em dois modos com o dinheiro sempre direto para a conta da loja (RN-15) e alteração da chave Pix e das credenciais como ação sensível do Proprietário (RN-16).

## 9. Fluxos de usuário e casos de uso

UC-01 Criar loja; UC-02 Abrir caixa; UC-03 Fechar caixa; UC-04 Receber venda; UC-05 Emitir NFC-e; UC-06 Pedido pelo cardápio digital; UC-07 Entregar pedido próprio; UC-08 Montar pedido de lanchonete; UC-09 Cancelar ou estornar venda.

Os fluxos, pré-condições e erros completos estão em `docs/requisitos.md`.

## 10. Requisitos não funcionais

- RNF-01 a RNF-16 conforme a tabela de `docs/requisitos.md`.
- PWA instalável e atualização segura: RNF-15 e RNF-16.
- Celular, tablet e computador: RNF-01.
- Dados isolados por loja e permissões validadas no servidor: RNF-02 e RNF-03.
- Auditoria, LGPD, backup, autenticação e operação offline: RNF-04, RNF-10 a RNF-13.
- Pedido típico em até 20 s, simples em até 10 s e toque em menos de 200 ms: RNF-05 e RNF-07.
- Tempo real entre pedido confirmado e cozinha em até 1 s no piloto: RNF-14.

## 11. Integrações

- INT-01 NFC-e fiscal: bidirecional com a venda; usa adaptador substituível.
- INT-02 Pix com confirmação automática (modo 2): bidirecional em sandbox durante o desenvolvimento.
- INT-07 Pix pela chave (modo 1): BR Code montado no próprio sistema, sem provedor e sem chamada externa.
- INT-08 E-mail de aviso aos proprietários quando a chave Pix ou as credenciais mudam (RN-16).
- INT-03 Link de pagamento: bidirecional em sandbox durante o desenvolvimento.
- INT-04 iFood e apps futuros: fora do MVP, estado Pendente.
- INT-05 Impressora térmica: saída local por componente intermediário.

## 12. Restrições técnicas

| Id | Restrição | Como é verificada |
|---|---|---|
| RT-01 | Laravel Rust full-stack em projeto único | Versão fixada e repositório revisado |
| RT-02 | Inertia, React, TypeScript, Vite e Tailwind | Dependências e páginas revisadas |
| RT-03 | Regras de negócio em módulos Rust independentes | Testes de dependência e arquitetura |
| RT-04 | Atualização de framework só em tarefa própria | Pipeline roda toda a suíte antes e depois |
| RT-06 | Prova técnica antes do núcleo | Fase 0 concluída e registrada |
| RT-07 | Prova cobre cinco riscos principais | Cinco critérios de passagem registrados |

## 13. Riscos e dependências

- R-01 Framework beta: fixar versão e atualizar separadamente.
- R-02 Integração fiscal: adaptador substituível e contingência.
- R-03 Impressora local: agente local ou equivalente decidido na arquitetura.
- R-04 Opcionais não confirmados não bloqueiam o núcleo e passam pela fatia indicada.
- R-12 Bloqueio do número da loja na conexão de WhatsApp por QR Code: modo opcional, aviso na ativação, cardápio por link como reserva, versão do Baileys fixada.
- R-13 Quebra da conexão por QR Code por mudança do WhatsApp: modo opcional, aviso na ativação, cardápio por link como reserva, versão do Baileys fixada.
- R-14 Pix pela chave confirmado sem o dinheiro ter caído: tela explica que o sistema não confirma, confirmação auditada, pendentes destacados e Pix pela chave conferido à parte no fechamento.
- R-15 Chave Pix trocada por acesso indevido: só o Proprietário altera, com senha de novo, auditoria mascarada e e-mail a todos os proprietários.

## 14. Critérios de sucesso

| Critério | Medida | Quando medir |
|---|---|---|
| Velocidade do PDV | 30 vendas típicas em até 20 s; 30 simples em até 10 s | Ambiente local com dados de exemplo; repetir no piloto |
| Responsividade | 100% das interações críticas confirmadas em menos de 200 ms em rede instável | Ambiente local com dados de exemplo; repetir no piloto |
| Isolamento | 100% dos testes multi-loja rejeitam dados de outra loja | Cada fase |
| Impressão | documento falho permanece na fila até reprocessamento ou descarte autorizado | Ambiente local com dados de exemplo; repetir no piloto |
| Caixa | diferença positiva ou negativa registrada por forma de pagamento | Fechamentos de teste |
| NFC-e e Pix | fluxo completo validado em sandbox antes de dados reais | Fases 12 e 13 |

## 15. Pendências e decisões em aberto

| Id | Item | Estado | O que falta | Bloqueia qual fase |
|---|---|---|---|---|
| Q-03 | Provedor fiscal | [H] | Escolher um candidato de sandbox para a prova técnica na Fase 0; usar adaptador substituível | Fase 0 para sandbox; Fase 13 para uso real |
| Q-04 | Pix e link | [H] | Escolher um candidato de sandbox para a prova técnica na Fase 0; usar adaptador substituível | Fase 0 para sandbox; Fase 12 para uso real |
| Q-05 | Cobrança da assinatura | [H] | Escolher provedor antes da primeira loja pagar | Fase 15 |
| Q-06 | Volume real | [H] | Revisar estimativa após uso real | Infraestrutura pós-desenvolvimento |
| Q-07 | Infraestrutura publicada | [H] | Decidir hospedagem na arquitetura | Implantação além do ambiente local |
| Q-08 | Obrigações fiscais reais | [P] | Contador e dados reais antes de emissão fiscal real | Produção da Fase 13; não bloqueia sandbox |
| Q-09 | Prazo e orçamento | [C] | Sem data-alvo; custo deve permanecer mínimo | Nenhuma fase |
| R-03 | Solução de impressão local | [A] | Decidir agente local ou equivalente antes da prova da fila de impressão | Fase 0 |
| INT-04 | iFood e apps | [P] | Homologação futura | Fora do MVP |

## 16. Histórico de versões

| Versão | Data | Mudança | Gates reabertos | Aprovado por |
|---|---|---|---|---|
| 1.3 | 2026-12-07 | Pix em dois modos por loja (RN-15): modo 1, Pix pela chave com BR Code montado no sistema e confirmação manual, entra no RF-10 (CA5 a CA12) e na Fase 5; modo 2 é o RF-11 da Fase 12, sem mudança. Alteração de chave e credenciais como ação sensível (RN-16). Integrações INT-07 e INT-08; riscos R-14 e R-15; D-23 | Nenhum | usuário proprietário do projeto |
| 1.2 | 2026-12-07 | RF-17 ganha o quinto modo "Conexão por QR Code (não oficial)" com serviço próprio em Node e Baileys (D-17); riscos R-12 e R-13 | Nenhum | usuário proprietário do projeto |
| 1.1 | 2026-12-07 | RF-23 limitado ao caixa já autenticado e aberto; ações sensíveis, mesa, garçom e cardápio exigem conexão; limite inicial de 12 horas ou 500 eventos | Nenhum; Gate 3 não reaberto | usuário proprietário do projeto |
| 1.0 | 2026-12-07 | PRD aprovado com ajuste fiscal das correções atribuído à Fase 13 | Nenhum | usuário proprietário do projeto |
| 0.1 | 2026-12-07 | Rascunho inicial consolidado com Gate 2 aprovado | Gate 3 pendente | — |
