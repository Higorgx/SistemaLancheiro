# Laravel Rust

O backend usa exclusivamente o Laravel Rust: o framework da Laravel escrito nativamente em Rust.

- Documentação oficial: https://laravel.com/rust/docs
- Página do framework: https://laravel.com/rust
- Anúncio: https://laravel.com/blog/introducing-laravel-for-rust

**Não é** Laravel PHP. **Não é** uma aplicação Laravel PHP com serviços auxiliares em Rust. O backend inteiro é Rust, com o Laravel Rust como framework principal.

## Regra de validação documental

Vale para toda decisão de arquitetura e para toda linha de código que toque o framework. Este arquivo, inclusive, está sujeito a ela.

1. **Antes de implementar qualquer funcionalidade, consulte a documentação oficial:** https://laravel.com/rust/docs.
2. **Confirme API, sintaxe, configuração e exemplos na versão atual do framework**, que é a versão instalada no projeto.
3. **Não presuma que funcionalidades do Laravel PHP existem no Laravel Rust.**
4. **Resumos anteriores, exemplos de terceiros e conhecimento geral não confirmam nada.** Isso inclui as seções 2 e 3 deste arquivo, respostas de outros assistentes e o que você "lembra" do framework. Servem de mapa para saber onde procurar.
5. **O que não estiver documentado é "não confirmado", não "inexistente".** Não afirme que um recurso não existe porque você não o encontrou; diga onde procurou e que não achou.
6. **Consulte também o código real do projeto:** `Cargo.toml`, `package.json`, arquivos de configuração e as implementações que já existem. O projeto gerado pelo próprio framework é a melhor amostra de como as coisas são feitas na versão instalada.
7. **Em caso de divergência, vale a documentação da versão instalada e o código efetivamente em uso**, nesta ordem de confiança: comportamento observado no projeto e código da versão instalada; documentação oficial dessa versão; este arquivo; qualquer outra fonte. Registre a divergência em `docs/erros.md`.

O comportamento esperado é investigar antes de assumir e validar antes de implementar. Sem acesso à documentação (sem web e sem as páginas fornecidas pelo usuário), o trabalho que depende do framework para.

## Como ler este arquivo

Ele tem duas partes com graus de confiança diferentes:

- **Procedimento e regras** (seções 1, 2, 4, 5, 6): valem sempre.
- **Mapa do framework** (seções 2 e 3): vem de dois resumos fornecidos pelo autor da Skill em dezembro de 2026, produzidos por outro assistente a partir da documentação oficial e do repositório do framework. Não foi conferido página a página por quem escreveu este arquivo. Use como mapa para saber o que procurar e onde; **a sintaxe exata, as assinaturas e os comandos são confirmados na documentação oficial da versão em uso antes de escrever código**.

O motivo da cautela: o framework está em beta, e a documentação do próprio projeto avisa que APIs, configurações e convenções podem mudar de forma incompatível antes da versão 1.0. Um detalhe escrito aqui pode ter deixado de valer.

## 1. Consequências de o framework estar em beta

Trate isto como risco de projeto, declarado ao usuário, e não como nota de rodapé:

- Registre no PRD um risco `R-xx` "framework de backend em beta" e peça aceite explícito no Gate 4.
- Fixe a versão exata do framework no `Cargo.toml` e versione o `Cargo.lock`.
- Atualização de versão do framework é uma história própria no plano, com regressão completa, nunca um efeito colateral de outra história.
- Mantenha a regra de negócio em serviços e tipos próprios, com o mínimo de dependência de APIs do framework, para que uma mudança incompatível atinja as bordas (handlers, models) e não o miolo.
- A cada fase, verifique as notas de versão do framework e registre em `docs/laravel-rust-capacidades.md` o que mudou.

## 2. Uso full-stack, pelo caminho padrão do framework

Este método usa o Laravel Rust exatamente como o projeto padrão é criado: backend e frontend no mesmo projeto, com Inertia entregando páginas React compiladas por Vite. Em um framework em beta, o caminho padrão é o mais testado e o mais documentado; cada desvio multiplica o risco.

### As opções de frontend do framework

