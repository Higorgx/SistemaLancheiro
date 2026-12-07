# Matriz de capacidades do Laravel Rust — Sistema Lancheiro

Versão do framework: Laravel for Rust 0.2.0 (projeto de prova)
Projeto Laravel Rust instalado: sim; projeto de prova em laravel-rust-prova
Laravel CLI instalado: 0.5.2
Versão do Rust: rustc 1.100.1
Node.js: 22.22.1
npm: 11.21.3
GCC: 15.2
Git: 2.53.0
PostgreSQL: 18.6
Sistema operacional: Ubuntu 26.04
Estado da versão do framework contra projeto instalado: verificado no projeto de prova
Estado das APIs e recursos dependentes do projeto: verificado parcialmente no projeto de prova
Consulta feita em: 2026-12-07
Por: GitHub Copilot; revisado por Claude Code em 2026-12-07 (Gate 4)
Skills oficiais para agentes encontradas: não verificadas no ambiente local

Estados: Documentado · Documentado com ressalva · Anunciado · Não confirmado · Não verificado

## Resultado da inspeção

Projeto Laravel Rust de prova criado e validado em laravel-rust-prova, com Cargo.toml, Cargo.lock, package.json, src/ e database/ presentes.

A matriz abaixo diferencia o que está apenas documentado do que foi provado no projeto de prova e no PostgreSQL local com testes automáticos.

O framework permanece beta na série 0.x. APIs podem mudar antes da 1.0; a versão deve permanecer fixada no Cargo.toml do projeto real.

