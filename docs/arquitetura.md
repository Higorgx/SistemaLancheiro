# Arquitetura — Sistema Lancheiro
 
Referente ao PRD v1.3 · Versão 0.4 (rascunho) · Data: 2026-12-07 (0.4: Pix pela chave, seção 11.2.1 e D-23; 0.3: serviço de WhatsApp por QR Code, seção 11.4 e D-17)
 
Decisões D-01 a D-04 e D-06 a D-09 aprovadas em 2026-12-07. D-05 permanece [A] para fechamento após a Fase 0.
 
## 1. Visão geral
 
Aplicação full-stack única em Laravel Rust. React entrega as telas por Inertia, o backend contém handlers, serviços, modelos e regras de negócio. PostgreSQL guarda dados relacionais e a fila persistente absorve trabalho confiável. Integrações fiscais, de pagamento e de assinatura ficam atrás de interfaces substituíveis.
 
```mermaid
flowchart LR
  Browser[Celular, tablet ou computador] --> Inertia[Laravel Rust + Inertia]
  Print[Impressora térmica] <-->|LAN ou agente local| PrintBridge[Componente local]
  Inertia --> PG[(PostgreSQL)]
  Inertia --> Queue[Fila persistente]
  Queue --> Inertia
  Inertia --> Fiscal[Adaptador fiscal]
  Inertia --> Pix[Adaptador Pix/link]
  Inertia --> Reverb[Reverb gerenciado ou local]
  Inertia --> Storage[Armazenamento privado]
```
 
## 2. Decisões
 
### D-01 [D] PostgreSQL como banco principal

Decisão: PostgreSQL 18 como banco de produção e desenvolvimento controlado.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: o domínio exige transações para caixa, estoque, venda e efeitos fiscais; chaves estrangeiras e restrições protegem integridade. PostgreSQL oferece RLS, transações robustas e serviço gerenciado no Brasil ou no provedor escolhido.

Alternativas descartadas:
- SQLite: adequado a testes locais, não recomendado como banco compartilhado da aplicação SaaS.
- MariaDB/MySQL: não há vantagem suficiente para o MVP que compense retrabalho e incompatibilidade de recursos.
- Banco NoSQL: o modelo é altamente relacional e precisa de transações ACID.

Requisitos atendidos: RNF-02, RNF-11, RF-09, RF-10, RF-12, RF-13, RF-24.

### D-02 [D] Isolamento por tenant em duas barreiras

Decisão: cada entidade de negócio terá `tenant_id`; toda consulta passará por um ponto único de aplicação e PostgreSQL aplicará RLS como segunda barreira.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: o ponto Rust evita vazamentos por esquecimento, mas RLS impede leitura ou escrita mesmo quando uma consulta futura contorna o repositório central.

Alternativas descartadas:
- Apenas filtro em cada query: custo inicial menor, porém frágil e incompatível com RNF-02.
- Banco ou schema por loja: isolamento forte, custo operacional e migração elevados para centenas de lojas.
- RLS apenas: protege o banco, mas não garante mensagens úteis nem centraliza autorização e contexto da aplicação.

Requisitos atendidos: RN-01, RNF-02, RNF-03.

### D-03 [D] Sessão web, autorização no backend e rotas JSON técnicas

Decisão: usar o mecanismo web padrão do Laravel Rust, com sessão, cookies, CSRF e extratores autenticados. Além das páginas Inertia, existem rotas JSON técnicas para sincronização do PDV, agente de impressão e webhooks.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: a operação sem internet exige eventos guardados no aparelho e reconciliados pelo servidor, o que não cabe em navegação Inertia.

Alternativas descartadas:
- JWT no navegador: escopo maior e menor integração com o padrão web.
- Ocultação de botão como única proteção: insuficiente diante de chamadas diretas.
- Inertia como única entrada: não atende sincronização em lote nem o agente de impressão.

Requisitos atendidos: RF-19, RF-23, RN-01, RN-03, RNF-03, RNF-12, RNF-13.

### D-04 [D] Fila persistente em banco de dados

Decisão: usar fila em banco de dados do PostgreSQL para o MVP, sem Redis.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: uma única tecnologia relacional reduz componentes de operação e oferece persistência, retry, failed jobs e reconciliação sem outro broker. Redis só será adotado se carga ou latência medida no piloto demonstrar que o banco não atende.

Alternativas descartadas:
- Redis desde o início: custo e operação adicionais sem justificativa concreta.
- `task::background`: não garante retry nem sobrevivência a reinício.
- Calls síncronas: podem bloquear requisições e perder trabalho confiável.

Requisitos atendidos: RF-11, RF-14, RF-23, RNF-06, RNF-13.

### D-06 [D] Adaptadores substituíveis

Decisão: interfaces Rust internas separam o domínio de fiscal, pagamento/link, assinatura, e-mail e impressão.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: os provedores ainda são hipóteses e podem mudar sem atingir caixa, estoque ou venda.

Alternativas descartadas:
- SDK de provedor acoplado aos serviços: troca cara e testes dependentes da rede.
- Implementação direta em cada handler: duplicação e ausência de configuração central.

Requisitos atendidos: RF-11, RF-14, RF-22, R-02.

### D-07 [D] PDV local-first, limitado à estação de caixa

Decisão: o PDV funciona sem internet somente na estação de caixa já autenticada e com caixa aberto. Garçom no celular, cardápio digital, retaguarda e administração exigem conexão.

Sem internet ficam bloqueados: desconto acima do limite, cancelamento, estorno e reabertura. O limite inicial é 12 horas ou 500 eventos pendentes por aparelho, como hipótese a rever no piloto.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: é o que torna viável o RF-23 com Inertia e garante a resposta em menos de 200 ms (RNF-07), sem transformar o sistema inteiro em aplicação offline.

Alternativas descartadas:
- Offline em todas as telas: custo alto e conflitos difíceis para um único desenvolvedor.
- Sem offline: contraria o RF-23 e para a loja quando a internet cai.
- Servidor local em cada loja: instalação e suporte por loja, incompatível com SaaS self-service.

Requisitos atendidos: RF-23, RNF-07, RNF-13.

### D-08 [D] Impressão por agente local

Decisão: um agente local instalado no computador do caixa recebe documentos e imprime em ESC/POS por USB ou rede.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: é a única alternativa que cobre USB e rede, qualquer navegador e impressão sem internet.

