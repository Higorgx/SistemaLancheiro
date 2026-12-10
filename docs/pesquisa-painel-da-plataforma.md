# Pesquisa — Painel do administrador da plataforma

Atualizado em: 2026-12-10

Pedido do usuário: um painel para quem administra o Lancheiro inteiro. Essa pessoa não precisa ter loja, mas pode ter uma. Ela vê todas as lanchonetes, executa ações controladas sobre a plataforma, acompanha o pagamento das assinaturas e decide que funcionalidade cada loja pode usar. Este relatório diz como construir o painel. A implementação vem depois, por histórias.

Requisito de origem: RF-22 (Administrar SaaS, CA1 a CA5), Fase 15 (H91 a H94), questão Q-05 e pendência PU-004 (conta sandbox no Asaas). A escolha do provedor de cobrança já está na Parte 2 de `docs/pesquisa-pagamentos-fiscal-hospedagem.md`: Asaas.

## Resumo

1. **O que já existe:** o administrador é marcado pela tabela `administradores_da_plataforma`, preenchida só pelo comando `admin:criar`. A tela `/plataforma` lista as lojas com data de criação e número de pessoas. O resto do RF-22 está por fazer.
2. **O painel tem sete áreas:** visão geral, lojas, ficha da loja, planos, cobranças, auditoria e equipe. Cada ação sobre uma loja (suspender, estender teste, liberar funcionalidade, entrar como suporte) pede motivo, fica na auditoria e, quando mexe na loja, aparece também para o dono dela.
3. **Plano permite, dono liga.** O plano define o que a loja pode usar (funcionalidades e limites). Os módulos que já existem (mesa, WhatsApp, cardápio e outros) continuam sendo a escolha do dono, mas só dentro do que o plano permite. Exceção por loja é registro próprio, com motivo, autor e data de fim. A cobrança fica de fora: nenhum código pergunta "qual o plano", só "esta loja pode usar X?".
4. **A assinatura tem estados e tolerância.** Os estados são teste, ativa, em atraso, restrita, suspensa, cancelada e encerrada. Para lanchonete há uma regra própria: **o PDV nunca trava no meio do expediente.** A restrição começa na retaguarda, a suspensão acontece na troca do dia e o dado nunca se apaga por falta de pagamento.
5. **As lojas são vistas sem quebrar o isolamento.** O papel de plataforma não lê dados de loja (D-10), e isso continua assim. Um trabalho agendado entra em cada loja pelo caminho normal e grava um **retrato de uso** só com números (último pedido, pedidos no dia, aparelhos, erros de impressão) numa tabela da plataforma. A visão geral e a saúde de cada loja saem desse retrato.
6. **O suporte vê a loja por uma sessão de suporte, não por um "entrar como o dono".** Por padrão a sessão é só leitura, dura 30 minutos, tem faixa visível na tela, exige motivo e fica auditada nos dois lados. Alterar alguma coisa exige autorização do dono, ou acesso de emergência com aviso a ele.
7. **Segurança:** segundo fator obrigatório para a equipe da plataforma, papéis dentro da equipe (dono da plataforma, suporte, financeiro) e uma auditoria em que nem a aplicação consegue apagar.

Certeza: **alta** no desenho de estados, exceções e suporte, porque é prática consolidada e as fontes concordam. **Média** em preços e limites dos planos, que dependem de decisão comercial do usuário. **Alta** nos eventos do Asaas, confirmados na documentação oficial.

## 1. O que já existe no projeto

| Peça | Onde | Observação |
|---|---|---|
| Marca de administrador | migration `000053`, tabela `administradores_da_plataforma` | Fica fora de `users`, para nenhum caminho de cadastro conseguir promover alguém |
| Criação de administrador | `src/console/administradores.rs`, comando `admin:criar` | Única porta de entrada. Bom: continua assim |
| Lista de lojas | `GET /plataforma`, `src/plataforma.rs`, `Plataforma/Lojas.tsx` | Nome, criada em, pessoas. Sem estado, plano, busca nem ações |
| Duas conexões de banco | D-10, `tenant::na_plataforma` e `tenant::em_loja` | A plataforma não lê dado de loja. Isso protege o desenho; não abrir mão |
| Módulos por loja | `models::configuracao::Modulos` (mesa, whatsapp, cardapio, impressao, pix, link, delivery, fiscal, perfis_personalizados, cozinha_por_estacao) | Hoje é só escolha do dono. Vira "dentro do que o plano permite" |
| Auditoria de loja | tabela `auditorias` (por loja, RLS) | Recebe também os registros de suporte, para o dono ver |
| Segundo fator | `src/segundo_fator.rs` (TOTP) | Já pronto. Passa a ser obrigatório para a equipe da plataforma |
| Adaptadores | `src/adapters/` (pagamentos, fiscal, whatsapp) | Falta o de cobrança da assinatura, que começa pelo falso |