| Recurso | Requisitos que dependem | Estado | Página da documentação ou arquivo do projeto | Limitações / observações | Decisão se não disponível |
|---|---|---|---|---|---|
| Autenticação por sessão | RF-01, RF-19, RN-01, RN-02, RN-03 | Documentado com ressalva | https://laravel.com/rust/docs/authentication ; não existe código instalado | O projeto ainda não está instalado. A documentação 0.x confirma guard de sessão, modelo `Authenticatable`, `Auth<User>`, `Authenticated<User>`, login, logout, throttling e lembrete de sessão. Confirmar na versão instalada, após criação do projeto. | Não implementar até verificar o projeto instalado. Usar o mecanismo padrão da versão 0.x criada pelo framework. |
| Sessões | RF-23, RN-12, auditoria e login | Documentado | https://laravel.com/rust/docs/session | Sessão web é disponível no grupo `web`; rotas `api` são stateless. Documentado uso de banco de dados, Redis, arquivo, cookie e memória. Banco ou Redis devem ser escolhidos na arquitetura. | Usar sessão padrão do projeto somente após confirmar o projeto gerado e fixar o driver. |
| Proteção CSRF | Todas as operações de formulário web | Documentado e provado no projeto de prova | https://laravel.com/rust/docs/csrf ; laravel-rust-prova/src/routes/web.rs | O middleware `PreventRequestForgery` está presente no código gerado e o fallback web desativa CSRF explicitamente. | Manter CSRF ativo por padrão; desativar apenas em rotas que usam autenticação própria, como webhooks. |
| ORM / models | RF-01 a RF-25 | Documentado | https://laravel.com/rust/docs/models ; https://laravel.com/rust/docs/database | ORM tipado, typed columns, `#[model]`, `create!`, `update!`, relações, JSON, Decimal e transactions são documentados. Modelo real ainda não existe no projeto. | Não presumir API além da documentação 0.x. Implementar no modelo gerado quando o projeto existir. |
| Migrations | Toda persistência do MVP | Documentado | https://laravel.com/rust/docs/migrations | A página confirma migrations forward-only, migrations compiladas no binário e criação de nova migration para correções em produção. | Usar migrations do framework e criar nova migration para toda atualização posterior; não editar migration já aplicada. |
| Seeders | Dados iniciais e testes | Documentado e provado no projeto de prova | https://laravel.com/rust/docs/seeding ; laravel-rust-prova/database/seeders/mod.rs | O comando `db:seed` existe no binário e o seeder padrão está configurado com `#[seeder(default, without_events)]`. | Usar seeders para dados iniciais e fixtures de desenvolvimento. |
| PostgreSQL / banco relacional | Dados, caixa, estoque, fiscal, pagamentos e tenant | Documentado | https://laravel.com/rust/docs/database | PostgreSQL é documentado; o banco escolhido ainda não foi instalado nem aprovado. SQLite existe para desenvolvimento local, mas não é confirmado como banco de produção. | Arquitetura decide banco após confirmar o recurso na versão instalada e o custo. |
| Transações | RF-09, RF-10, RF-12, RF-13, RF-24, RF-14 | Documentado | https://laravel.com/rust/docs/database#transactions | Transações, deadlock retries e after-commit existem na documentação 0.x. Uso específico precisa ser confirmado no código gerado. | Usar transações do framework para venda, caixa, estoque e correções que precisam atomizar dados. |
| Filas / jobs | Offline, Pix, NFC-e, impressão, integrações e tarefas duráveis | Documentado | https://laravel.com/rust/docs/queues | Drivers database, Redis, SQS e cloud são documentados, com features opcionais. Recurso específico ainda não confirmado contra o projeto instalado. | Usar fila database ou Redis na arquitetura; escolher fornecedor depois. Não usar fila antes da Fase 0. |
| Workers e retry | Operações pendentes e integrações | Documentado | https://laravel.com/rust/docs/queues#retries-and-timeouts ; https://laravel.com/rust/docs/queues#running-the-worker | O framework permite retries, timeout, jobs, batches e failed jobs. Configuração exata depende da versão instalada e do ambiente. | Adiar integração real; usar sandbox e worker apenas após Gate 4 e Fase 0. |
| Trabalho em segundo plano leve | Atualizações locais e tarefas não críticas | Não verificado | https://laravel.com/rust/docs/tasks | Embora a página descreva `task::background`, nenhuma confirmação foi feita contra o projeto instalado e o requisito não pode depender dessa API sem projeto gerado. Tarefas não persistidas não sobrevivem reinício e não são retry. | Usar fila persistente para trabalho confiável; não decidir `task::background` até criar e verificar o projeto. |
| Tempo real / WebSockets | RNF-14; PDV, cozinha e cardápio digital | Documentado com ressalva | https://laravel.com/rust/docs/broadcasting ; https://laravel.com/rust/docs/websockets ; https://laravel.com/rust/docs/inertia ; https://laravel.com/cloud/docs/resources/websockets ; https://laravel.com/cloud/docs/pricing | Reverb e Laravel Echo estão documentados, com canais públicos, privados e presence. A documentação indica `reverb:start` para desenvolvimento local e recomenda Reverb gerenciado no Laravel Cloud em produção; não confirma que o binário pode operar em produção como instalação própria. O serviço gerenciado tem: 100 conexões/US$ 5/mês, 200/US$ 10/mês, 500/US$ 25/mês, 2.000/US$ 100/mês e 5.000/US$ 200/mês, com limites de mensagens e 10 KB por mensagem. Custos de app, banco, fila e compute são adicionais. | Fase 0 usa sandbox local; produção permanece Não verificado quanto à opção de auto-hospedagem e só adota Reverb gerenciado após decidir capacidade e custo. |
| Broadcasting de eventos | Cozinha, cardápio e status de pedidos | Documentado | https://laravel.com/rust/docs/broadcasting | Eventos broadcast podem ir por fila ou imediatamente. Privacidade exige payload limitado e autorização de canal. | Usar canais privados e fila; não enviar dados sensíveis no payload. |
| Inertia | Frontend full-stack | Documentado | https://laravel.com/rust/docs/inertia ; https://laravel.com/rust/docs/inertia#testing-pages | Feature `inertia` é documentada como habilitada por padrão. React, TypeScript, Tailwind e Vite são confirmados na documentação fornecida, mas não contra código instalado. | Usar Inertia do projeto padrão do Laravel Rust; não adotar Vue/Svelte por padrão. |
| Geração de tipos TypeScript das props | Contratos React/Rust | Não verificado | https://laravel.com/rust/docs/inertia | A geração automática de tipos TypeScript a partir de structs Rust não foi confirmada pela página consultada nem contra o projeto instalado. | Escrever tipos React correspondentes manualmente e protegê-los por testes de props. |
| Validação tipada | Todos os RF com entrada e permissões | Documentado | https://laravel.com/rust/docs/validation | Structs `Valid<T>`, validação por atributos, regras de banco, autorização de formulário e validação aninhada são documentados. Não verificado no código instalado. | Usar tipos de entrada tipados do framework e regras na borda/serviços. |
| Políticas / autorização | P-01 a P-05 e matriz de permissões | Documentado | https://laravel.com/rust/docs/authorization | Políticas `#[policy]`, métodos síncronos/assíncronos e autorização de formulários são documentados. Não foi confirmado no projeto real. | Implementar políticas por entidade depois da criação do projeto; autorização nunca fica só no frontend. |
| Testes de integração | RNFs e fases | Documentado | https://laravel.com/rust/docs/testing | `#[laravel::test]`, test client sem porta HTTP, assertions Inertia, banco isolado e fakes são documentados. Não existe código no projeto. | Usar o test client da versão instalada e `refresh_database`; não criar framework paralelo de teste. |
| Teste de isolamento entre lojas | RNF-02 | Documentado com ressalva e provado no projeto de prova | https://laravel.com/rust/docs/database#transactions ; laravel-rust-prova/tests/tenant_probe_rls.rs | O framework não aplica isolamento de tenant automaticamente; a prova validou isolamento por RLS com `set_config` em transação e falha fechada sem tenant. | Manter filtro central + RLS + testes negativos de cruzamento entre lojas. |
| Agendamento de tarefas | Backup, limpeza, relatórios e filas | Documentado | https://laravel.com/rust/docs/scheduling | Scheduler, cron, tasks and jobs são documentados. A necessidade exata ainda não foi aprovada como parte do núcleo. | Usar somente tarefas confirmadas pelo PRD; backup e limpeza podem ser agendados na infraestrutura. |
| Armazenamento de arquivos | Documentos fiscais, XML e anexos futuros | Documentado | https://laravel.com/rust/docs/filesystem | Discos local, público, S3, Cloud Object Storage e read-through são documentados. Página específica foi confirmada. XML/fiscal pode exigir disco privado. | Usar disco privado padrão ou S3 compatível; não inventar armazenamento público para documentos fiscais. |
| Upload de arquivos | Avatar e anexos futuros | Documentado | https://laravel.com/rust/docs/filesystem ; https://laravel.com/rust/docs/validation | `UploadedFile`, validação, `.store`, `.store_as`, streaming e storage fakes estão documentados. | Exigir validação de conteúdo e tamanho antes do armazenamento. |
| Arquivo fiscal / XML | RF-14 | Não verificado | https://laravel.com/rust/docs/filesystem | A página confirma armazenamento, mas não confirma convenção fiscal, retenção, assinatura ou nomenclatura para XML/NFC-e contra o projeto instalado. | Definir política na arquitetura e armazenar XML em disco privado por adaptador fiscal substituível. |
| Teste e fake de filas | Fase 0 e operação offline | Documentado | https://laravel.com/rust/docs/queues#testing | `queue::fake`, teste de jobs, chains e batches são documentados. | Usar fakes em testes unitários e integração em queue worker real na Fase 0. |
| Feature flags | Não necessário no MVP confirmado | Não verificado | https://laravel.com/rust/docs/feature-flags | A página específica não foi consultada nesta rodada e não há requisito confirmado no PRD. | Não adotar sem requisito confirmado. |
| OpenAPI / geração de API | Não requerido pelo PRD | Não verificado | Índice oficial não confirmou uma seção específica nesta rodada | Não existe consumidor externo ou requisito confirmado para API JSON/OpenAPI no PRD. | Não criar API JSON ou OpenAPI nesta etapa. |
| Durable Workflows | Não requerido pelo MVP confirmado | Não verificado | https://laravel.com/rust/docs/workflows | A página específica não foi consultada nesta rodada e não existe requisito confirmado para workflows duráveis. | Não usar como solução para fila/offline; usar jobs idempotentes até haver requisito. |
| Cache | Sessão, fila e locks | Documentado e provado no projeto de prova | https://laravel.com/rust/docs/cache ; comandos `cache:*` do binário | O binário gerado expõe `cache:clear` e `cache:prune`; em testes, o projeto usa store em memória por ambiente. | Definir driver compartilhado para produção de acordo com arquitetura final. |
| E-mail | RF-19 (convite de usuário) e RNF-12 (recuperação de senha) | Documentado | https://laravel.com/rust/docs/mail ; https://laravel.com/rust/docs/notifications | A página de Mail confirma Resend, Amazon SES, log, templates, fila, anexos e notificação por email. A página de Notifications confirma email como canal do mesmo evento. O requisito não depende de RF-20. A Fase 2 depende de entrega de convites e recuperação de senha. | Usar transporte log em desenvolvimento; escolher provedor e confirmar credenciais antes da produção da Fase 2. |
| Notificações | RF-19 e RNF-12 | Documentado | https://laravel.com/rust/docs/notifications | Notifications confirma canais mail, SMS, Slack e canais customizados. Os requisitos do MVP usam inicialmente email; SMS e Slack não são parte confirmada do núcleo. | Não adicionar canais não confirmados. Fase 2 bloqueia para convites e recuperação de senha. |
| Cliente HTTP externo | RF-14 NFC-e e RF-11 Pix/link | Documentado | https://laravel.com/rust/docs/http-client | O cliente HTTP documenta GET/POST, JSON, autenticação, bearer/API key, timeout, retry, total_timeout, headers, streams e fakes para testes. Contra o projeto ainda não instalado, a API exata não foi compilada. | Usar o cliente HTTP do framework por adaptadores substituíveis fiscais e de pagamento. |
| Recebimento de webhooks | RF-11, RF-14 e integrações futuras | Não verificado | Nenhuma página oficial específica de recebimento de webhook ou verificação de assinatura foi encontrada nesta consulta | HTTP Client documenta chamadas externas e retries, mas não confirma mecanismo específico para receber requisições nem verificar assinatura; não inferir suporte nativo. | Não implementar webhook até a página específica e a versão instalada serem verificadas. Exigir assinatura HMAC/protocolo do provedor, segredo por loja, rejeição de replay e idempotência na implementação. |
| Hash de senha | RNF-12 | Documentado | https://laravel.com/rust/docs/hashing | bcrypt é documentado com custo configurável, `PasswordHash`, `Password` redigido em logs e rehash por login. Uso exato ainda não foi compilado no projeto. | Usar bcrypt para senhas por meio do mecanismo padrão do projeto criado na Fase 0. |
| Criptografia de dados sensíveis | Certificado digital por loja e integrações sensíveis | Documentado | https://laravel.com/rust/docs/encryption | AES-256 e MAC são documentados; `Encrypted<T>` pode cifrar campos model, mas o projeto ainda não existe e o esquema real não foi criado. Rotação exige `APP_PREVIOUS_KEYS` e recriptografia de linhas existentes. | Armazenar certificado/segredo sensível em campo criptografado e manter backup seguro da chave, política de rotação e recuperação. |
| Rate limiting no login | RNF-12 | Documentado | https://laravel.com/rust/docs/rate-limiting | A página documenta contagem separada por email/IP, cache persistente em produção, reset após sucesso e resposta 429; o exemplo permite 5 falhas por minuto. O limite final e o projeto instalado ainda não estão confirmados. | Bloquear tentativas excessivas no servidor antes da Fase 2; definir limite final e cache compartilhado na arquitetura. |
| Escopo global por loja / tenant | RNF-02 e todas as entidades multi-loja | Não verificado | https://laravel.com/rust/docs/context ; nenhuma página confirmou isolamento automático | Context mantém dados do tenant em requisições, jobs e logs, mas não aplica automaticamente `tenant_id` aos filtros de banco nem substitui políticas. | Implementar filtro global centralizado e políticas por entidade; testes obrigatórios devem tentar acessar dados de outra loja e rejeitá-los. |
| Localização pt-BR | Interface, mensagens, datas e moeda | Não verificado | Nenhuma página oficial de localização pt-BR foi encontrada nesta consulta | Validação aceita formatos customizados e tipos Decimal/Data são documentados, mas isso não confirma traduções pt-BR, moeda BRL, formatos brasileiros ou mensagens localizadas contra o projeto instalado. | Não afirmar suporte pt-BR nativo; implementar adapter/localização pt-BR explícito e testar moeda, datas e mensagens na Fase correspondente. |
| PWA instalável e service worker | RNF-15, RNF-16 | Confirmado no projeto de prova | https://laravel.com/rust/docs/inertia ; laravel-rust-prova/vite.config.ts ; laravel-rust-prova/resources/js/pwa.ts ; docs/provas/service-worker.md | A configuração final usa `navigateFallback: null`, `sw.js` na raiz (`public/sw.js`), cache de navegação HTML com `NetworkFirst` e respostas `X-Inertia` sem cache. A prova de recarga offline da rota `/` passou 3/3 com `fromServiceWorker=true`; o teste de mudança de versão com fila pendente também passou 3/3. | Tratar como baseline aprovado. Em Fase 9, executar validações não bloqueantes: Safari/Firefox, SW em espera e PDV real com IndexedDB. |