Alternativas descartadas: WebUSB/WebSerial e impressora de rede sem agente.

Requisitos atendidos: RF-06, RF-07, RF-08, RF-18, RNF-06.

### D-09 [D] Identificadores gerados no aparelho

Decisão: entidades que podem nascer sem internet usam UUID ordenável por tempo, como UUIDv7 ou ULID. Rotas públicas usam identificador não sequencial da loja. `tenant_id` permanece BIGINT.

Aprovador: usuário.
Data: 2026-12-07.

Motivo: numeração sequencial do banco colide entre aparelhos sem conexão e expõe volume em rotas públicas.

Requisitos atendidos: RF-15, RF-23, RNF-02.
 
## 3. Laravel Rust
 
- Versão do framework: Laravel for Rust 0.2.0, confirmada no projeto de prova (`laravel-rust-prova/`) em 2026-12-07. No sistema real fica fixada como `laravel-rust = "=0.2.0"`.
- Documentação: a que vem empacotada no crate `laravel-rust` da versão instalada (pasta `docs/` do crate) e https://laravel.com/rust/docs.
- Versão Rust/local: rustc 1.100.1 (mínimo do framework: 1.99).
- Laravel CLI: 0.5.2.
- PostgreSQL: 18 (prova em 18.6; ambiente desta máquina em 18.7, ver D-11 em `docs/decisoes.md`).
- Projeto real: criado na raiz do repositório na Fase 0, com `laravel new --rust` em pasta temporária e cópia para a raiz.
 
O projeto deve seguir o modelo padrão confirmado pela matriz:
- Inertia com React, TypeScript, Vite e Tailwind.
- Rotas web com sessão e handlers assíncronos.
- Structs de validação tipadas.
- Models, migrations, filas e testes pelo framework.
- Tipos TypeScript das props escritos manualmente até haver geração automática confirmada.
 
O framework está em beta. A versão fica fixada em `Cargo.toml`, o `Cargo.lock` é versionado e atualização é história própria com regressão completa.
 
## 4. Frontend
 
Inertia entrega páginas React no mesmo repositório.
 
Estrutura esperada:
 
```text
resources/js/
  pages/
  layouts/
  components/
  hooks/
  types/
  app.tsx
```
 
Convenções:
- Estado de carregamento, vazio, erro e sucesso em toda operação crítica.
- Validação rápida na tela, mas validação e autorização autoritativas no backend.
- Props tipadas em `resources/js/types/`, espelhando structs Rust.
- Nenhuma regra de negócio sensível no React.
- Botões por permissões recebidas são conveniência; cada ação exige autorização no servidor.
- O mesmo commit altera handler, struct Rust, props TypeScript e teste da página.
 
Teste obrigatório:
- Verificação TypeScript e build Vite sem erro.
- Teste de integração Inertia por rota crítica.
- Fluxo ponta a ponta em celular, tablet e computador para perfis principais.
 
### PWA

Configuração aprovada, provada em `laravel-rust-prova/` (evidência e saída bruta em `docs/provas/service-worker.md`). O sistema real reescreve esta configuração; não copia código da prova.

Geração (`vite-plugin-pwa`, Workbox):
- `injectRegister: false` e `registerType: 'prompt'`: o registro é feito pelo código da aplicação.
- `outDir: 'public'`: o build gera `public/sw.js`, servido em `/sw.js` pelo servidor de arquivos estáticos do framework, com escopo `/`. Nenhuma rota Rust nem cópia manual é necessária.
- `inlineWorkboxRuntime: true`: um arquivo só, sem `workbox-*.js` solto.
- `globPatterns` cobre `build/assets/**/*.{js,css,svg,webp,woff2}` e o ícone; `modifyURLPrefix` deixa as URLs absolutas. O manifesto web gerado em `public/build/` recebe o caminho `/build/...` no precache.
- `navigateFallback: null`: sem isso o Workbox falha ao registrar as rotas e todo `runtimeCaching` é perdido em silêncio.
- `skipWaiting: false` e `clientsClaim: true`: a primeira instalação assume a página aberta; uma versão nova fica em espera até a página pedir a troca (RNF-16).

Cache em execução:
- Navegação (`request.mode === 'navigate'`) usa `NetworkFirst` com cache próprio (`paginas-html`), tempo limite de rede de 3 s e um filtro que só guarda resposta 200 com `text/html`. No sistema real, o filtro aceita somente a rota do PDV (D-07): as demais telas falham sem rede em vez de mostrar HTML antigo.
- Visitas Inertia (`X-Inertia: true`) são `NetworkOnly`: JSON antigo traria versão e props antigas.

Atualização segura (RNF-16):
- `resources/js/pwa.ts` registra `/sw.js` com escopo `/`, detecta versão nova em espera e escuta `inertia:location`. Quando `detail.versionChange` é verdadeiro e há venda pendente, cancela o evento e marca "nova versão disponível".
- `applyUpdate()` recusa enquanto houver venda aberta ou evento pendente. Com fila vazia, envia `SKIP_WAITING` ao service worker em espera ou recarrega a página.
- A verificação de pendências é ligada à fila real de eventos no IndexedDB (seção 8). Uma venda aberta e não confirmada também conta como pendente.
- O gancho `window.lancheiroPwa` existiu só na prova e não entra no sistema real. Os testes de navegador usam a interface visível (aviso e botão) ou um gancho exposto somente no build de teste.

Outros pontos:
- `.gitignore` ignora `/public/sw.js` e `/public/manifest.webmanifest`, gerados no build.
- Fonte Archivo empacotada no build (`@fontsource-variable/archivo`), para entrar no precache.
- Testes de navegador com Playwright como dependência de desenvolvimento do projeto: abrir o PDV com o servidor desligado e adiar a atualização com vendas pendentes. Rodam na suíte desde a Fase 0.
- Recomenda-se instalar o PWA na estação de caixa, pois a janela instalada preserva melhor o estado local e facilita o acesso rápido.
- Notificações push ficam fora do MVP.

## 5. Modelo de domínio
 