## 2. Quem usa o painel

| Papel na equipe | Vê | Pode fazer | Não pode |
|---|---|---|---|
| Dono da plataforma | Tudo | Tudo, inclusive gerir a equipe e os planos | Apagar auditoria |
| Financeiro | Lojas, assinaturas, cobranças, métricas de receita | Estender teste, dar cortesia ou desconto, reativar após pagamento, registrar pagamento por fora | Entrar em loja como suporte; mudar plano em massa |
| Suporte | Lojas, retrato de uso, saúde, auditoria da loja | Abrir sessão de suporte, reenviar convite do dono, liberar funcionalidade por prazo curto | Mexer em cobrança; ver valores de assinatura |

Regras:

- A equipe da plataforma é uma tabela própria, que estende `administradores_da_plataforma` com o papel. O comando `admin:criar` continua sendo a única forma de criar o primeiro dono da plataforma; os demais são convidados por ele, com segundo fator obrigatório no primeiro acesso.
- **O administrador pode ter loja.** Com loja, ele alterna entre "Minhas lojas" e "Plataforma" pelo seletor que já existe em `/lojas`. A moldura da plataforma tem cor e título diferentes, para ninguém confundir em qual lado está agindo.
- **Sessão de plataforma mais curta** (sugestão: 8 horas sem atividade derruba) e segundo fator pedido de novo antes das ações sensíveis (cancelar loja, mudar plano, conceder acesso de emergência).

## 3. Telas do painel

Todas ficam sob `/plataforma`, com a moldura de retaguarda própria (menu lateral com os grupos abaixo).

| Tela | Conteúdo | Quem vê |
|---|---|---|
| Visão geral | Lojas por estado (teste, ativa, em atraso, suspensa); receita mensal recorrente (MRR) e variação; testes que viraram pagantes; cancelamentos do mês; lojas que pararam de vender; alertas (webhook com erro, loja sem pedido há 3 dias, impressora falhando) | Todos (o suporte não vê valores) |
| Lojas | Lista com busca por nome, dono, e-mail, cidade e CNPJ; filtros por estado, plano, cidade e saúde; colunas: loja, cidade, plano, estado da assinatura, último pedido, saúde, criada em | Todos |
| Ficha da loja | Dados (nome, endereço, dono, contato); plano e exceções; assinatura e cobranças; retrato de uso (gráfico de pedidos por dia); aparelhos e integrações (impressora, WhatsApp, Pix: só "conectado" ou "desconectado"); pessoas (nome e perfil, sem dados de cliente); histórico de ações da plataforma; botões de ação | Todos, com ações conforme o papel |
| Planos | Planos com preço, ciclo, dias de teste, funcionalidades e limites; versão de cada plano; quantas lojas em cada | Dono da plataforma |
| Cobranças | Faturas de todas as lojas: vencidas, a vencer, pagas; inadimplência por idade (1 a 7, 8 a 14, 15 a 30, mais de 30 dias); eventos do Asaas recebidos e com erro | Dono e financeiro |
| Auditoria | Toda ação da equipe: quem, quando, loja, ação, motivo, antes e depois; filtro por pessoa, loja e ação; exportação em CSV | Dono da plataforma |
| Equipe | Pessoas da plataforma, papel, segundo fator ligado, último acesso; convidar, mudar papel, desativar | Dono da plataforma |
| Comunicados | Aviso para todas as lojas ou um grupo (por plano, por estado): faixa no topo da retaguarda, com data de início e fim | Dono da plataforma |

Detalhes que fazem diferença:

- **Saúde da loja** de 0 a 100, com o motivo escrito ao lado ("sem pedido há 4 dias", "impressora com erro desde ontem"). Sugestão de pesos para começar: uso nos últimos 7 dias comparado com os 28 anteriores (40%), dias com venda na semana (25%), integrações funcionando (15%), pagamento em dia (10%) e chamados de suporte (10%). Calibrar com os cancelamentos reais depois de alguns meses.
- **O suporte resolve olhando a ficha** antes de entrar na loja: plano, exceções, estado da assinatura, integrações e último erro já respondem a maior parte dos chamados.

## 4. Ações controladas

Toda ação abaixo pede motivo (campo obrigatório), grava na auditoria da plataforma e, quando muda algo que o dono percebe, grava também na `auditorias` da loja e avisa o dono.