| Opção | O que é | Uso neste método |
|---|---|---|
| Inertia + React | O que o projeto padrão instala: Inertia, React, TypeScript, Tailwind e Vite Plus | **Padrão desta Skill**, para todas as telas do produto |
| Views + templates | Frontend nativo no servidor: HTML com sintaxe de templates no estilo Jinja (não é Blade); layouts, herança, componentes, laços, condicionais, filtros, escape automático | E-mails, páginas de erro, páginas públicas estáticas |
| Inertia + Vue ou Svelte | Suportados pelo Inertia, com instruções próprias de configuração na documentação; não são o que o projeto padrão traz | Não usados |

Páginas: `/inertia`, `/views`, `/templates`.

### O que se sabe (conferido pelo autor na documentação oficial em dezembro de 2026; reconfirme na versão instalada)

- `laravel new <nome>` cria o projeto (o comando pergunta a linguagem); não há escolha de frontend documentada, e o projeto Rust nasce com React.
- O backend monta as props com a macro `props!` ou com structs serializáveis.
- O exemplo oficial de props declara os tipos TypeScript à mão. Geração automática de tipos a partir das structs Rust não foi encontrada nessa seção: está como não confirmada, e vale reconferir a cada versão. Portanto os tipos das props são mantidos à mão e protegidos por teste (ver `arquitetura.md`).

### Regras

- As rotas de produto ficam no arquivo de rotas web (`web.rs`, segundo o resumo: sessão, cookies, proteção CSRF e Inertia).
- Os handlers de tela retornam páginas Inertia com props. As páginas ficam em `resources/js/pages/`.
- Não troque nem reconfigure o que o projeto padrão traz (adaptador, plugin do Vite, ponto de entrada) sem um requisito que obrigue; se obrigar, registre em `docs/decisoes.md`.
- A autenticação usa o mecanismo padrão das rotas web. Confirme os detalhes na página de autenticação.
- Rotas de API (`api.rs`, sem sessão, prefixo `/api`) só existem quando há consumidor externo ao próprio frontend. Ver `arquitetura.md`.

Detalhes do lado React em `react-frontend.md`.

## 3. Mapa do framework (resumo de segunda mão; confirme na documentação)

### Base técnica

Axum (HTTP e roteamento), Tokio (runtime assíncrono), SQLx (banco de dados), Inertia (ligação entre backend e páginas) e Vite (compilação do frontend).

### Estrutura de diretórios

| Caminho | Responsabilidade |
|---|---|
| `Cargo.toml` | Dependências, features e configuração Rust |
| `src/main.rs` | Ponto de entrada |
| `src/lib.rs` | Declaração dos módulos da aplicação |
| `src/app.rs` | Configuração, serviços, rotas e middlewares |
| `src/routes/` | Definição das rotas HTTP (`web.rs`, `api.rs`) |
| `src/http/handlers/` | Tratamento das requisições |
| `src/http/middleware/` | Middlewares |
| `src/models/` | Models |
| `src/services/` | Serviços e regras reutilizáveis |
| `src/config/` | Configurações |
| `src/jobs/` | Jobs de fila |
| `src/events/`, `src/listeners/` | Eventos e tratamentos |
| `database/migrations/`, `database/seeders/` | Esquema e dados iniciais |
| `tests/` | Testes |
| `resources/` | Frontend: `js/` (código), `js/pages/` (páginas), `views/` (documento HTML principal), `css/` (estilos) |

Em Rust, criar um arquivo não o inclui na compilação: todo módulo novo precisa ser declarado (em `src/lib.rs` ou no módulo pai), seguindo a organização dos módulos existentes. Um arquivo esquecido não gera erro; simplesmente não existe para o compilador.

Página: `/structure`.

### Ciclo de vida

Inicialização: leitura de ambiente e configuração → registro dos service providers → registro de serviços, rotas e middlewares → boot → aplicação pronta.

Requisição: kernel HTTP → middlewares globais → roteamento → middlewares da rota → handler → resposta → middlewares na ordem inversa.

Página: `/lifecycle`.

### Componentes