Convenções:
- Valores monetários: `NUMERIC(12,2)`. Quantidades e fichas técnicas: `NUMERIC(12,3)`. Nunca ponto flutuante.
- Toda tabela de loja tem `tenant_id BIGINT NOT NULL`. As exceções estão na seção 6.4.
- Entidades marcadas com (U) usam UUID gerado no aparelho (D-09); as demais usam chave gerada no servidor.
- Relações entre tabelas de loja usam chave composta com `tenant_id` ou validação no serviço.
 
| Entidade | Atributos principais | Relacionamentos | Regras |
|---|---|---|---|
| Loja | id, identificador público, nome, modelo inicial, configuração | usuários, caixas, vendas, produtos | RN-01, RN-02 |
| Plano | id, nome, limites, preço | assinaturas | RF-22 |
| Assinatura | id, loja, plano, estado, teste grátis, vencimento | loja e plano | RF-22 |
| Usuário | id, nome, email, hash de senha, status | lojas por vínculo | RN-01, RNF-12 |
| VínculoLojaUsuario | tenant_id, user_id, perfil_id, status | liga login a loja | contexto ativo isolado |
| Convite | id, tenant_id, email, perfil, token, validade | loja e perfil | RF-19 |
| Perfil | id, tenant_id, permissões, limites | vínculos | RN-03, RN-04 |
| Categoria | id, tenant_id, nome, estação | produtos e estação | RN-07, RN-08 |
| Produto | id, tenant_id, nome, preço, categoria, ativo | grupos de opções, ficha técnica | RN-05 |
| GrupoDeOpcoes | id, tenant_id, produto, nome, mínimo, máximo | opções | RF-03 (obrigatório quando mínimo > 0) |
| Opcao | id, tenant_id, grupo, nome, preço adicional | ficha técnica | RF-03 |
| Combo | id, tenant_id, preço próprio | itens e grupos de opções | RF-04 |
| Insumo | id, tenant_id, nome, unidade, custo médio, estoque mínimo | ficha técnica, estoque | RF-13 |
| FichaTecnica | tenant_id, produto ou opção, insumo, quantidade | produto, opção, insumo | baixa de estoque e CMV |
| Fornecedor | id, tenant_id, dados cadastrais | compras | RF-12 |
| Compra | id, tenant_id, fornecedor, data, total, status | itens (insumo, quantidade, custo unitário) | RF-12 |
| EstoqueMovimento | id, tenant_id, insumo, tipo, quantidade, motivo, origem | compra, venda, inventário | RF-13 |
| Inventario | id, tenant_id, data, responsável | itens contados e diferenças | RF-13 |
| Cliente | id, tenant_id, nome, telefone, CPF/CNPJ opcional | endereços e vendas | RF-25, RNF-10 |
| EnderecoCliente | id, tenant_id, cliente, logradouro, bairro, referência | cliente e entregas | RF-05, RF-25 |
| Mesa | id, tenant_id, nome, estado | comandas | RF-16 |
| Comanda | id, tenant_id, mesa ou pessoa, estado | vendas | RF-16 |
| Venda (U) | id, tenant_id, número de exibição, status, total, canal, caixa, versão do catálogo | itens, pagamentos, cliente | RN-11, RF-24 |
| ItemVenda (U) | id, tenant_id, venda, produto, opções escolhidas, quantidade, preço, observação | venda | preço congelado na venda |
| Pagamento (U) | id, tenant_id, venda, forma, valor, provedor, status | venda | RF-10, RF-11 |
| CaixaSessao | id, tenant_id, usuário, aparelho, abertura, fechamento | movimentos e vendas | RF-09 |
| MovimentoCaixa (U) | id, tenant_id, caixa, tipo, motivo, valor | caixa | sangria e suprimento auditados |
| TaxaEntrega | id, tenant_id, tipo (fixa, bairro, distância), valor | entregas | RN-06 |
| Entregador | id, tenant_id, nome, telefone | entregas | RF-05 |
| Entrega | id, tenant_id, venda, endereço, taxa, estimativa, entregador, status | venda | RF-05 |
| PedidoCanal | id, tenant_id, origem, status, dados do pedido | venda interna | RF-15, RF-17 |
| Estacao | id, tenant_id, nome, impressora, padrão | categorias | RN-07, RN-08 |
| Impressora | id, tenant_id, protocolo, endereço, largura | pontos e estações | RF-06 |
| PontoImpressao | id, tenant_id, tipo (caixa, balcão, cozinha), documentos ativos | impressora | RF-18 |
| DocumentoImpressao (U) | id, tenant_id, tipo, conteúdo, estado, tentativas | venda | RN-09, RNF-06 |
| AgenteImpressao | id, tenant_id, nome, token (hash), último contato | impressoras | seção 10 |
| DocumentoFiscal | id, tenant_id, venda, provedor, chave, protocolo, estado, XML | venda | RF-14 |
| CredencialIntegracao | id, tenant_id, tipo, provedor, segredo cifrado | adaptadores | seção 11 |
| EventoWebhook | id, tenant_id, provedor, id externo, estado | pagamento ou documento fiscal | idempotência |
| EventoSincronizacao (U) | id, tenant_id, aparelho, usuário, sequência, tipo, estado | venda, pagamento, caixa | seção 8 |
| ContaPagar / ContaReceber | id, tenant_id, valor, vencimento, status, origem | baixas | RF-20 |
| Despesa | id, tenant_id, categoria, valor, data | fluxo de caixa | RF-20 |
| Auditoria | id, tenant_id, ator, autorizador, ação, motivo, horário | usuários e entidades | RN-03, RNF-04 |
 
Regras que envolvem mais de uma entidade ficam em `src/services/`. Regra simples pode ficar no model.
 
## 6. Tenant context e banco
 
### 6.1 Ponto único no código Rust
 
A implementação define um `TenantContext` criado por middleware para cada requisição autenticada:
 
```rust
pub struct TenantContext {
    pub tenant_id: i64,
}
 
pub struct TenantRepository<T> {
    tenant_id: i64,
    marker: std::marker::PhantomData<T>,
}
```
 
O ponto único:
1. resolve o tenant ativo após autenticação;
2. grava o tenant no contexto da aplicação e no log;
3. abre cada transação e executa `SELECT set_config('app.current_tenant_id', $1, true)` com o ID como parâmetro;
4. fornece repositórios preparados com o tenant;
5. rejeita operações quando não existe tenant ativo ou vínculo válido.
 