| Ação | Papel | Confirmação | Desfaz? | Observação |
|---|---|---|---|---|
| Estender teste grátis | Financeiro, dono | Simples | Sim | Até um limite (sugestão: 30 dias somados) |
| Conceder cortesia ou desconto | Financeiro, dono | Simples | Sim | Com data de fim; vai para o Asaas como desconto da assinatura |
| Trocar plano | Dono; financeiro a pedido da loja | Segundo fator | Sim | Reduzir plano nunca apaga dado (seção 5) |
| Liberar funcionalidade por prazo | Suporte (até 7 dias), dono (qualquer prazo) | Simples | Expira sozinha | Exceção registrada com motivo e fim |
| Suspender manualmente | Dono | Segundo fator, nome da loja digitado | Sim, reativar | Para fraude ou pedido do dono; o caso normal é automático pela cobrança |
| Reativar | Financeiro, dono | Simples | — | Pagamento confirmado já reativa sozinho; manual é para pagamento por fora |
| Registrar pagamento por fora | Financeiro, dono | Segundo fator | Sim | Pix direto ou dinheiro; fica marcado como manual |
| Abrir sessão de suporte | Suporte, dono | Motivo e número do chamado | Encerra sozinha | Seção 8 |
| Reenviar acesso ao dono | Suporte, dono | Simples | — | Manda o link de redefinição ao e-mail cadastrado. **Ninguém da plataforma define senha** |
| Trocar o dono da loja | Dono | Segundo fator e confirmação do dono atual, ou documento | Sim | Caso de venda da lanchonete ou dono sem acesso ao e-mail |
| Exportar dados da loja | Dono | Segundo fator | — | Para pedido do dono (LGPD, portabilidade). O arquivo vai para o dono, não fica com a equipe |
| Encerrar loja | Dono | Segundo fator, nome digitado | Até a eliminação | Loja fica fechada; dono exporta por 30 dias; eliminação ou anonimização em até 90 dias |
| Publicar comunicado | Dono | Prévia | Sim | |

Nenhuma ação da plataforma acontece em massa sem prévia: "esta mudança afeta 37 lojas", com a lista.

## 5. Controle de acesso a funcionalidades

### 5.1 Como resolver "esta loja pode usar X?"

A ordem abaixo é a que as fontes recomendam, adaptada aos módulos do Lancheiro:

1. **Interruptor geral da plataforma** (desliga uma funcionalidade para todos, por exemplo um provedor fora do ar).
2. **Exceção da loja** com prazo (libera ou bloqueia, ganha do plano enquanto vale).
3. **Funcionalidades do plano.**
4. **Estado da assinatura** (restrita e suspensa cortam o que a seção 6 diz).
5. **Escolha do dono** (os módulos de hoje, ligados ou desligados por ele).

Uma função só, `acesso::pode(loja, Funcionalidade)`, responde isso e é a única que handlers e telas consultam. Os nomes dos planos nunca aparecem no código.

### 5.2 Catálogo inicial

| Tipo | Itens |
|---|---|
| Funcionalidades (liga e desliga) | Os módulos atuais: mesa, WhatsApp, cardápio digital, impressão, Pix pela chave, link de pagamento, delivery, fiscal, perfis personalizados, cozinha por estação. Mais: relatórios de tendência, CMV e margem, estoque com ficha técnica, contas a pagar e receber, várias lojas por dono |
| Limites (números) | Pessoas com acesso; aparelhos de PDV; impressoras; pedidos do cardápio e do WhatsApp por mês; lojas por dono |

### 5.3 Regras

- **Limite é conferido no servidor**, na ação que o ultrapassa (convidar a 6ª pessoa, parear o 4º aparelho), e não só na tela. Aviso aos 80%.
- **Funcionalidade fora do plano aparece com o motivo**, não some: "Disponível no plano Completo", com o botão para o dono pedir a troca. Some só o que a loja nunca usou e o plano não tem, para o menu não ficar cheio de cadeados.
- **Reduzir o plano nunca apaga dado.** O que passou do limite fica só leitura (por exemplo, a 6ª pessoa continua cadastrada, mas sem entrar). A tela diz o que ficou parado e por quê.
- **Plano tem versão.** Mudar o preço ou o conteúdo de um plano cria a versão nova para lojas novas; as antigas ficam na versão delas até migrar, com aviso.
- **Contador de pedidos por mês** fica na tabela de uso (seção 7), incrementado na criação da venda. Não conta varrendo vendas a cada pedido.
- **Pedido do cardápio acima do limite nunca é recusado na cara do cliente final.** A loja recebe o pedido, o dono recebe o aviso e a cobrança do excedente (ou a troca de plano) é decidida depois. Perder pedido de cliente seria o pior castigo possível para a lanchonete e para a imagem do Lancheiro.

