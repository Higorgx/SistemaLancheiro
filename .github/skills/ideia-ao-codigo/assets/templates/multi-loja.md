# Lista de verificação — Sistemas com várias lojas

Use antes do Gate 4. Nenhum item desta lista pode depender de suposição do framework.

## Identidade e contexto

- [ ] Toda entidade de negócio possui `tenant_id` ou vínculo inequívoco ao tenant.
- [ ] Login pode estar vinculado a várias lojas, mas uma única loja ativa existe por sessão/contexto.
- [ ] Middleware resolve tenant, autenticação e vínculo antes de abrir leitura ou transação.
- [ ] P-05 atravessa lojas apenas em rotas administrativas explícitas e nunca recebe contexto tenant implícito.
- [ ] Links públicos identificam a loja por slug, subdomínio ou segredo opaco; não revelam tenants nem usam ID sequencial como identificador público.

## Aplicação

- [ ] Existe um único ponto no Rust que cria, valida e propaga `TenantContext`.
- [ ] Jobs, listeners, tarefas, webhooks e callbacks iniciam o mesmo tenant context com validação persistida.
- [ ] Repositórios, query builder e SQL direto exigem tenant explícito ou transação configurada.
- [ ] Toda consulta crítica é coberta por teste de cruzamento entre loja A e loja B.
- [ ] Consultas a dados de outra loja retornam 404 por padrão.

## PostgreSQL

- [ ] RLS está habilitada em todas as tabelas multi-loja.
- [ ] Policies usam `tenant_id = current_setting('app.current_tenant_id')::bigint` ou mecanismo equivalente comprovado na versão instalada.
- [ ] Configuração usa `set_config('app.current_tenant_id', $1, true)` em transação, nunca concatenação SQL.
- [ ] A transação mantém o tenant ativo para leitura e escrita.
- [ ] Models e query builder foram provados em leitura e escrita dentro dessa transação.
- [ ] Relações que podem cruzar tenant usam chave composta ou validação no serviço.
- [ ] Migrações usam role administrativa fora das políticas da aplicação.
- [ ] Índices incluem `tenant_id` antes dos campos de busca frequente.

## Realtime

- [ ] Canais públicos, privados e presença são separados por tenant.
- [ ] Cada assinatura autoriza usuário e loja ativa no servidor.
- [ ] Cozinha da loja A não pode assinar ou receber pedidos da loja B.
- [ ] Payload não contém dados externos ao tenant ou ao perfil autorizado.
- [ ] Mensagens do Reverb contam por destinatário e a capacidade é estimada em pico.

## Webhooks e integrações

- [ ] Webhooks têm rota fora da sessão/CSRF ou isenção comprovada pelo framework.
- [ ] Secretos são específicos da loja e nunca ficam no ID da URL.
- [ ] Assinatura, timestamp, replay e idempotência são verificados antes da regra de negócio.
- [ ] Token público é opaco e separado de ID sequencial interno.

## Offline e sincronização

- [ ] Offline só permite operações que regras do Rust já validam e que podem ser conciliadas.
- [ ] Não exige catálogo, estoque autoritativo ou decisão sensível implementada apenas no React.
- [ ] Cada evento local tem chave idempotente, tenant, usuário e estado de sincronização.
- [ ] O servidor continua como autoridade em caixa, estoque, fiscal e conflito.

## Testes obrigatórios

- [ ] Loja A não lê venda, caixa, produto, cliente, impressora, documento ou relatório da loja B.
- [ ] Loja A não cria relação apontando para entidade da loja B.
- [ ] Usuário vinculado a A e B troca de contexto e perde dados da loja anterior.
- [ ] Job ou webhook da loja B não usa contexto ou credencial da loja A.
- [ ] Canal da cozinha da loja B rejeita assinatura do usuário da loja A.
- [ ] Tenant ausente rejeita leitura e escrita.
- [ ] Duplo clique, reenvio e webhook repetido não duplicam venda, pagamento ou efeito fiscal.