Jobs, filas, tarefas agendadas e webhooks iniciam o mesmo contexto usando o tenant persistido no payload. Payload de fila não aceita tenant fornecido pelo cliente sem validação contra uma entidade ou segredo associado.
 
Consultas fora do repositório central exigem revisão arquitetural. SQL direto recebe o tenant como parâmetro explícito e permanece coberto por RLS.
 
### 6.2 Row Level Security no PostgreSQL
 
Cada tabela multi-loja contém `tenant_id BIGINT NOT NULL` e chave estrangeira para `lojas(id)`.
 
Padrão por tabela:
 
```sql
ALTER TABLE vendas ENABLE ROW LEVEL SECURITY;
ALTER TABLE vendas FORCE ROW LEVEL SECURITY;
 
CREATE POLICY vendas_tenant_isolation ON vendas
USING (tenant_id = current_setting('app.current_tenant_id')::bigint)
WITH CHECK (tenant_id = current_setting('app.current_tenant_id')::bigint);
```
 
A aplicação executa `SELECT set_config('app.current_tenant_id', $1, true)` dentro da transação, com o ID como parâmetro, antes da primeira consulta. As migrations rodam com um papel próprio, separado do papel da aplicação.
 
Custo e complexidade:
- Custo de runtime por consulta: baixo em índices compostos `tenant_id + campo consultado`.
- Custo de implementação: médio; exige tenant em todas as tabelas, migrations, policies, transações e testes.
- Risco sem RLS: alto, pois uma consulta esquecida pode vazar dados.
- Risco de RLS mal configurado: médio, principalmente em tabelas administrativas e migrations.
 
Recomendação: adotar RLS desde o início da Fase 0. O código da aplicação continua obrigatório para autorização, UX e queries eficientes; RLS é uma barreira de segurança independente.
 
### 6.3 Teste obrigatório de cruzamento
 
Teste cria loja A e loja B com vendas, usuários e caixa distintos. Cada operação tenta acessar, alterar, excluir ou listar o identificador da loja B usando o contexto da loja A.
 
Cobertura obrigatória:
- login com usuário da loja A;
- listagem e busca direta por ID da loja B;
- criar venda apontando para caixa/produto da loja B;
- mudar caixa, estoque, cliente, impressora e documento fiscal;
- job ou webhook associado à loja B;
- tentativa com tenant ausente;
- usuário com vínculo nas duas lojas e troca explícita de contexto.
 
Resultado: nenhum dado de B aparece e nenhuma escrita parcial ocorre. A suíte exige pelo menos 100% dos testes multi-loja conforme RNF-02.
 
### 6.4 Tabelas sem tenant e acessos especiais
 
Tabelas da plataforma, sem `tenant_id` e sem RLS por loja: `usuarios`, `lojas`, `planos`, `assinaturas`. `vinculos_loja_usuario` e `convites` têm `tenant_id`, mas precisam ser lidas antes de existir loja ativa (login, troca de loja, aceite de convite).
 
Papéis no banco [A, provar na Fase 0]:
- `app_loja`: usado pelas requisições de loja. RLS forçada em todas as tabelas de loja.
- `app_plataforma`: usado apenas no login, na troca de loja, no aceite de convite, na resolução de webhook e nas rotas do administrador da plataforma. Tem permissão somente nas tabelas da plataforma e em visões agregadas, sem acesso a vendas, clientes ou caixa das lojas.
- `migrador`: usado apenas pelas migrations.
 
Se o framework não suportar duas conexões com papéis diferentes, a alternativa é manter um único papel e expor funções `SECURITY DEFINER` restritas para esses cinco casos. A escolha depende da prova no projeto descartável.

Como ficou no código (H08, D-10, D-13):
- Papéis `lancheiro_app_loja` e `lancheiro_app_plataforma` (NOLOGIN na migration; LOGIN e senha por `scripts/preparar-banco.sh`). O dono das tabelas é o papel das migrations.
- `src/tenant.rs` é o único ponto de acesso: `em_loja(loja_id, |tx| ..)` abre transação, assume `lancheiro_app_loja` e define `app.current_tenant_id` por parâmetro; `na_plataforma(|tx| ..)` assume `lancheiro_app_plataforma`, na conexão `plataforma` quando ela existe (`db::using_connection`, para que models também usem essa conexão).
- Tabela de loja nova é protegida na migration por `SELECT lancheiro_proteger_tabela_de_loja('tabela')`: RLS habilitada e forçada, política `loja_atual` (`tenant_id = loja_atual()`) para o papel de loja, permissões e sequência. `loja_atual()` falha quando a loja não foi definida.
- Tabelas da plataforma no código: `users` (tabela de usuários do framework, no lugar de `usuarios`) e `lojas`; o papel de loja só lê as duas.
- `tests/integracao/cruzamento_lojas.rs` falha se existir tabela com `tenant_id` fora da lista de cruzamento.
 
Casos especiais:
- Administrador da plataforma (P-05): rotas administrativas próprias, com `app_plataforma`. Suporte a uma loja específica exige ação explícita, define o tenant dessa loja e fica em auditoria (RF-22, CA5).
- Cardápio público (cliente sem login): a rota traz o identificador público da loja; o servidor resolve a loja, define o tenant e lê somente o catálogo publicado. A criação do pedido tem limite de requisições por IP e por loja.
- Jobs: o payload leva o `tenant_id` gravado pelo servidor no momento do enfileiramento; o worker define o tenant antes de qualquer consulta.
- Webhooks: a URL leva um identificador opaco da credencial; o servidor localiza a credencial, verifica a assinatura e só então define o tenant.
 
Falha fechada: a política usa `current_setting('app.current_tenant_id')` sem o parâmetro de tolerância. Consulta sem tenant definido gera erro em vez de devolver linhas. Como `set_config(..., true)` vale só dentro da transação, toda consulta de loja roda em transação; isso precisa ser provado com o ORM do framework na Fase 0.
 
## 7. Autenticação e autorização
 
- Senhas armazenadas com hash bcrypt pelo mecanismo do framework.
- Bloqueio após tentativas excessivas, por email e IP, usando cache persistente.
- Sessão expira por configuração e registra encerramento.
- Segundo fator é opcional para Proprietário e fica marcado como expansão até RNF-12 exigir mais prova.
- O contexto ativo permite que um login pertença a várias lojas.
- Troca de loja exige vínculo ativo e cria contexto novo.
 