### 5.4 Referência de mercado para os planos

| Concorrente | Como cobra | Fonte |
|---|---|---|
| Anota AI (grupo iFood) | Plano único desde set/2026: R$ 99,99 até 150 pedidos, R$ 199,99 até 250, R$ 299,99 acima; anual 12 × R$ 99,99 | Blog oficial [P-01] |
| Goomer | Grátis até 30 pedidos por mês, depois R$ 1,39 por pedido; pagos de R$ 59,94 a R$ 299,90 | [P-02] |
| Saipos | A partir de R$ 240,79 por mês, por orçamento; suporte 24 h em todo plano | Site oficial [P-03] |
| Cardápio Web | De R$ 169,99 a R$ 624,93 por mês, sem plano grátis | [P-02] |

Leitura: o mercado cobra por **volume de pedidos** (Anota AI, Goomer) ou por **pacote de funcionalidades** (Saipos, Cardápio Web). O Lancheiro tem PDV, cozinha, mesa e estoque, então compete mais com Saipos que com Anota AI. Uma proposta para o usuário decidir:

| Plano (nome a decidir) | Para quem | O que libera | Preço de referência |
|---|---|---|---|
| Balcão | Lanchonete pequena, só balcão | PDV, caixa, cozinha, impressão, cardápio digital com até 300 pedidos por mês, 3 pessoas, 1 PDV | R$ 99 a R$ 129 |
| Delivery | Quem vende por entrega e WhatsApp | Balcão mais delivery, WhatsApp, Pix pela chave, 1.000 pedidos, 6 pessoas, 2 PDVs | R$ 179 a R$ 199 |
| Completo | Hamburgueria com salão | Tudo, inclusive mesa, estoque com ficha técnica, CMV, tendências, várias lojas; limites altos | R$ 249 a R$ 299 |

Teste grátis de 14 dias no plano Completo, sem cartão. No fim do teste, o dono escolhe o plano; sem escolha, a loja passa a restrita (seção 6).

## 6. Assinatura e relação de pagamento

### 6.1 Estados

| Estado | Entra quando | A loja pode | Sai quando |
|---|---|---|---|
| Teste | Loja criada | Tudo do plano de teste; faixa "Teste grátis: faltam N dias" | Escolhe plano e paga a 1ª (ativa); teste acaba (restrita) |
| Ativa | Pagamento confirmado | Tudo do plano | Cobrança vence sem pagamento (em atraso) |
| Em atraso | Vencimento sem pagamento (`PAYMENT_OVERDUE`) | Tudo, com faixa que não se fecha: "Mensalidade vencida em 05/01. Pague para não ter a retaguarda limitada em 7 dias" | Paga (ativa); tolerância acaba (restrita) |
| Restrita | Fim da tolerância (sugestão: 7 dias) | **PDV, cozinha, mesa e cardápio continuam vendendo.** Retaguarda só leitura: vê relatórios, exporta, mas não cadastra nem muda configuração | Paga (ativa); mais 7 dias (suspensa) |
| Suspensa | 14 dias de atraso, aplicada às 4 h da manhã no fuso da loja | Só a tela de pagamento e a exportação de dados; cardápio público mostra "Loja indisponível no momento" | Paga (ativa na hora); 60 dias (cancelada) |
| Cancelada | Dono cancela ou 60 dias suspensa | Exportar dados por 30 dias | Volta a assinar (ativa); 90 dias (encerrada) |
| Encerrada | Prazo de guarda acabou | Nada; dados eliminados ou anonimizados, salvo os que a lei manda guardar (fiscal) | — |

Regras:

- **Nada se apaga por atraso.** Só o encerramento, com aviso, apaga.
- **Suspensão na troca do dia**, nunca no meio do expediente. Pagamento confirmado reativa na hora, a qualquer momento.
- **Avisos** pelo e-mail e WhatsApp do dono: 3 dias antes do vencimento, no dia, 1, 3 e 7 dias depois, e 72 horas antes da suspensão. A régua de aviso do próprio Asaas cobre parte disso; o Lancheiro avisa o que muda no sistema.
- **Tolerância maior por exceção**, registrada com motivo e autor (por exemplo, rede com pagamento por boleto mensal).
- **Nova tentativa de cobrança não reinicia a contagem** da tolerância.
- **Os prazos (7, 14, 60, 30, 90 dias) ficam numa configuração da plataforma**, não espalhados no código. A tela de configuração mostra a régua inteira.

