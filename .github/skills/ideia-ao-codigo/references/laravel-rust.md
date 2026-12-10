# Laravel Rust

O backend usa exclusivamente o Laravel Rust: o framework da Laravel escrito nativamente em Rust.

- Documentação oficial: https://laravel.com/rust/docs
- Página do framework: https://laravel.com/rust
- Anúncio: https://laravel.com/blog/introducing-laravel-for-rust

**Não é** Laravel PHP. **Não é** uma aplicação Laravel PHP com serviços auxiliares em Rust. O backend inteiro é Rust, com o Laravel Rust como framework principal.

## Regra de validação documental

Vale para toda decisão de arquitetura e para toda linha de código que toque o framework. Este arquivo também está sujeito a ela.

1. **Antes de usar um recurso, leia a documentação da versão instalada.** O crate `laravel-rust` traz a documentação completa em Markdown da versão exata; o projeto criado por `laravel new` traz em `.agents/skills/` as Skills oficiais para agentes, e `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` mostra onde a documentação está. Sem projeto ainda, use https://laravel.com/rust/docs.
2. **Confirme API, sintaxe e configuração na versão instalada**, não na mais recente do site.
3. **Não presuma que um recurso do Laravel PHP existe no Laravel Rust.**
4. **Resumos, exemplos de terceiros e conhecimento geral não confirmam nada.** Isso inclui a seção 3 deste arquivo e o que você "lembra" do framework. Servem de mapa.
5. **O que não foi encontrado é "não confirmado", não "inexistente".** Diga onde procurou.
6. **Leia o código real do projeto:** `Cargo.toml`, `package.json`, configuração e as implementações existentes. O projeto gerado pelo framework é a melhor amostra da versão instalada.
7. **Na divergência, a ordem de confiança é:** comportamento observado no projeto; documentação da versão instalada; Skills oficiais em `.agents/skills/`; este arquivo; qualquer outra fonte. Registre a divergência em `docs/erros.md`.

Sem acesso à documentação, o trabalho que depende do framework para.

## Como ler este arquivo

Ele tem duas partes com graus de confiança diferentes:

- **Procedimento e regras** (seções 1, 2, 4, 5, 6): valem sempre.
- **Mapa do framework** (seção 3): vem de um resumo da documentação fornecido pelo autor da Skill em dezembro de 2026, produzido por outro assistente a partir da documentação oficial. Não foi conferido página a página por quem escreveu este arquivo. Use como mapa para saber o que procurar e onde; **a sintaxe exata, as assinaturas e os comandos são confirmados na documentação oficial da versão em uso antes de escrever código**.

O motivo da cautela: o framework está em beta, e a documentação do próprio projeto avisa que APIs, configurações e convenções podem mudar de forma incompatível antes da versão 1.0. Um detalhe escrito aqui pode ter deixado de valer.

## 1. Consequências de o framework estar em beta

Trate isto como risco de projeto, declarado ao usuário, e não como nota de rodapé:

- Registre no PRD um risco `R-xx` "framework de backend em beta" e peça aceite explícito no Gate 4.
- Fixe a versão exata do framework no `Cargo.toml` e versione o `Cargo.lock`.
- Atualização de versão do framework é uma história própria no plano, com regressão completa, nunca um efeito colateral de outra história.
- Mantenha a regra de negócio em serviços e tipos próprios, com o mínimo de dependência de APIs do framework, para que uma mudança incompatível atinja as bordas (handlers, models) e não o miolo.
- A cada fase, verifique as notas de versão do framework e registre em `docs/laravel-rust-capacidades.md` o que mudou.

## 2. Uso full-stack, pelo caminho padrão do framework

Este método usa o Laravel Rust como ele foi desenhado: backend e frontend no mesmo projeto, com Inertia entregando páginas React compiladas por Vite. Em um framework em beta, o caminho padrão é o mais testado e o mais documentado; desviar dele multiplica o risco.

- As rotas de produto ficam no arquivo de rotas web (`web.rs`, segundo o resumo: sessão, cookies, proteção CSRF e Inertia).
- Os handlers de tela retornam páginas Inertia com props. As páginas ficam em `resources/js/pages/`.
- O frontend usa **React** entre as opções que o Inertia do framework oferece. Confirme na documentação como escolher React ao criar o projeto e o que já vem configurado (TypeScript, Tailwind).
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
| `src/<dominio>.rs` | Regra de negócio por domínio (`caixa.rs`, `estoque.rs`), sem pasta `services/` genérica: o `AGENTS.md` gerado pelo framework pede organização por domínio e proíbe camadas especulativas |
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
| Inertia | O handler retorna uma página com props; páginas em React, Vue ou Svelte (aqui, React) | `/inertia` |
| Autenticação | Citada como seção da documentação, sem detalhes no resumo | procurar no índice |