Matriz de permissões:
- middleware resolve autenticação e vínculo ativo;
- política ou serviço verifica entidade e ação;
- autorizador de ação sensível precisa ser Gerente ou Proprietário ativo;
- autorizar, usuário, hora e motivo entram em auditoria;
- operações sensíveis nunca dependem apenas de estado oculto no frontend.
 
## 8. Offline e sincronização
 
Decisão [D], registrada como D-07.
 
### 8.1 Alcance
 
Funciona sem internet somente na estação de caixa/balcão que já estava autenticada e com o caixa aberto antes da queda:
- lançar pedido com adicionais, combos e observações;
- receber em dinheiro e cartão manual;
- sangria e suprimento;
- imprimir comanda, ficha e comprovante pelo agente local na mesma máquina (seção 10);
- consultar produtos e preços já carregados.
 
Exige conexão: login novo, abertura e fechamento de caixa, Pix e link de pagamento, emissão de NFC-e, cardápio digital, garçom no celular, cadastros, estoque, relatórios e qualquer ação sensível (desconto acima do limite, cancelamento, estorno, reabertura).
 
Redução em relação ao RF-23: a autorização de gerente não funciona sem internet. A alternativa seria validar um PIN do gerente no aparelho, o que exige guardar um derivado da senha localmente. Recomendação: não fazer no MVP.
 
### 8.2 Como as telas funcionam sem servidor
 
- A aplicação é PWA. Um service worker guarda os arquivos estáticos e a página do PDV.
- O PDV é uma única página Inertia. Depois de carregada, lançar, receber e imprimir acontecem dentro dela, em um módulo React que lê e grava dados locais, sem navegação.
- O PDV grava sempre primeiro no aparelho e sincroniza em seguida, com ou sem internet. O caminho de código é o mesmo, e é isso que garante o RNF-07.
 
### 8.3 Dados no aparelho (IndexedDB)
 
- catálogo versionado: categorias, produtos, grupos de opções, combos, preços;
- configuração de impressão e estações;
- sessão de caixa aberta;
- vendas do turno e fila de eventos pendentes;
- fila de impressão.
 
Clientes não são guardados em massa no aparelho; só os vinculados a vendas do turno (RNF-10). O aparelho pede armazenamento persistente ao navegador.
 
### 8.4 Eventos e sincronização
 
Cada ação gera um evento imutável: `venda_criada`, `pagamento_registrado`, `movimento_caixa`, `impressao_solicitada`. O evento leva UUID, loja, usuário, aparelho, sequência local, horário e versão do catálogo.
 
Rotas JSON, autenticadas por sessão e com CSRF:
- `POST /sync/eventos`: recebe um lote, processa em ordem por aparelho e devolve o estado de cada evento (`confirmado`, `conflito`, `rejeitado`). Evento com UUID repetido devolve o resultado anterior, sem novo efeito.
- `GET /sync/catalogo?versao=N`: devolve o catálogo quando há versão mais nova.
 
O servidor valida cada evento com as permissões do usuário e aplica venda, caixa e baixa de estoque na mesma transação.
 
Número de exibição: sem internet, o pedido usa prefixo do aparelho mais sequência local (ex.: A-0123), para não colidir com outro aparelho.
 
### 8.5 Sessão sem internet
 
- O operador precisa ter feito login e aberto o caixa com conexão.
- O turno sem internet vale até o limite da seção 8.7.
- Se a sessão do servidor expirar durante a queda, os eventos ficam guardados e são enviados depois de novo login do mesmo usuário.
 
### 8.6 Conflitos
 
| Situação | Regra |
|---|---|
| Estoque insuficiente | A venda sem internet nunca é bloqueada por estoque. O servidor registra a baixa, mesmo negativa, e gera alerta. |
| Preço alterado no servidor durante a queda | Vale o preço do catálogo em que a venda foi feita. A venda fica marcada para revisão. |
| Produto desativado durante a queda | A venda é aceita e marcada para revisão. |
| Caixa | Uma sessão de caixa pertence a um único aparelho. O fechamento exige conexão e fila de eventos vazia. |
| Evento rejeitado por permissão | Fica em `conflito`, visível para gerente ou proprietário resolver. Nunca é descartado em silêncio. |
 
### 8.7 Limites [H]
 
Até 12 horas ou 500 eventos pendentes por aparelho. Aviso em 80% e bloqueio de novas vendas no limite. Valores a revisar no piloto.
 
### 8.8 NFC-e
 
Sem internet a venda é concluída sem documento fiscal, e a emissão acontece na reconexão. O prazo legal e as regras de contingência dependem da orientação do contador (Q-08) e precisam estar definidos antes da Fase 13.
 
### 8.9 Riscos próprios
 
- O navegador pode apagar os dados locais (limpeza manual, modo anônimo, falta de espaço). Mitigação: armazenamento persistente, aviso permanente de vendas não sincronizadas e comprovante impresso de cada venda feita sem internet.
- Dois aparelhos sem internet não se enxergam. Por isso mesa e comanda compartilhada exigem conexão.
 
## 9. Tempo real
 
Decisão em aberto (D-05). O RNF-14 pede pedido confirmado na cozinha em menos de 1 segundo.
 
Quem precisa de tempo real: telas internas (caixa, cozinha, garçom) e o agente de impressão. O cliente no cardápio público consulta o status do pedido de forma periódica e não mantém conexão.
 
Estimativa [H]: 7 conexões por loja no pico (caixa 2, cozinha 2, garçom 2, agente 1).
 
| Lojas | Conexões | Faixa do Reverb gerenciado | Custo informado na matriz |
|---|---:|---:|---:|
| 5 | 35 | 100 | US$ 5/mês |
| 50 | 350 | 500 | US$ 25/mês |
| 500 | 3.500 | 5.000 | US$ 200/mês |
 
| Opção | Latência | Custo fixo | Dependência | Estado |
|---|---|---|---|---|
| Reverb gerenciado | esperada abaixo de 1 s, a medir | conforme a tabela, mais a hospedagem no Laravel Cloud | prende a hospedagem ao Laravel Cloud; região no Brasil não verificada | a confirmar |
| Reverb auto-hospedado | a medir | servidor próprio | suporte em produção não confirmado na matriz | não verificado |
| Consulta periódica de 2 a 3 s | 2 a 3 s | nenhum além da aplicação | exige relaxar o RNF-14 | viável |
 