### 6.2 Asaas: o que dispara cada mudança

Confirmado na documentação oficial [A-01, A-02, A-03]:

| Evento do Asaas | Efeito no Lancheiro |
|---|---|
| `PAYMENT_CREATED` (com `subscription`) | Registra a cobrança do mês na loja |
| `PAYMENT_CONFIRMED` / `PAYMENT_RECEIVED` | Cobrança paga; loja ativa. Os dois chegam no cartão: tratar uma vez só |
| `PAYMENT_OVERDUE` | Loja em atraso; começa a contar a tolerância |
| `PAYMENT_UPDATED`, `PAYMENT_DELETED`, `PAYMENT_RESTORED` | Atualiza a cobrança |
| `PAYMENT_REFUNDED` e estornos | Volta para em atraso, se era a cobrança do mês vigente |
| `SUBSCRIPTION_CREATED`, `SUBSCRIPTION_UPDATED` | Confere plano e valor |
| `SUBSCRIPTION_INACTIVATED`, `SUBSCRIPTION_DELETED` | Assinatura parou de gerar cobranças: loja cancelada ao fim do período pago |

Como tratar:

- **Autenticação:** cabeçalho `asaas-access-token` com o token cadastrado no webhook (32 caracteres ou mais), conferido em tempo constante.
- **Repetição:** a entrega é "pelo menos uma vez". Guardar o `id` de cada evento numa tabela com chave única; evento repetido responde 200 e não faz nada.
- **Ordem:** não é garantida (`PAYMENT_CONFIRMED` pode chegar antes de `PAYMENT_CREATED`). O estado da loja é calculado a partir das cobranças guardadas, não do último evento.
- **Antes de mudar o estado da loja, consultar a cobrança na API** (`GET /v3/payments/{id}`). Webhook forjado não reativa ninguém.
- **Campo novo no evento não pode quebrar o tratamento:** se o tratamento falhar, o Asaas pausa a fila inteira.
- **Conciliação diária:** um trabalho agendado compara as assinaturas ativas com o Asaas e corrige divergências, para o caso de um webhook perdido.
- **O dinheiro da mensalidade é do dono do Lancheiro.** Chave da API no `.env` do servidor, nunca em tabela de loja. O cartão é digitado na página do Asaas; o Lancheiro nunca vê o número.

### 6.3 Tabelas novas (só papel de plataforma)

| Tabela | Conteúdo |
|---|---|
| `planos` | nome, preço em centavos, ciclo, dias de teste, versão, ativo |
| `funcionalidades_do_plano` | plano, chave da funcionalidade, limite (nulo = liga e desliga) |
| `assinaturas` | loja, plano e versão, estado, início, fim do teste, próximo vencimento, fim da tolerância, id no Asaas |
| `cobrancas_da_assinatura` | assinatura, id no Asaas, valor, vencimento, pago em, forma, estado |
| `eventos_de_cobranca` | id do evento (único), tipo, corpo recebido, processado em, erro |
| `excecoes_da_loja` | loja, chave, valor (liga, desliga ou limite), motivo, autor, válida até |
| `auditoria_da_plataforma` | quem, papel, ação, loja, motivo, antes, depois, quando. **Só INSERT e SELECT** para o papel da aplicação |
| `uso_das_lojas` | retrato por loja e dia (seção 7) |
| `equipe_da_plataforma` | pessoa, papel, convidada por, ativa |
| `comunicados` | texto, público, início, fim |

O estado da assinatura que a loja precisa saber (para mostrar a faixa e restringir) chega a ela por uma tabela pequena que o papel de loja pode ler só na própria linha: `situacao_da_loja` (estado, fim da tolerância, funcionalidades resolvidas). É a única ponte da plataforma para a loja, e é só leitura do lado da loja.

## 7. Visão das lanchonetes sem quebrar o isolamento

O papel de plataforma não lê vendas, clientes nem produtos (D-10). O painel precisa de números de uso. Solução:

- **Trabalho agendado a cada hora** (e um fechamento às 4 h para o dia anterior): para cada loja, entra pelo `em_loja`, calcula só números e grava em `uso_das_lojas` pelo `na_plataforma`.
- **O que entra no retrato:** data, pedidos do dia por canal (balcão, cardápio, WhatsApp, mesa), último pedido em, pessoas que entraram, aparelhos ativos, impressões com erro, WhatsApp conectado, Pix configurado, fiscal configurado, pedidos do mês (para o limite).
- **O que não entra:** nome, telefone ou endereço de cliente, itens vendidos, preços, conteúdo de mensagem.
- **Faturamento da loja:** decisão do usuário. Há duas saídas:
  - (a) Não guardar. Mais simples para a LGPD e para a confiança do lojista.
  - (b) Guardar em faixa, por exemplo "até R$ 10 mil por mês". Isso ajuda a vender o plano certo.

  Recomendação: (a) no começo.

Com o retrato, a visão geral mostra as **métricas da plataforma**:

| Métrica | Como calcula | Olhar |
|---|---|---|
| Receita mensal recorrente (MRR) | Soma das assinaturas ativas e em atraso, com o movimento: novas + aumentos + reativações − reduções − cancelamentos | Semanal |
| Testes que viram pagantes | Pagas ÷ testes **já terminados** no período (teste em andamento não conta) | Semanal |
| Ativação | Lojas que fizeram o 1º pedido real em até 7 dias ÷ lojas criadas | Semanal |
| Cancelamento | Lojas e MRR perdidos no mês ÷ do início do mês | Mensal |
| Inadimplência | Lojas em atraso, restritas e suspensas, e o valor parado | Diário |
| Lojas paradas | Ativas sem pedido há 3 dias ou mais | Diário |

Referências das fontes, só para ter ordem de grandeza: ativação de 30% a 50%, teste para pago de 15% a 25% e cancelamento mensal saudável abaixo de 4% [M-01, M-02].

## 8. Suporte auditado (H94)

Desenho recomendado, a partir das práticas das fontes [S-01 a S-05]:

- **Sessão de suporte, não "entrar como o dono".** O atendente continua sendo ele mesmo. A sessão ganha um contexto `suporte { loja, papel: leitura | escrita, motivo, chamado, até }`. Tudo o que ele fizer fica registrado em nome dele, marcado como suporte, nunca em nome do dono.
- **Só leitura por padrão.** Um middleware recusa qualquer requisição que não seja GET enquanto a sessão for de leitura, com 403 e mensagem clara na tela. A garantia fica no servidor, não em esconder botão. Um teste percorre a lista de rotas e confere que toda rota de escrita é recusada no modo leitura.
- **Escrita só com autorização do dono:** o dono liga "Permitir que o suporte altere minha loja por 1 hora" na tela de Configurações, ou aprova o pedido que o suporte mandou. A aprovação fica registrada com o nome de quem aprovou.
- **Acesso de emergência** (dono sem acesso, loja parada no pico): o suporte pede com motivo, o dono da plataforma confirma com segundo fator, o dono da loja recebe aviso na hora (e-mail e WhatsApp) e a sessão dura no máximo 30 minutos.
- **30 minutos, sem renovar:** passou disso, abre outra sessão, com outro registro.
- **Faixa visível** em toda tela durante a sessão: "Suporte do Lancheiro na loja X, só leitura, termina às 14:32", com o botão "Encerrar".
- **Mesmo na escrita, algumas ações ficam bloqueadas:** senha e e-mail de qualquer pessoa, chave Pix e credenciais, dados fiscais, exportação de clientes, apagar dados, trocar o dono.
- **Auditoria nos dois lados:** a da plataforma registra quem abriu, quando, motivo, chamado e cada tela vista. A `auditorias` da loja recebe "Suporte do Lancheiro acessou (motivo)", e o dono vê isso no histórico da loja.
- **Dado de cliente final mascarado** na sessão de leitura (telefone como `(51) 9••••-••12`), salvo autorização do dono.

## 9. Segurança da plataforma

- Segundo fator obrigatório para toda a equipe da plataforma; sem ele, o `/plataforma` não abre.
- O primeiro dono da plataforma só nasce pelo `admin:criar` (já é assim). Ninguém vira administrador por tela de loja.
- Papel da aplicação com só `INSERT` e `SELECT` na `auditoria_da_plataforma`: nem um erro no código consegue editar ou apagar o histórico.
- Limite de tentativas nas rotas da plataforma, e aviso ao dono da plataforma quando alguém da equipe entra de um aparelho novo.
- Pessoa desativada na equipe perde a sessão na hora.
- Nenhuma tela da plataforma mostra segredo inteiro (chave de API, token, credencial de loja).

## 10. LGPD