## Evidências da Etapa A (2026-12-07)

| Item da etapa | Resultado | Evidência |
|---|---|---|
| RLS com `set_config` em transação usando ORM/framework | Confirmado | Testes em `laravel-rust-prova/tests/tenant_probe_rls.rs`: leitura isolada, bloqueio de escrita cruzada, falha sem tenant, não herança entre transações no pool 1 conexão. |
| Bind parametrizado no `db::query!` | Confirmado | Documentação oficial: "The macro binds each one as a query parameter, so a variable can never inject SQL" em https://laravel.com/rust/docs/database (seção Running queries). |
| Duas conexões com papéis distintos | Confirmado | Teste `framework_aceita_duas_conexoes_com_papeis_distintos` valida `current_user` em conexão default (`sl_app_probe`) e nomeada (`sl_platform_probe`). |
| URL do banco em variável de ambiente | Confirmado | Projeto de prova usa `DATABASE_URL` e `PLATFORM_DATABASE_URL` em `.env`; teste não hardcode credencial. |

## Restrições para a arquitetura

- A implementação deve considerar migrations como somente de avanço. Não haverá `down` ou rollback de esquema do framework. Após uma migration entrar em produção, alteração ou correção ocorrerá em uma nova migration forward-only.
- Antes de aplicar migration em produção, deve existir backup restaurável concluído e plano de correção contendo uma nova migration reversível pelo fluxo de dados, quando aplicável, além da estratégia de recuperação do banco. Não presumir que uma migration pode ser revertida.