O frontend usa uma camada única de atualização, para que trocar entre conexão permanente e consulta periódica não altere as telas.

Canais e autorização (valem para qualquer opção da D-05):
- Canal privado por loja e área: `loja.{tenant_id}.cozinha`, `loja.{tenant_id}.pedidos` e `loja.{tenant_id}.impressao`.
- A autorização do canal confere, no servidor, que o usuário tem vínculo ativo com a loja do canal e que a loja é a loja ativa da sessão. O agente de impressão usa o próprio token, ligado a uma loja.
- O payload leva só identificadores e o mínimo para a tela; a tela busca o resto pelo servidor.
- Teste obrigatório: usuário da loja A não assina canal da loja B.
- Desenvolvimento local: Reverb local, conforme decisão do usuário de 2026-12-07 enquanto a D-05 segue em aberto.
 
O caminho mais sensível ao tempo é a comanda impressa, não a tela. Ela depende do agente de impressão (seção 10), que na estação de caixa recebe o documento pela rede local.
 
Recomendação: decidir depois da Fase 0, com a latência medida e o preço da hospedagem levantado. Até lá, o desenvolvimento local usa o Reverb local.
 
## 10. Impressão local
 
Decisão aprovada (D-08).
 
### Alternativas
 
| Alternativa | O que a loja instala | USB | Rede | Sem internet | Limitação |
|---|---|---|---|---|---|
| 1. Agente local (recomendada) | um programa em um computador da loja, normalmente o do caixa | sim | sim | sim, a partir da máquina do agente | instalação e atualização por loja |
| 2. WebUSB / WebSerial no navegador | nada | sim | não | sim | só Chrome e Edge em computador; não funciona em celular nem em Safari e Firefox; permissão por aparelho |
| 3. Impressora de rede sem agente | nada | não | sim | não | o servidor na nuvem não alcança a rede da loja; exigiria abrir portas no roteador |
 
### Agente local: dois caminhos
 
- Com internet: qualquer aparelho (caixa, celular do garçom, pedido do cardápio digital) envia o documento ao servidor. O agente mantém uma conexão de saída com o servidor, recebe o documento e imprime. Não é preciso abrir portas na loja.
- Sem internet: o PDV envia o documento direto ao agente, no endereço local da própria máquina. O agente imprime em qualquer impressora da loja, USB ou rede.
 
Limitação a provar na Fase 0: uma página em HTTPS só consegue chamar com segurança o agente que roda na mesma máquina. Chamar um agente em outro computador da rede local esbarra em bloqueios do navegador. Por isso a impressão sem internet vale para a estação de caixa onde o agente está instalado, o que coincide com o alcance da seção 8.
 
### Onde mora o código do agente

O agente é um segundo binário do mesmo pacote Rust (`src/bin/`), no mesmo repositório, para reaproveitar tipos de documento e o formato ESC/POS. Na falta de impressora, ele grava o ESC/POS em arquivo (impressora simulada), que é o modo usado nos testes. Registro em `docs/decisoes.md` (D-12).

### Pareamento e autenticação
 
1. O proprietário ou gerente gera um código de pareamento na configuração de impressão.
2. O agente troca o código por um token próprio da loja, guardado na máquina. O servidor guarda apenas o hash.
3. O token pode ser revogado na configuração. O agente só recebe documentos da própria loja.
4. O caminho local aceita somente chamadas da página do sistema e exige um segredo entregue ao PDV no login.
 
### Fila e duplicidade
 
- O agente guarda a fila em disco e tenta de novo após falha.
- Cada documento tem UUID; o agente ignora repetição, já que o mesmo documento pode chegar pelos dois caminhos.
- Falha vira aviso no PDV e o documento permanece na fila (RN-09).
- Reimpressão é um documento novo, ligado ao original e registrado em auditoria.
 
### Prova obrigatória na Fase 0
 
- impressora USB de 58 mm e de rede de 80 mm;
- os dois caminhos de entrega;
- falha, reconexão e ausência de duplicidade;
- comanda por estação e estação compartilhada;
- chamada da página em HTTPS ao agente local nos navegadores usados pela loja.
 
## 11. Integrações substituíveis
 
### 11.1 Fiscal
 
Interface comum:
- autorizar emissão;
- cancelar;
- inutilizar;
- consultar estado;
- receber contingência;
- guardar chave e retorno.
 
Provedores em hipótese: Focus NFe, Nuvem Fiscal, PlugNotas ou NFE.io. Nenhum provedor é confirmado sem sandbox, contrato e obrigações fiscais validadas.
 
Nenhum dado fiscal real é enviado antes da Fase 13 e da resolução de Q-08.
 
### 11.2 Pix/link
 
Interface comum:
- criar cobrança;
- consultar estado;
- reconciliar;
- cancelar/expirar;
- registrar webhook com assinatura.
 
Provedores em hipótese: Mercado Pago, Asaas ou Efí. O uso do provedor real depende de conta própria por loja, credenciais isoladas e sandbox.
 
Webhook:
- HTTPS;
- assinatura verificada pelo segredo da loja;
- timestamp e rejeição de replay;
- idempotência pelo ID externo;
- fila persistente para reconciliação;
- segredo fora do repositório.
 
O webhook é uma rota do grupo sem sessão. A verificação de assinatura é feita no adaptador de cada provedor e não depende de recurso nativo do framework.

Este é o **modo 2** da RN-15 (Pix com confirmação automática, RF-11, Fase 12). Credenciais do provedor seguem a RN-16 (ver 11.2.2).

### 11.2.1 Pix pela chave, confirmação manual (modo 1, D-23)

O que é: o QR Code e o "copia e cola" do Pix montados pelo próprio sistema, no padrão BR Code do Banco Central (EMV MPM), com a chave da loja, o valor exato da venda e um identificador da venda. Não há provedor, conta da plataforma nem chamada externa (INT-07).