- **Papéis:** para os dados que a lanchonete guarda (clientes, pedidos, endereços), a loja é a controladora e o Lancheiro é o operador. Para os dados da conta do lojista, da cobrança e do uso do sistema, o Lancheiro é o controlador [L-01].
- **Acesso mínimo e registrado:** só quem precisa, pelo tempo do chamado, com registro de cada acesso. Isso é o que a seção 8 implementa [L-01, L-02].
- **Contrato:** os termos de uso e um anexo de tratamento de dados (DPA) dizem que o suporte pode acessar a conta para atender chamados, nas condições da seção 8, e o que acontece no cancelamento (30 dias para exportar; eliminação ou anonimização em até 90 dias). O texto final é revisão do advogado ou do contador; entra como pendência do usuário.
- **Dados fiscais** ficam pelo prazo que a lei exige, mesmo depois do encerramento (Parte 4 da pesquisa fiscal).

## 11. Como fica no código

- **Rotas:** grupo `/plataforma` com o middleware `exigir_plataforma`. Ele confere se a pessoa está na equipe, se o segundo fator está ligado e qual é o papel; a permissão é por ação, como já é na loja.
- **Handlers por recurso** (padrão do projeto):
  - `lojas_da_plataforma` (index, show);
  - `planos` (index, create, store, edit, update);
  - `assinaturas_da_loja` (update: trocar plano);
  - `extensoes_de_teste` (store);
  - `excecoes_da_loja` (store, destroy);
  - `suspensoes_da_loja` (store, destroy);
  - `pagamentos_por_fora` (store);
  - `sessoes_de_suporte` (store, destroy);
  - `cobrancas_da_plataforma` (index);
  - `auditoria_da_plataforma` (index);
  - `equipe_da_plataforma` (index, store, update);
  - `comunicados` (index, store, destroy);
  - `webhooks_do_asaas` (store, fora do grupo, sem sessão).
- **Domínio:**
  - `src/plataforma.rs` cresce ou vira pasta `src/plataforma/` com `assinatura.rs` (estados e transições, funções puras com teste de unidade), `funcionalidades.rs` (resolução da seção 5.1) e `uso.rs` (retrato);
  - `acesso::pode` passa a consultar a resolução.
- **Adaptador de cobrança** em `src/adapters/cobranca.rs`: trait `ProvedorDeCobranca` (criar cliente, criar assinatura, trocar plano, cancelar, consultar cobrança, conferir webhook), implementação falsa primeiro e Asaas depois (PU-004).
- **Trabalhos agendados:**
  - retrato de uso (de hora em hora e às 4 h);
  - transições por tempo (fim de teste, de tolerância, suspensão, às 4 h no fuso da loja);
  - conciliação com o Asaas (diária);
  - avisos de vencimento.
- **Testes:**
  - integração para cada ação, com auditoria conferida;
  - unidade para a máquina de estados e para a resolução de funcionalidades;
  - teste que percorre todas as rotas de escrita no modo suporte de leitura;
  - teste de isolamento: a plataforma continua sem conseguir ler vendas;
  - e2e do fluxo teste → atraso → restrita → paga → ativa com o provedor falso.

## 12. Plano de histórias proposto

| Ordem | História | Depende de |
|---|---|---|
| 1 | Equipe da plataforma com papéis, segundo fator obrigatório e moldura própria do painel | — |
| 2 | Lista e ficha da loja com busca, filtros e retrato de uso (trabalho agendado) | 1 |
| 3 | Planos com funcionalidades e limites, resolução `acesso::pode`, exceções por loja (H91) | 1 |
| 4 | Assinatura com teste grátis e provedor de cobrança falso (H92) | 3 |
| 5 | Estados de atraso, restrita, suspensa e reativação, com faixas e trabalho das 4 h (H93) | 4 |
| 6 | Sessão de suporte só leitura, autorização do dono e emergência, auditada nos dois lados (H94) | 1, 2 |
| 7 | Ações controladas restantes (cortesia, pagamento por fora, trocar dono, exportar, encerrar) | 4, 5 |
| 8 | Visão geral com métricas e saúde da loja | 2, 4 |
| 9 | Comunicados | 1 |
| 10 | Asaas de verdade: sandbox, webhook, conciliação | 4, 5, PU-004 |

As histórias 1 a 9 não dependem de conta nenhuma: rodam com o provedor falso. Só a 10 espera a PU-004.

## 13. Decisões para o usuário