## Recursos não confirmados ou pendentes

Atualizado em 2026-12-07, ao fechar o Gate 4.

Confirmados desde a primeira versão desta lista:
- Versão do framework: Laravel for Rust 0.2.0 (`laravel-rust` 0.2 no `Cargo.toml` da prova). No sistema real a versão fica fixada com `=0.2.0`.
- Rust mínimo 1.99 (`rust-version` do projeto gerado); ativo 1.100.1.
- Estrutura gerada, driver PostgreSQL (`database-postgres`), fila em banco, cache em banco e CSRF: confirmados no projeto de prova.
- RLS com `set_config` em transação, duas conexões com papéis distintos e PWA/atualização: confirmados no projeto de prova.

Ainda a confirmar no projeto real, na história que primeiro usar o recurso (regra de validação documental):
- Autenticação por sessão, bloqueio por tentativas e políticas (Fase 0 e Fase 2).
- Implementação real de Reverb/Broadcasting (Fase 4, cozinha), com Reverb local; produção depende da D-05.
- Storage privado (Fase 13, adiada).
- Agendamento (quando houver tarefa agendada aprovada).
- Geração de tipos das props: segue manual (arquitetura, seção 3).
- Deploy recomendado pela versão instalada: depende da Q-07 (hospedagem, adiada).