Montagem do código:
- campos TLV: `00` formato (`01`), `01` uso único (`12`), `26` conta Pix (`00` = `br.gov.bcb.pix`, `01` = chave), `52` `0000`, `53` `986` (real), `54` valor com duas casas, `58` `BR`, `59` nome do recebedor (até 25 caracteres, sem acento), `60` cidade (até 15, sem acento), `62` dados adicionais (`05` = identificador da venda, até 25 caracteres alfanuméricos) e `63` CRC16-CCITT (polinômio `0x1021`, início `0xFFFF`) calculado sobre o código inteiro com `6304`;
- identificador da venda: derivado do UUID da venda gerado no aparelho (D-09), sem hífens e cortado em 25 caracteres, para ser o mesmo no aparelho e no servidor;
- onde é montado: no aparelho (TypeScript, em `resources/js/pix.ts`), porque o caixa precisa funcionar sem internet (D-07); o servidor tem a mesma montagem em Rust (`src/pix.rs`), usada para imprimir o comprovante e para conferir o código que chega na sincronização. As duas implementações passam pelos mesmos vetores de teste (`tests/fixtures/pix.json`) e por um decodificador do padrão que confere o CRC (RF-10 CA12).

Dados da loja (`chaves_pix`, tabela de loja com RLS e no teste de cruzamento): tipo da chave, chave, nome do recebedor, cidade, quem alterou e quando. A chave inteira vai para o aparelho do caixa junto com os dados da loja, porque é necessária para montar o código e de qualquer forma aparece no QR Code lido pelo cliente; nas telas de configuração, perfis que não são o Proprietário recebem só a chave mascarada (o servidor mascara antes de enviar a prop).

Validação por tipo: CPF e CNPJ com dígitos verificadores; e-mail; telefone no formato `+55` com DDD; chave aleatória como UUID.

Confirmação: o pagamento por Pix pela chave nasce `aguardando_confirmacao`; o evento `pix_confirmado` (com usuário e horário, pela fila do aparelho) o torna `confirmado` e grava auditoria. Venda com Pix pela chave sem confirmação não fecha como paga e aparece no fechamento do caixa (H39) em linha própria, separada do Pix automático.

### 11.2.2 Alteração de chave Pix e credenciais (RN-16)

- Só o Proprietário, com a senha digitada de novo na mesma requisição (conferida com o hash da senha, sem guardar a senha na sessão).
- Auditoria (`auditorias`, H24) com ação, valor anterior mascarado, valor novo mascarado, usuário e horário. Máscara: mostra o tipo e os 4 últimos caracteres.
- E-mail a todos os proprietários ativos da loja, enviado pela fila (D-04) com o mailer do framework; em desenvolvimento e nos testes o mailer grava em log ou é falso (`mail::fake`). Provedor real de e-mail: pendência PU-015.
 
### 11.4 WhatsApp por QR Code (D-17)

Componente: serviço próprio em Node com TypeScript e a biblioteca Baileys, em `servicos/whatsapp/` no mesmo repositório. Versão do Baileys fixada; atualização só em tarefa própria.

O serviço faz só quatro coisas:
- abrir a sessão da loja e entregar o QR Code;
- informar o estado da conexão (conectado, reconectando, desconectado);
- enviar uma mensagem a um número;
- encerrar a sessão.

Mensagens recebidas são repassadas ao Lancheiro por webhook. O serviço não tem regra de negócio: quem decide o que responder e para quem é o backend em Rust.

Limites:
- API interna, acessível só pelo backend: escuta em endereço local e exige segredo compartilhado. Nunca exposta ao navegador nem à internet.
- Uma sessão por loja; dados da sessão guardados cifrados, para a loja não ler o QR Code a cada reinício do serviço.
- Reconexão automática com espera crescente. Sessão encerrada pelo WhatsApp passa o estado a "desconectado" e a loja é avisada.
- Sessão, credenciais e segredo do webhook separados por loja. Webhook autenticado e idempotente pelo id da mensagem.
- Não existe operação de envio em massa nem de envio a número que não escreveu à loja nas últimas 24 horas (mensagem ou pedido pela própria conversa, D-66), nem no serviço nem no backend.

Lado do Lancheiro:
- O adaptador de canal em Rust tem a mesma interface prevista para a API oficial (H74); o modo por QR Code é outra implementação dela.
- Mensagens a enviar ficam numa fila persistente por loja com prazo de validade, intervalo mínimo e variável entre envios automáticos e limite por minuto por loja. Com o serviço fora do ar, o sistema segue e a fila espera até o prazo.
- Conteúdo de mensagem guardado pelo mínimo necessário (RNF-10).
- Estado da conexão aparece na configuração e no trilho da operação; queda gera aviso e não trava pedido.

### 11.3 Assinatura SaaS
 
P-05 administra plano e estado da loja. Q-05 permanece hipótese até a Fase 15; Asaas ou provedor equivalente será escolhido por adaptador substituível.
 
## 12. Segurança e LGPD
 
Coleta mínima:
- cliente: nome, telefone, CPF/CNPJ opcional, endereço ativo e vínculo com venda;
- usuário: identidade, email, hash de senha e vínculo por loja;
- auditoria: ação, usuário, tenant, horário e autorizador;
- logs não incluem senha, certificado, chave privada, token ou corpo sensível.
 
Criptografia:
- sessões e cookies seguem o mecanismo do framework;
- certificados e segredos sensíveis usam `Encrypted<T>` após confirmação da versão instalada;
- `APP_KEY` tem backup seguro e processo de rotação;
- backup de banco não substitui proteção separada de chave.
 
LGPD:
- toda finalidade fica registrada;
- exportação é limitada ao perfil Contador ou proprietário conforme a matriz;
- exclusão é rastreada e não apaga trilha obrigatória de auditoria fiscal/financeira silenciosamente;
- retenção fiscal segue obrigação real confirmada antes da produção;
- dados pessoais têm acesso por tenant e perfil;
- remoção de loja exige rotina administrativa reversível e aprovada.
 
Backup:
- backup diário restaurável;
- restauração testada em ambiente isolado;
- chaves de criptografia não ficam no mesmo artefato sem controle;
- migrations são forward-only e exigem backup prévio em produção;
- alteração em tabela aplicada cria nova migration, nunca edição da migration já executada.
 
## 13. Ambiente e hospedagem
 
Ambiente local:
- aplicação Laravel Rust;
- PostgreSQL local;
- fila em banco de dados (D-04);
- Reverb local;
- agente local de impressão;
- provedores em sandbox;
- seeders e fakes de integração.
 