| Componente | O que o resumo informa | Página |
|---|---|---|
| Routing | Métodos, caminhos e handlers; grupos, prefixos, parâmetros, rotas de recurso e middleware por rota. Organize por recurso, não em um arquivo único | `/routing` |
| Handlers | Funções assíncronas em `src/http/handlers/`, uma por operação: recebem parâmetros e dependências, orquestram, retornam resposta | `/handlers` |
| Service Container | Injeção de dependência; o resumo cita os atributos `#[singleton]` e `#[bind]` e o extrator `Inject<T>`, e a troca de implementações em testes | `/container` |
| Middleware | Autenticação, autorização, logging, cabeçalhos, CORS, CSRF | `/middleware` |
| Validation | Structs de entrada com regras por atributo; o handler recebe o dado já validado e tipado. Regras para strings, números, datas, formatos, arquivos e existência no banco | `/validation` |
| Banco de dados | Via SQLx. O resumo cita suporte a PostgreSQL, MySQL, MariaDB e SQLite | `/database` |
| Models | Structs anotadas com `#[model]`; consulta, criação, atualização, exclusão e relacionamentos tipados | `/models` |
| Query Builder | Consultas encadeadas e parametrizadas | `/queries` |
| SQL direto | Disponível para consultas que pedem controle; use com justificativa | `/database` |
| Tarefas e concorrência | Módulo `laravel::task`: o resumo cita `task::try_join!` (operações independentes em paralelo) e `task::background` (tarefa leve em segundo plano, sem fila). Prefira esses helpers a `tokio::spawn`, porque propagam o contexto da aplicação e o tracing | `/tasks` |
| Queues e jobs | Processamento por workers separados, com nova tentativa e controle de falha | `/queues` |
| Testes | Atributo `#[laravel::test]`: requisições pelo fluxo real de rotas, middleware e handlers, sem abrir porta HTTP; verificação de status, JSON, validação, banco, autenticação e serviços substituídos | `/testing` |
| Inertia | O handler retorna uma página com props (macro `props!` ou struct serializável); React por padrão | `/inertia` |
| Views e templates | HTML no servidor com templates no estilo Jinja | `/views`, `/templates` |
| Autenticação | Citada como seção da documentação, sem detalhes no resumo | procurar no índice |

As páginas são relativas a `https://laravel.com/rust/docs`.

### Como escolher entre os mecanismos

- **Acesso a dados:** model para entidades e relacionamentos; query builder para consultas específicas sem comportamento de entidade; SQL direto com justificativa registrada. Sempre parametrizado. Transação quando várias operações precisam valer juntas. Paginação ou lotes para volumes grandes.
- **Trabalho assíncrono:** `try_join` quando as operações são independentes e a resposta precisa de todas; tarefa em segundo plano quando é leve e pode se perder em uma reinicialização; fila quando precisa sobreviver a falha, repetir ou rodar fora do processo web.
- **Lógica:** handler orquestra e monta as props; regra de negócio fica em serviço; comportamento transversal vai para middleware; a página React apresenta.

### Comandos citados no resumo

| Objetivo | Comando |
|---|---|
| Criar projeto | `laravel new <nome>` |
| Ambiente de desenvolvimento | `laravel dev` |
| Executar migrations | `laravel migrate` |
| Listar rotas | `laravel route:list` |
| Listar comandos | `laravel list` |
| Testes | `cargo test` |
| Verificar frontend | `npm run check` |
| Corrigir formatação e lint | `npm run check:fix` |
| Compilar frontend | `npm run build` |
| Execução em release | `cargo run --release` |

Rode `laravel list` no projeto e leia os scripts do `package.json` para ver o que a versão instalada realmente oferece; é a forma mais rápida de confirmar esta tabela.

### O que o resumo não cobre

Sem informação, portanto a verificar do zero: mecanismos de autenticação e de autorização (políticas), dados compartilhados e mensagens de retorno no Inertia, Durable Workflows, broadcasting e WebSockets, geração de OpenAPI ou de tipos, armazenamento de arquivos, envio de e-mail e notificações, cache, agendamento de tarefas, recomendações de deploy.

## 4. Procedimento de verificação (obrigatório antes do Gate 4)