1. Planos: nomes, preços, o que cada um libera e se cobra por volume de pedidos (como Anota AI e Goomer) ou por pacote (como Saipos). A proposta da seção 5.4 é o ponto de partida.
2. Teste grátis: 14 dias, sem cartão, no plano Completo?
3. Régua da inadimplência: 7 dias até restrita, 14 até suspensa, 60 até cancelada? Na suspensa, o cardápio público fica fora do ar?
4. Faturamento da loja no painel: não guardar (recomendado) ou guardar em faixa?
5. Suporte com escrita: exige sempre a autorização do dono, ou o dono da plataforma também pode autorizar em emergência (com aviso ao dono)?
6. Revenda ou parceiro (alguém que vende o Lancheiro na cidade dele e cuida das lojas): entra agora ou depois? Se entrar, vira um quarto papel na equipe, que só vê as lojas dele.
7. Termos de uso e anexo de tratamento de dados: quem revisa?

## Fontes

Acesso em 2026-12-10.

- [P-01] Anota AI, Preços e planos: https://anota.ai/blog/precos-e-planos/ e comparativos https://pedizap.com.br/blog/pedizap-vs-anota-ai, https://saipedido.com.br/alternativa-ao-anota-ai **[Fato]** para a tabela de set/2026
- [P-02] Nação Digital, Cardápio digital e Sistema para restaurante (Goomer, Cardápio Web): https://nacao.digital/blog/cardapio-digital/, https://nacao.digital/blog/sistema-para-restaurante/; Movenda sobre Goomer: https://movenda.com.br/blog/goomer-e-bom-alternativas/ **[Relato]**
- [P-03] Saipos, Planos e preços: https://saipos.com/planos-e-precos **[Fato]**
- [A-01] Asaas, Eventos para cobranças: https://docs.asaas.com/docs/webhook-para-cobrancas **[Fato]**
- [A-02] Asaas, Eventos para assinaturas: https://docs.asaas.com/docs/eventos-para-assinaturas e https://docs.asaas.com/changelog/eventos-para-assinaturas **[Fato]**
- [A-03] Asaas, Criar novo webhook pela API: https://docs.asaas.com/docs/criar-novo-webhook-pela-api **[Fato]**; boas práticas de ordem e repetição: https://hookdeck.com/webhooks/platforms/guide-to-asaas-webhooks-features-and-best-practices **[Relato]**
- [E-01] Funcionalidades, limites e exceções: https://appmaster.io/blog/entitlements-model-plans-limits-flags, https://www.infodivelabs.com/blog/saas-pricing-monetization, https://dev.to/muhammadalimughal/feature-flags-for-multi-tenant-saas-tenant-rollouts-24c9, https://featureflip.io/use-cases/entitlements/ **[Relato]**
- [D-01] Inadimplência e tolerância: https://swipeagain.com/blogs/resources/subscription-grace-periods, https://fungies.io/saas-dunning-management-failed-payment-recovery-2026/, https://dodopayments.com/blogs/saas-billing-best-practices **[Relato]**
- [S-01] Pigment, Impersonation done right: https://engineering.pigment.com/2026/04/08/safe-user-impersonation/ **[Relato]**, caso real descrito pela própria empresa
- [S-02] Ory, Identity-level impersonation: https://www.ory.com/blog/identity-level-impersonation **[Relato]**
- [S-03] AppMaster, Secure admin impersonation: https://appmaster.io/blog/secure-admin-impersonation-controls-audit-scope **[Relato]**
- [S-04] Agnite Studio, Support admin access in SaaS: https://agnitestudio.com/blog/support-admin-tenant-access-saas/ **[Relato]**
- [S-05] Devora, What is user impersonation: https://devora.sh/blog/what-is-user-impersonation/ **[Relato]**
- [M-01] Metabase, B2B SaaS product metrics: https://www.metabase.com/blog/product-metrics **[Relato]**
- [M-02] Taskade, SaaS metrics dashboard: https://www.taskade.com/blog/saas-metrics-dashboard-templates; Tech Green Hub, health score: https://techgreenhub.com/saas-customer-success-metrics/ **[Relato]**
- [L-01] DPOnet, SaaS B2B controlador e operador: https://dponet.com.br/blog/lgpd-e-desenvolvedores-de-software-saas-b2b-quando-sua-empresa-e-controladora-e-quando-e-operadora-dos-dados-do-cliente/ **[Relato]**
- [L-02] Woomax, Contrato de operador de dados (exemplo real): https://woomax.com.br/contrato-operador **[Relato]**

### Não confirmado e onde perguntar

- **Asaas:** o preço do Pix Automático e o estorno de cartão (`PAYMENT_REFUNDED` e eventos de chargeback) em assinatura. Confirmar no sandbox.
- **Planos dos concorrentes:** os limites de pessoas e aparelhos de Saipos e Cardápio Web não estão públicos.
- **Texto do DPA e dos termos:** precisa de revisão jurídica.
