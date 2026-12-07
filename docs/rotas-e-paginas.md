# Rotas e páginas — Sistema Lancheiro

Referente ao PRD v1.0 · Arquitetura 2026-12-07

O que liga backend e frontend: cada rota entrega uma página Inertia e props tipadas ou executa uma ação validada no Rust.

## Convenções

| Assunto | Decisão |
|---|---|
| Datas e fuso | UTC no banco; exibição no fuso da loja; timestamp ISO nos logs |
| Valores monetários | inteiro em centavos no banco e `Decimal` para cálculo fiscal quando necessário; BRL na interface |
| Paginação | `page`, `per_page`, `total`, `last_page`, itens serializados; padrão 25 itens |
| Erros de validação | Inertia recebe `errors` por campo e mantém somente a entrada segura |
| Mensagens de ação | flash `success`, `warning` ou `error`; sem detalhe interno |
| Dados compartilhados | usuário autenticado, lojas vinculadas, tenant ativo e permissões úteis |
| Nomes de páginas | PascalCase por área: `PDV/Index`, `Produtos/Index` |
| Sem autenticação | redirect para login para navegador; 401 para consumidor JSON |
| Sem permissão | 403, sem confirmação do recurso; dados da outra loja chegam como não encontrado ou proibido |

## Fase 0 — Base operacional e segurança

Objetivo da fase: subir arquitetura mínima operável com autenticação, contexto de loja, isolamento, cache, filas e trilha de teste.

### Rotas de página da fase 0

| Método e caminho | Handler | Página | Props tipadas mínimas | Perfis | Requisitos |
|---|---|---|---|---|---|
| GET `/` | dashboard::index | Dashboard/Index | tenant, usuario, caixa_aberto, alertas_iniciais | P-01, P-02, P-03 | RF-09, RN-01 |
| GET `/login` | auth::login_form | Auth/Login | tenant_candidates | público | RNF-12 |
| GET `/caixa` | caixa::index | Caixa/Index | caixa_atual, movimentos_recentes, permissoes | P-01, P-02, P-03 atribuído | RF-09 |

### Rotas de ação da fase 0

| Método e caminho | Handler | Entrada validada | Sucesso | Erro esperado | Requisitos |
|---|---|---|---|---|---|
| POST `/login` | auth::login | email, senha, loja opcional | sessão criada | 429, credencial inválida | RNF-12 |
| POST `/logout` | auth::logout | sessão ativa | sessão encerrada | sessão inválida | RNF-12 |
| POST `/lojas/{loja}/trocar` | lojas::switch | loja vinculada | contexto trocado | loja sem vínculo | RN-01 |
| POST `/caixa/abrir` | caixa::open | valor_inicial | caixa aberto | caixa já aberto | RF-09 |
| POST `/caixa/movimentos` | caixa::movement | tipo, valor, motivo | movimento auditado | caixa fechado, motivo ausente | RF-09 |
| POST `/caixa/fechar` | caixa::close | conferencia por forma | fechamento registrado | diferença sem justificativa | RF-09, RNF-08 |
| POST `/pix/webhook/{loja}` | pix::webhook | assinatura, payload, id_externo | idempotência registrada | assinatura inválida, replay | RF-11 |

## Fase 1 — Cadastro e catálogo base

Objetivo da fase: permitir operação inicial com produtos, clientes e listagens essenciais para abrir venda.

### Rotas de página da fase 1

| Método e caminho | Handler | Página | Props tipadas mínimas | Perfis | Requisitos |
|---|---|---|---|---|---|
| GET `/produtos` | produtos::index | Produtos/Index | produtos, categorias, paginacao | P-01, P-02, P-03 leitura | RF-03, RF-04 |
| GET `/produtos/novo` | produtos::create | Produtos/Create | categorias, adicionais, combos | P-01, P-02 | RF-03, RF-04 |
| GET `/produtos/{produto}/editar` | produtos::edit | Produtos/Edit | produto, categorias, opcoes | P-01, P-02 | RF-03, RF-04 |
| GET `/clientes` | clientes::index | Clientes/Index | clientes, paginacao | P-01, P-02, P-03 próprio | RF-25 |
| GET `/clientes/novo` | clientes::create | Clientes/Create | enderecos, preferencias | P-01, P-02, P-03 | RF-25 |

### Rotas de ação da fase 1

| Método e caminho | Handler | Entrada validada | Sucesso | Erro esperado | Requisitos |
|---|---|---|---|---|---|
| POST `/produtos` | produtos::store | nome, preco, categoria, opcoes | produto criado | validacao, composicao inválida | RF-03, RF-04 |
| POST `/clientes` | clientes::store | nome, telefone, cpf_cnpj opcional, enderecos | cliente criado | duplicidade, dado inválido | RF-25 |
| POST `/estoque/ajustes` | estoque::adjust | produto, quantidade, motivo | ajuste auditado | saldo inválido, sem permissão | RF-13 |

## API JSON para consumidores externos

Não existe API JSON própria no núcleo do MVP. Inertia atende o frontend.

Exceções futuras:
- Webhook Pix será endpoint HTTP externo assinado, mas não será contrato público para browser/app;
- consumidor fiscal usa SDK/HTTP no adaptador interno;
- iFood e apps futuros ficam fora do MVP e precisam OpenAPI própria quando forem aprovados.

## Histórico

| Data | Rota ou página | Mudança | História |
|---|---|---|---|
| 2026-12-07 | Documento inicial | Arquitetura do MVP registrada | antes da fase 0 |
| 2026-12-07 | Recorte por fase 0 e fase 1 | Documento refeito para Gate 4 com foco em props tipadas e ações mínimas | Etapa A |