As páginas são relativas a `https://laravel.com/rust/docs`.

### Como escolher entre os mecanismos

- **Acesso a dados:** model para entidades e relacionamentos; query builder para consultas específicas sem comportamento de entidade; SQL direto com justificativa registrada. Sempre parametrizado. Transação quando várias operações precisam valer juntas. Paginação ou lotes para volumes grandes.
- **Trabalho assíncrono:** `try_join` quando as operações são independentes e a resposta precisa de todas; tarefa em segundo plano quando é leve e pode se perder em uma reinicialização; fila quando precisa sobreviver a falha, repetir ou rodar fora do processo web.
- **Lógica:** handler orquestra e monta as props; regra de negócio fica em serviço; comportamento transversal vai para middleware; a página React apresenta.

### Comandos citados no resumo

| Objetivo | Comando |
|---|---|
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

Sem informação, portanto a verificar do zero: como criar o projeto com React, se TypeScript e Tailwind vêm configurados, se há geração de tipos TypeScript a partir das structs Rust, mecanismos de autenticação e de autorização (políticas), Durable Workflows, broadcasting e WebSockets, geração de OpenAPI ou de tipos, armazenamento de arquivos, envio de e-mail e notificações, cache, agendamento de tarefas, recomendações de deploy.

## 4. Procedimento de verificação (obrigatório antes do Gate 4)

1. **Abra a documentação oficial.** Sem acesso à web, peça ao usuário as páginas necessárias. Sem documentação à vista, a arquitetura do backend não é fechada.
2. **Registre a versão atual do framework**, a versão mínima de Rust e a data da consulta.
3. **Crie um projeto de prova com `laravel new` numa pasta temporária fora do repositório do produto** (no piloto, a prova ficou commitada dentro do repositório: 107 arquivos de lixo). Leia o `Cargo.toml`, o `Cargo.lock`, o `package.json`, o `AGENTS.md`, as Skills oficiais em `.agents/skills/` e a documentação do crate. As Skills oficiais prevalecem sobre a seção 3 em tudo o que for convenção do framework. Prove nele os recursos críticos da arquitetura (no piloto: RLS com o papel da aplicação e o service worker), sem regra de negócio, e registre o resultado em `docs/provas/`. Ao projeto real vai só a versão fixada, nunca código da prova.
4. **Monte a matriz de capacidades** em `docs/laravel-rust-capacidades.md` (modelo em `assets/templates/laravel-rust-capacidades.md`): para cada recurso de que o projeto precisa, estado, link da página, data e limitações.
5. **Cruze a matriz com os requisitos.** Requisito que depende de recurso não confirmado ou incompleto vai ao usuário com as saídas da seção 5.
6. **Registre as convenções confirmadas** em `docs/arquitetura.md`, com link de origem, corrigindo o que divergir da seção 3. É desse registro que os agentes executores trabalham.

Refaça os passos 2 a 4 a cada atualização de versão.

### Estados na matriz

| Estado | Significado | Pode sustentar um requisito? |
|---|---|---|
| Documentado | Tem página de uso na documentação da versão em uso | Sim (com o risco geral de beta já aceito) |
| Documentado com ressalva | A página avisa que é incompleto, instável ou sujeito a mudança próxima | Só com aceite explícito do usuário, registrado como risco |
| Anunciado | Citado no anúncio ou em roteiro, sem documentação de uso | Não |
| Não confirmado | Procurado na documentação e no código da versão instalada, sem encontrar (diga onde procurou) | Não |
| Não verificado | Ainda não consultado (inclui o que só consta da seção 3) | Não |

## 5. Quando o recurso não existe ou não está pronto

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

### Armadilhas vistas no projeto piloto (versão 0.2.0; reconfira na versão em uso)

- A documentação da versão instalada vem dentro do pacote baixado pelo Cargo (pasta `docs` do `laravel-rust` no registro local). Ela vale mais que o site quando as versões diferem.
- Fila, agendador e websocket são processos separados do servidor. Agendador parado não dá erro: a tarefa só não acontece. Em desenvolvimento, um comando sobe todos e reinicia cada um quando o código muda; sem isso, o processo morre ou roda código velho depois da recompilação.
- Os testes de banco do framework rodam numa transação que nunca é confirmada. Uma segunda conexão nomeada não enxerga os dados do teste; no piloto, os testes trocaram de papel dentro da mesma transação (`SET LOCAL ROLE`).
- Rotinas do próprio framework escrevem em tabelas (o logout grava o token de "lembrar de mim"). Com papéis de banco restritos, dê essas permissões e teste com o papel real.