## Próximas alternativas para recursos não confirmados

| Recurso | Alternativa 1 | Alternativa 2 | Alternativa 3 |
|---|---|---|---|
| Laravel Rust não instalado | Criar projeto pela versão oficial na Fase 0, fixando versão | Usar documentação 0.x como mapa provisório | Não implementar enquanto não houver confirmação |
| Versão ou API do framework muda | Adiar recurso dependente | Implementar atrás de interface Rust substituível | Simplificar ou cortar recurso não essencial |
| Reverb não confirmado no projeto instalado | Usar polling/Inertia refetch | Adotar Reverb/Reverb Cloud | Adiar tempo real para fase posterior |
| Fila não confirmada no projeto instalado | Usar fila database | Usar Redis | Adiar integração externa que exige worker |
| Storage não confirmado no projeto instalado | Usar disco local | Usar S3 | Usar Laravel Cloud Object Storage |
| Migrations não confirmadas no projeto instalado | Usar migrations do framework | Usar banco em ambiente local diferente | Adiar migrações não essenciais até projeto criado |

## Mudanças por versão

| Data | De → para | O que mudou que nos afeta | História de atualização |
|---|---|---|---|
| 2026-12-07 | Projeto não instalado → sem versão fixada | A matriz usa somente documentação oficial 0.x e não valida código real | Revalidar ao criar o projeto na Fase 0 |

## Resultado da prova descartável solicitada

Projeto temporário: `/tmp/sistema-lancheiro-capacidades`.
Diretório após a conclusão ou falha: removido integralmente.
Nenhum código temporário foi copiado para o repositório real.