Ambiente de produção:
- região no Brasil enquanto houver exigência não contrária ao custo;
- PostgreSQL gerenciado com backup diário e restauração testada;
- aplicação em serviço gerenciado compatível com Laravel Rust;
- fila em banco de dados e worker separado;
- tempo real conforme a D-05, ainda em aberto;
- armazenamento privado para XML e documentos;
- secrets no gerenciador do provedor, nunca no repositório.
 
Custo inicial mínimo é composto por:
- app/compute;
- PostgreSQL;
- fila persistente ou worker gerenciado;
- backup e armazenamento;
- Reverb conforme conexões;
- domínio, logs e monitoramento.
 
Preços do Reverb gerenciado confirmados na matriz:
- 100 conexões: US$ 5/mês;
- 500 conexões: US$ 25/mês;
- 5.000 conexões: US$ 200/mês.
 
Os custos de PostgreSQL, compute, fila, armazenamento e banda ficam pendentes até escolher provedores e revisar volume real.
 
Pipeline:
- `cargo fmt --check`;
- `cargo test`;
- migration/seed em banco isolado;
- teste de tenant crossing;
- `npm run check`;
- `npm run build`;
- build release;
- verificação de dependências e secrets;
- deploy com migration em único servidor/deployment step;
- smoke test após deploy.
 
## 14. Observabilidade
 
Logs:
- request ID;
- tenant ID;
- user ID;
- operação e duração;
- erro detalhado no servidor;
- segredo, senha e payload sensível redigido.
 
Métricas mínimas:
- latência P50/P95 de ação crítica;
- tempo da confirmação ao recebimento na cozinha;
- erros por tenant e provedor;
- fila pendente, falha e retry;
- diferença de caixa e cancelamento;
- impressões falhas e reprocessadas;
- tentativas de login e bloqueios;
- tentativas de cruzamento multi-loja.
 
Alertas:
- falha repetida de fila;
- pico de migração ou latência;
- reconciliação fiscal/pagamento parada;
- backup não concluído;
- tentativas de acesso cruzado;
- perda de saúde de Reverb.
 
## 15. Estrutura do projeto
 
```text
src/
  app.rs
  lib.rs
  main.rs
  routes/
  http/
    handlers/
    middleware/
  models/
  services/
  auth/
  tenant/
  jobs/
  events/
  listeners/
  adapters/
    fiscal/
    payments/
    subscription/
    printing/
  config/
database/
  migrations/
  seeders/
resources/
  js/
  views/
tests/
docs/
servicos/
  whatsapp/      # serviço interno em Node/TypeScript com Baileys (D-17)
```
 
Só cria uma interface Rust quando houver duas implementações ou um limite externo substituível. Handlers pequenos chamam serviços; regras de domínio não conhecem Inertia ou HTTP.
 
## 16. Riscos técnicos
 
| Id | Risco | Como será reduzido | Fase |
|---|---|---|---|
| R-01 | Framework em beta quebra API | fixar versão, lockfile e upgrade isolado | todas |
| R-02 | Vazamento entre lojas | tenant context, RLS e testes cruzados | Fase 0 |
| R-03 | Impressora local falha | agente local, fila persistente, reconexão e reimpressão | Fase 0 |
| R-04 | RNF-14 não alcança um segundo | medição ponta a ponta e decisão da D-05 | Fase 0 |
| R-05 | FIFO offline duplica venda/estoque | ID idempotente, reconciliação e servidor como autoridade | Fase 0 e 9 |
| R-06 | Provedor fiscal falha | adaptador, contingência e documentos pendentes | Fase 13 |
| R-07 | Pagamento duplicado | ID externo, webhook assinado e reconciliador | Fase 12 |
| R-08 | Migration quebra dados | backup prévio, migration separada e teste restaurado | todas |
| R-09 | Dados LGPD vazam em log ou prop | redaction, props mínimas e auditoria | todas |
| R-10 | Navegador apaga os dados locais do PDV | armazenamento persistente, aviso de pendências e comprovante impresso | Fase 0 e 9 |
| R-11 | Navegador bloqueia a chamada ao agente local | prova na Fase 0; alternativa: só o caminho pelo servidor | Fase 0 |
| R-12 | Bloqueio do número na conexão de WhatsApp por QR Code | modo opcional, aviso na ativação, cardápio por link como reserva, versão do baileys fixada | Fase 11 |
| R-13 | Quebra da conexão por QR Code por mudança do WhatsApp | modo opcional, aviso na ativação, cardápio por link como reserva, versão do baileys fixada | Fase 11 |
| R-14 | Pix pela chave confirmado sem o dinheiro ter caído | aviso claro na tela, confirmação auditada, pendentes destacados e conferência própria no fechamento | Fase 5 |
| R-15 | Chave Pix trocada por acesso indevido | só o Proprietário, senha de novo, auditoria mascarada, e-mail a todos os proprietários | Fase 5 |
| R-16 | Código Pix montado no aparelho diferente do montado no servidor | mesmos vetores de teste e decodificador nas duas implementações; servidor confere o código na sincronização | Fase 5 |
 
## 17. Pendências
 
- Versão exata do Laravel Rust e APIs do projeto real.
- Candidato fiscal para sandbox.
- Candidato Pix/link para sandbox.
- Provedor de assinatura antes da Fase 15.
- Q-06: volume real após piloto.
- Q-07: provedor de hospedagem gerenciada no Brasil.
- Q-08: orientação fiscal real com contador.
- R-03: prova do agente local em USB/rede.
- Confirmação operacional de Reverb auto-hospedado em produção.
- Teste ponta a ponta do RNF-14 no piloto.
- Custo mensal de hospedagem (aplicação, banco, armazenamento, tempo real) em pelo menos duas opções: não verificado; levantar nas páginas de preço antes de decidir a D-05 e a Q-07.
- Região no Brasil no Laravel Cloud: não verificado.
- Dois papéis de banco no framework (seção 6.4): provar na Fase 0.
- Limites operacionais da seção 8.7 permanecem hipótese [H] até medição de piloto.
- Valores do intervalo entre envios e do limite por minuto do WhatsApp por QR Code (seção 11.4): definir na Fase 11 e revisar no piloto.
- Provedor real de e-mail para os avisos da RN-16 (PU-015); até lá, mailer de log em desenvolvimento e falso nos testes.