1. **Abra a documentação oficial do Laravel Rust** em https://laravel.com/rust/docs e consulte as páginas dos recursos exigidos pelos requisitos.
2. **Procure instruções oficiais para agentes de IA**, documentação para VS Code/Copilot ou Skills Laravel Rust publicadas pela Laravel. Se existirem, prevalecem sobre resumos desta Skill.
3. **Crie um projeto descartável do Laravel Rust antes de fechar a arquitetura.** Use `laravel new` em pasta temporária separada do repositório do produto. Não implemente regra de negócio nesse projeto. O objetivo é verificar o projeto padrão da versão escolhida, não iniciar o produto antes do gate.
4. **Inspecione a prova descartável:** leia `Cargo.toml`, `Cargo.lock`, `package.json`, a árvore de módulos, o gerador de projeto e as implementações geradas. Rode o mínimo necessário para testar recursos críticos da arquitetura.
5. **Teste recursos que não podem depender de suposição.** Para PostgreSQL com RLS, prove que models e query builder permitem abrir transação, executar `set_config('app.current_tenant_id', $1, true)` como parâmetro, manter o tenant durante a transação e isolar leitura e escrita. Para outro recurso crítico, confirme o mecanismo na versão instalada e no projeto gerado.
6. **Registre a versão confirmada no projeto descartável.** Guarde versão do framework, versão mínima do Rust, documentação consultada em data determinada e resultados dos testes. Essa etapa resolve o ciclo em que a matriz não podia ser fechada até existir o projeto da Fase 0.
7. **Transfira somente o necessário ao projeto real.** Fixe a mesma versão no `Cargo.toml`, versione `Cargo.lock` e não copie código descartável apenas por conveniência.
8. **Monte ou atualize a matriz de capacidades** em `docs/laravel-rust-capacidades.md`. Nenhum recurso necessário pode permanecer `Não verificado`, `Anunciado` ou `Não confirmado` sem decisão `[D]` aprovada pelo usuário.
9. **Cruze requisitos com capacidades.** Para cada requisito que depende do framework, registre recurso, estado, página consultada, decisão e alternativa.
10. **Leve recursos não confirmados ao usuário.** Só adie, simplifique, corte ou implemente atrás de interface substituível após decisão `[D]` explícita.
11. **Registre convenções confirmadas** em `docs/arquitetura.md`, com link da documentação e prova observada no projeto gerado. Divergência vale contra resumos anteriores desta Skill.

Se não houver acesso à documentação ou ao projeto descartável, pare antes de fechar a arquitetura. Registrar a versão como pendência não substitui esta verificação.

## 5. Quando o recurso não está confirmado ou não está pronto

Leve ao usuário as opções, com custo e risco, e registre a escolha como `[D]`:

1. **Adiar a funcionalidade** e reavaliar em fase posterior.
2. **Implementar com o ecossistema Rust** (o framework se apoia em Axum, Tokio e SQLx, o que facilita), dentro da aplicação, atrás de uma interface própria, para trocar pelo recurso nativo quando existir. Registre biblioteca, motivo e plano de substituição.
3. **Simplificar o requisito** (por exemplo, atualização periódica no lugar de tempo real).
4. **Cortar do escopo.**

Introduzir Laravel PHP ou outro framework de backend para cobrir a lacuna não é opção deste método.

## 6. Regras para o agente executor

- **Inspecione antes de implementar:** `Cargo.toml`, a árvore de módulos, rotas, handlers, models, serviços e migrations existentes. Siga o padrão que já está no projeto.
- **Confirme na documentação** todo atributo, macro, assinatura ou comando antes do primeiro uso no projeto, e verifique se o recurso está liberado na matriz.
- **Não traga sintaxe do Laravel PHP.** Os conceitos têm nomes parecidos (service container, middleware, models, migrations, queues), a implementação é outra. Não presuma `artisan`, `composer`, Eloquent, facades, Blade nem pacotes do ecossistema PHP. Arquivo `.php`, `composer.json` ou `php artisan` em um projeto deste método é defeito.
- **Não contorne o framework.** Ele é construído sobre Axum, Tokio e SQLx, e um agente que conhece essas bibliotecas tende a usá-las diretamente. Quando o framework oferece o recurso (rotas, validação, models, tarefas), use o recurso dele; ir direto à biblioteca de baixo só nos casos da seção 5, com registro em `docs/decisoes.md`.
- **Respeite o sistema de tipos:** trate `Option` e `Result`; nada de `unwrap()` em caminho de produção; propague erros com contexto.
- **Não bloqueie o runtime assíncrono:** aguarde operações de banco e de rede com `.await`; trabalho pesado de CPU vai para fila ou para o mecanismo que a documentação indicar.
- **Erro de compilação com API do framework:** consulte a documentação antes de tentar variações. Tentativa e erro com nomes prováveis é o caminho mais caro.
- **Teste pelo fluxo real:** cada rota tem testes de sucesso (incluindo a página e as props retornadas), entrada inválida, falta de permissão e erro de regra.
- Se documentação e comportamento divergirem, registre em `docs/erros.md` e avise o usuário na entrega da fase.