| Prova | Resultado |
|---|---|
| Ambiente de ferramentas | Confirmado: Laravel CLI 0.5.2, cargo 1.100.1, rustc 1.100.1 e npm 11.21.3 |
| Versão exata do framework no projeto | Confirmado: Laravel for Rust 0.2.0; laravel-rust 0.2 no Cargo.toml; rust-version 1.99 |
| Criação e limpeza em `/tmp` | Confirmado: projeto criado e removido |
| Matriz linha por linha contra projeto gerado | Parcial nesta rodada. **Superado em 2026-12-07:** confirmado depois em `laravel-rust-prova/` (ver "Evidências da Etapa A" acima e `docs/provas/service-worker.md`). Registro original: recursos básicos confirmados; recursos dependentes de RLS, PWA e atualização não confirmados |
| Build Vite | Confirmado: `npm run build` passou; 646 módulos transformados; manifest.json e assets gerados |
| Compilação Rust | Confirmado: `cargo check` passou |
| Comandos gerados | Confirmado: cache, db, feature, key, migrations, queue, route, schema, schedule e workflow existem |
| CSRF | Confirmado no código gerado: `PreventRequestForgery` existe e a rota exclui CSRF explicitamente em `src/routes/web.rs` |
| Cache | Confirmado no código gerado: cache database configurado, tabela criada por migration e comandos cache:* disponíveis |
| Service worker no build do Vite | **Superado em 2026-12-07:** confirmado depois em `laravel-rust-prova/` (ver "Evidências da Etapa A" acima e `docs/provas/service-worker.md`). Registro original: Não confirmado: build gerou assets e manifest.json do Vite, mas nenhum service worker, PWA manifest, Workbox ou plugin PWA |
| Tratamento de mudança de versão pelo Inertia | **Superado em 2026-12-07:** confirmado depois em `laravel-rust-prova/` (ver "Evidências da Etapa A" acima e `docs/provas/service-worker.md`). Registro original: Não confirmado: o gerado usa Inertia e Laravel Vite refresh, mas não demonstra espera por fila vazia antes de reload |
| `set_config` com ORM e RLS dentro de transação | **Superado em 2026-12-07:** confirmado depois em `laravel-rust-prova/` (ver "Evidências da Etapa A" acima e `docs/provas/service-worker.md`). Registro original: Não confirmado: não apareceu API confirmada no código/pacote; a tentativa PostgreSQL parou na autenticação |
| Duas conexões com papéis diferentes de banco | **Superado em 2026-12-07:** confirmado depois em `laravel-rust-prova/` (ver "Evidências da Etapa A" acima e `docs/provas/service-worker.md`). Registro original: Não confirmado: `psql -U postgres` recebeu Peer authentication failed; nenhum papel foi criado para contornar |

Falha que encerrou as provas: `psql -U postgres -d postgres` recebeu Peer authentication failed. Nenhum banco, papel ou configuração foi criado para contornar.

Diretório temporário removido. Nenhum código temporário entrou no repositório.

## Resultado da terceira prova descartável

- Projeto temporário criado em `/tmp/sistema-lancheiro-capacidades` e removido.
- Conexão TCP confirmada com o papel `lancheiro_dev` no banco `lancheiro_prova`.
- Laravel CLI 0.5.2, Laravel for Rust 0.2.0, Cargo 1.100.1, Rust 1.100.1 e npm 11.21.3 confirmados.
- `npm run build` passou.
- `cargo check` passou.
- CSRF confirmado no código gerado: `PreventRequestForgery` existe e `src/routes/web.rs` exclui CSRF explicitamente no fallback.
- Cache confirmado no gerado: cache database configurado, migration cria tabelas e comandos `cache:*` existem.
- (Superado em 2026-12-07; ver `docs/provas/service-worker.md`.) PWA/service worker não confirmado nesta rodada: nenhum plugin PWA, service worker ou manifest PWA apareceu no projeto gerado/build.
- (Superado em 2026-12-07; ver `docs/provas/service-worker.md`, seção 5.) Inertia não confirmou espera por fila vazia antes de reload: o projeto usa Laravel Vite refresh e `router.reload()` no bootstrap.

Falha encerrante da prova RLS:

```text
ERROR: new row violates row-level security policy for table sl_tenant_probe
```

A preparação criou a tabela com FORCE RLS e tentou inserir dados sem tenant definido pelo owner da tabela. Isso confirmou que consulta sem tenant definido falha fechada antes das operações A/B. Como a preparação já violou RLS, a prova não continuou para leitura, escrita errada, update/delete e duas conexões.

Limpeza registrada:

```text
DROP TABLE
DROP ROLE
DROP ROLE
```

Tabelas/papéis removidos: `sl_tenant_probe`, `sl_app_probe`, `sl_platform_probe`. Nenhum código temporário entrou no repositório e nenhuma senha foi escrita nele.
