# Decisões — Sistema Lancheiro
 
Referente ao PRD v1.0 · Arquitetura rascunho 0.2 · 2026-12-07
 
Decisões D-01 a D-04 e D-06 a D-09 estão aprovadas em 2026-12-07. D-05 permanece [A] para fechamento após a Fase 0.
 
## D-01 [D] PostgreSQL como banco principal
 
Decisão proposta: PostgreSQL 18 como banco de produção e desenvolvimento controlado.
 
Motivo: o domínio exige transações para caixa, estoque, venda e efeitos fiscais; chaves estrangeiras e restrições protegem integridade. PostgreSQL oferece RLS, transações robustas e serviço gerenciado no Brasil ou no provedor escolhido.
 
Alternativas descartadas:
- SQLite: adequado a testes locais, não recomendado como banco compartilhado da aplicação SaaS.
- MariaDB/MySQL: não há vantagem suficiente para o MVP que compense retrabalho e incompatibilidade de recursos.
- Banco NoSQL: o modelo é altamente relacional e precisa de transações ACID.
 
Requisitos atendidos: RNF-02, RNF-11, RF-09, RF-10, RF-12, RF-13, RF-24.
 
Aprovador: usuário.
Data: 2026-12-07.
 
## D-02 [D] Isolamento por tenant em duas barreiras
 
Decisão proposta: cada entidade de negócio terá `tenant_id`; toda consulta passará por um ponto único de aplicação e PostgreSQL aplicará RLS como segunda barreira.
 
Motivo: o ponto Rust evita vazamentos por esquecimento, mas RLS impede leitura ou escrita mesmo quando uma consulta futura contorna o repositório central.
 
Alternativas descartadas:
- Apenas filtro em cada query: custo inicial menor, porém frágil e incompatível com RNF-02.
- Banco ou schema por loja: isolamento forte, custo operacional e migração elevados para centenas de lojas.
- RLS apenas: protege o banco, mas não garante mensagens úteis nem centraliza autorização e contexto da aplicação.
 
Requisitos atendidos: RN-01, RNF-02, RNF-03.
 
Aprovador: usuário.
Data: 2026-12-07.
 
## D-03 [D] Sessão web, autorização no backend e rotas JSON técnicas
 
Decisão proposta: usar o mecanismo web padrão do Laravel Rust, com sessão, cookies, CSRF e extratores autenticados. Permissões e políticas serão verificadas em handlers e serviços.
 
Adicionalmente: existe rota JSON autenticada por sessão para consumidores externos ao navegador, incluindo agente de impressão e sincronização local. O Inertia não deixa de ser o mecanismo das páginas; a API JSON é limitada a consumidores técnicos e não expõe contrato público amplo.
 
Motivo: offline exige eventos persistidos e reconciliação controlada pelo servidor. O mesmo backend precisa receber esses eventos sem depender de nova sessão ou novo navegador.
 
Alternativas descartadas:
- JWT no navegador: escopo maior e menor integração com o padrão web.
- Ocultação de botão como única proteção: insuficiente diante de chamadas diretas.
- Inertia como única entrada offline: não atende agente externo nem sincronização em lote.
 
Requisitos atendidos: RF-19, RN-01, RN-03, RF-23, RNF-03, RNF-12, RNF-13.
 
Aprovador: usuário.
Data: 2026-12-07.
 
## D-04 [D] Fila persistente em banco de dados
 
Decisão proposta: recomendar a fila em banco de dados do PostgreSQL para o MVP, sem Redis.
 
Motivo: reduz componentes operacionais, infraestrutura e custo. Impressão, sincronização, e-mail, Pix, NFC-e e notificações podem ser persistidas em banco e processadas por workers separados.
 
Alternativas descartadas:
- Redis como broker: só se o MVP medir latência ou volume que o banco não absorve.
- Redis obrigatório desde o início: custo sem requisito confirmado.
- `task::background`: trabalho não persistido não atende confiabilidade.
 
Requisitos atendidos: RF-11, RF-14, RF-23, RNF-06, RNF-13.
 
Aprovador: usuário.
Data: 2026-12-07.
 
## D-05 [A] Tempo real
 
Decisão proposta: não aprovada até comparar completa a opção gerenciada e a opção própria.
 
A opção gerenciada usa Laravel Cloud com Reverb. Região no Brasil: não verificada nesta arquitetura.
 
A opção própria usa aplicação própria, polling de 2 a 3 segundos e RNF-14 relaxado, sem expectativa de confirmação abaixo de 1 segundo.
 
Motivo: Reverb reduz operação e deve ser medido pelo piloto; polling reduz componentes gerenciados, mas não atende o RNF-14 original com previsibilidade.
 
Alternativas descartadas:
- Reverb auto-hospedado sem prova operacional: não confirmado na versão Laravel Rust.
- Contar clientes públicos do cardápio como conexões Reverb: incorreto, pois o cardápio público usa consulta periódica.
 
Requisitos atendidos: RNF-14.
 
Aprovador: pendente.
Data: pendente.
 
## D-06 [D] Adaptadores substituíveis
 
Decisão proposta: interfaces Rust internas separam o domínio de fiscal, pagamento/link, assinatura, e-mail e impressão.
 
Motivo: os provedores ainda são hipóteses e podem mudar sem atingir caixa, estoque ou venda.
 
Alternativas descartadas:
- SDK de provedor acoplado aos serviços: troca cara e testes dependentes da rede.
- Implementação direta em cada handler: duplicação e ausência de configuração central.
 
Requisitos atendidos: RF-11, RF-14, RF-22, R-02.
 
Aprovador: usuário.
Data: 2026-12-07.
 
## D-07 [D] PDV local-first, limitado à estação de caixa
 
Decisão proposta: o PDV grava primeiro no aparelho e sincroniza depois, com ou sem internet (mesmo caminho de código). A operação sem internet vale somente para a estação de caixa/balcão que já estava autenticada e com caixa aberto. Garçom no celular, cardápio digital, retaguarda e administração exigem conexão. Detalhes na seção 8.
 
Motivo: é o que torna viável o RF-23 com Inertia e garante a resposta em menos de 200 ms (RNF-07), sem transformar o sistema inteiro em aplicação offline.
 
Alternativas descartadas:
- Offline em todas as telas: custo alto e conflitos difíceis para um único desenvolvedor.
- Sem offline: contraria o RF-23 e para a loja quando a internet cai.
- Servidor local em cada loja: instalação e suporte por loja, incompatível com SaaS self-service.
 
Requisitos atendidos: RF-23, RNF-07, RNF-13.
 
Aprovador: usuário.
Data: 2026-12-07.
 
## D-08 [D] Impressão por agente local
 
Decisão proposta: um agente local por loja recebe documentos e imprime em ESC/POS por USB ou rede, com dois caminhos de entrega (seção 10).
 
Motivo: é a única alternativa que cobre USB e rede, qualquer navegador e impressão sem internet.
 
Alternativas descartadas: WebUSB/WebSerial (só Chrome e Edge em computador, sem celular) e impressora de rede sem agente (o servidor na nuvem não alcança a rede da loja).
 
Requisitos atendidos: RF-06, RF-07, RF-08, RF-18, RNF-06.
 
Aprovador: usuário.
Data: 2026-12-07.
 
## D-09 [D] Identificadores gerados no aparelho
 
Decisão proposta: entidades que podem nascer sem internet usam UUID ordenável por tempo (UUIDv7 ou ULID) gerado no cliente. Rotas públicas usam identificador não sequencial da loja. `tenant_id` permanece BIGINT.
 
Motivo: numeração sequencial do banco colide entre aparelhos sem conexão e expõe volume em rotas públicas.
 
Requisitos atendidos: RF-15, RF-23, RNF-02.
 
Aprovador: usuário.
Data: 2026-12-07.

## D-10 [D] Duas conexões nomeadas com papéis distintos

Decisão proposta: manter duas conexões de banco nomeadas no framework para separar papel de loja e papel de plataforma, sem fallback para SECURITY DEFINER nesta etapa.

Motivo: a prova em laravel-rust-prova confirmou conexão default com sl_app_probe e conexão nomeada platform com sl_platform_probe via db::connection, preservando isolamento por papel no próprio framework.

Alternativas descartadas:
- SECURITY DEFINER como mecanismo principal desde já: aumenta complexidade e superfície de auditoria sem necessidade após prova positiva.
- Papel único para tudo: amplia risco operacional e reduz separação de privilégios.

Requisitos atendidos: RNF-02, RNF-03, RN-01.

Aprovador: usuário.
Data: 2026-12-07.

## D-11 [A] PostgreSQL local em container na porta 55432

Contexto: em 2026-12-07 o papel `lancheiro_dev` não autenticou no PostgreSQL de 127.0.0.1:5432 desta máquina (falha de autenticação por senha). O usuário pediu para não usar sudo nem o usuário `postgres`.

Decisão: subir um PostgreSQL 18 isolado em container Docker (`lancheiro-pg`, volume `lancheiro-pg-data`, porta 127.0.0.1:55432). O usuário inicial do container serviu apenas para criar o papel `lancheiro_dev` (LOGIN, CREATEDB, CREATEROLE, sem superusuário). Todo o resto é feito por `lancheiro_dev`. Bancos e papéis criados começam com `lancheiro_`.

Motivo: é a opção mais simples que mantém o ambiente pedido (PostgreSQL 18, papel e senha informados) sem privilégio de administrador na máquina.

Alternativas:
- Tentar outras senhas no servidor da máquina: descartada, não é credencial fornecida.
- Parar e esperar o usuário: descartada enquanto houver caminho local isolado.
- SQLite: descartada; contraria a D-01 e não tem RLS.

Como voltar ao servidor da máquina: trocar `DATABASE_URL`, `PLATFORM_DATABASE_URL` e `MIGRATION_DATABASE_URL` no `.env` para a porta 5432 depois de corrigir o papel (pendência PU-010).

Afeta comportamento visível? Não.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-12 [A] Agente de impressão como segundo binário do mesmo pacote

Substituída pela D-16 em 2026-12-07: o agente virou exemplo do Cargo, porque o CLI `laravel` aceita um binário só.

Contexto: o Gate 4 exige decisão de onde fica o código dos consumidores externos. A D-08 aprovou o agente local; o repositório é único (RT-01).

Decisão: o agente é um binário em `src/bin/` do mesmo pacote Rust, no mesmo repositório. Na ausência de impressora física, grava o ESC/POS em arquivo (impressora simulada), que é o modo usado nos testes.

Motivo: reaproveita os tipos de documento e o formato ESC/POS sem criar outro repositório nem outro pacote.

Alternativas:
- Repositório próprio para o agente: duplica tipos e pipeline.
- Workspace Cargo com dois pacotes: mais configuração sem ganho no MVP.

Afeta comportamento visível? Não.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-13 [A] Papéis da aplicação nos testes por `SET LOCAL ROLE`

Contexto: a D-10 separa o dono das tabelas, `lancheiro_app_loja` e `lancheiro_app_plataforma`. Em produção cada papel tem sua conexão (`DATABASE_URL` e `PLATFORM_DATABASE_URL`, conexão `plataforma`). Nos testes o framework empresta uma cópia do banco de teste dentro de uma transação que nunca é confirmada, e uma conexão nomeada extra aponta para o banco configurado, não para essa cópia: ela não enxerga os dados do teste.

Decisão: nos testes `PLATFORM_DATABASE_URL` fica vazio e a conexão `plataforma` não é registrada. Os pontos únicos de acesso (`tenant::em_loja` e o equivalente de plataforma, H08) abrem uma transação na conexão padrão e aplicam `SET LOCAL ROLE` ao papel certo, mais `set_config('app.current_tenant_id', ..., true)` para a loja. Ao sair, restauram papel e loja explicitamente, porque nos testes a transação vira savepoint e configurações locais sobreviveriam a ele. As migrations criam os papéis se faltarem e dão ao dono a permissão de assumi-los (`GRANT ... WITH SET TRUE, INHERIT FALSE`). O servidor dos testes de navegador (`scripts/servidor-e2e.sh`) conecta com os dois papéis reais, como em produção.

Motivo: é o caminho mais simples que testa as permissões reais de cada papel sem depender de conexões extras que o isolamento de testes do framework não cobre.

Alternativas:
- Testes conectando direto como `lancheiro_app_loja`: o papel não pode criar a cópia do banco de teste (precisa de CREATEDB).
- Rodar os testes como dono sem trocar papel: esconderia falta de GRANT; a RLS forçada ainda valeria, mas as permissões não seriam testadas.

Afeta comportamento visível? Não.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-14 [A] Testes de navegador com o Chrome da máquina e servidor próprio

Contexto: o Playwright 1.65.2 pede o Chromium 1255, que não está baixado nesta máquina. Baixar navegador é instalar software fora do repositório.

Decisão: `playwright.config.ts` usa `channel: 'chrome'` (Google Chrome instalado). O `webServer` roda `scripts/servidor-e2e.sh`, que recria o banco `lancheiro_e2e` com o papel dono (migrations e seed) e sobe a aplicação na porta 8100 com os papéis da aplicação.

Motivo: opção mais simples que roda os testes de navegador já instalados, isolados do banco de desenvolvimento.

Alternativas:
- `npx playwright install chromium`: baixa navegador fora do repositório; pode ser adotado no CI.
- Brave, usado nas provas: caminho de snap específico da máquina.

Afeta comportamento visível? Não.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-15 [A] Cliente HTTP do agente de impressão com rustls e ring

Contexto: o agente de impressão (H12) conversa com o servidor por HTTPS. O `reqwest` com TLS precisa de um provedor de criptografia; o padrão do `rustls` é o `aws-lc-rs`, que compila código C e não está na árvore de dependências. O `ring` já está.

Decisão: `reqwest` 0.13 com `rustls-no-provider` e `rustls` 0.23 com a feature `ring`; o agente instala o provedor `ring` ao criar o cliente. O `rustls` 0.23.48 marca `ring::default_provider` como obsoleto por não ter algoritmos pós-quânticos; o uso fica com `#[allow(deprecated)]` e esta nota.

Motivo: opção mais simples que não acrescenta compilação de C nem nova biblioteca de criptografia.

Alternativas:
- `aws-lc-rs` (padrão do `rustls`, com pós-quântico): exige compilador C e CMake na máquina da loja que compila o agente.
- `native-tls` (OpenSSL do sistema): depende de pacote do sistema.

Afeta comportamento visível? Não.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-16 [A] Agente de impressão como exemplo do Cargo, não segundo binário

Contexto: o plano previa `src/bin/agente_impressao.rs`. Com dois binários no pacote, o CLI `laravel` recusa rodar ("the application has several binaries; keep one in `src/main.rs`") e `cargo run` (usado por `npm run dev`) pede `--bin`.

Decisão: o programa do agente fica em `examples/agente_impressao.rs` (`cargo run --release --example agente_impressao`). A lógica continua em `src/impressao/agente.rs`, testada pela suíte; `cargo test` compila o exemplo.

Motivo: um arquivo movido, sem mexer no CLI nem criar outro pacote.

Alternativas:
- Pacote próprio no workspace (`agente-impressao/`): separação mais limpa para distribuir; vale quando o agente tiver instalador.
- `default-run` no `Cargo.toml`: resolve o `cargo run`, mas não o CLI `laravel`.

Afeta comportamento visível? Não.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-17 [D] WhatsApp por QR Code com serviço próprio em Node e Baileys

Decisão: o modo "Conexão por QR Code (não oficial)" do RF-17 usa um serviço próprio em Node com TypeScript e a biblioteca Baileys, na pasta `servicos/whatsapp/` do repositório, com a versão do Baileys fixada. O serviço só abre sessão e entrega o QR Code, informa o estado, envia uma mensagem a um número e encerra a sessão; mensagens recebidas vão ao Lancheiro por webhook. Não tem regra de negócio, só aceita chamadas do backend (endereço local e segredo compartilhado) e guarda a sessão de cada loja cifrada. Do lado do Lancheiro, um adaptador de canal em Rust com a mesma interface da API oficial (arquitetura, seção 11.4).

Motivo: integração leve, sob controle do projeto, sem recursos de disparo.

Alternativas descartadas:
- Evolution API pronta: mais pesada, exige Docker e banco próprio, e traz recursos de disparo que não queremos.

Requisitos atendidos: RF-17 (CA5 a CA15), INT-06, RNF-10. Riscos: R-12 (bloqueio do número) e R-13 (quebra por mudança do WhatsApp).

Observação: o usuário chamou esta decisão de "D-10". O número D-10 já identifica "Duas conexões nomeadas com papéis distintos", citada no código e nos testes; por isso esta recebeu o próximo número livre.

Aprovador: usuário.
Data: 2026-12-07.

## D-18 [D] Mesma barra superior e menu lateral em todas as telas logadas

Decisão: painel e PDV usam a mesma estrutura (`resources/js/layouts/Aplicacao.tsx`): barra superior com o botão "Menu" à esquerda, a marca, a loja, a pessoa e "Sair"; menu lateral à esquerda com as páginas. No computador o menu fica aberto ao lado do conteúdo e lembra se a pessoa o fechou; no celular abre por cima, com "Fechar", tecla Esc e foco levado para dentro. Nas telas de operação o trilho (docs/design.md, 5.2) continua logo abaixo da barra, com as mesmas quatro informações na mesma ordem.

Motivo: pedido do usuário em 2026-12-07 ("a mesma barra deve permanecer quando sai do painel para o PDV; quero botão lateral esquerdo com os menus").

Alternativas descartadas:
- Barra só na retaguarda e só o trilho no PDV (desenho anterior): o operador não tinha como voltar ao painel nem sair pelo PDV.

Afeta comportamento visível? Sim, aprovado pelo usuário.

Aprovador: usuário.
Data: 2026-12-07.

## D-19 [D] Estrutura do aplicativo em duas molduras, com tema claro e escuro

Decisão: toda tela logada nasce em uma de duas molduras (docs/design.md, seções 12 a 15).
- **Retaguarda** (`resources/js/layouts/Retaguarda.tsx`): barra superior fixa (recolher o menu, marca, loja com troca, conexão e vendas a sincronizar, tema, menu da pessoa com nome, perfil e Sair); menu lateral recolhível até os ícones, lembrado por pessoa, em grupos (Operação, Catálogo, Estoque, Clientes, Financeiro, Relatórios, Configurações), filtrado pelo perfil e sem link para tela que ainda não existe; cabeçalho de página com caminho, título e ação principal; conteúdo na largura toda. No celular o menu vira gaveta.
- **Operação** (`resources/js/layouts/Operacao.tsx`, PDV e depois cozinha): tela cheia com o trilho fixo; o botão Menu do trilho abre a mesma navegação como gaveta, com tema e Sair.
- Temas claro, escuro e "seguir o sistema" por tokens semânticos em `resources/css/app.css`, aplicados antes da primeira pintura; contraste de 4,5:1 conferido por teste; durações e curvas de movimento como tokens no mesmo arquivo.

Substitui D-18 no que diz respeito ao PDV: o PDV deixa de mostrar a barra superior e o menu lateral, e o caminho de volta ao Painel e o Sair passam para a gaveta aberta pelo trilho.

Motivo: pedido do usuário em 2026-12-07 ("MUDANÇA DE INTERFACE, autorizada por mim"), registrado como H99.

Alternativas descartadas:
- Manter D-18 (barra e menu também no PDV): tira espaço da tela de venda, que o pedido quer em tela cheia.

Afeta comportamento visível? Sim, pedido pelo usuário.
Aprovador: usuário.
Data: 2026-12-07.

## D-20 [A] Bibliotecas da interface: Radix sem estilo, lucide, motion

Contexto: o pedido da H99 autoriza bibliotecas npm empacotadas, com versão fixa, sem CDN e sem kit visual pronto.

Decisão, cada uma com versão exata no `package.json`:
- `@radix-ui/react-dialog` 1.3.4: diálogo de confirmação e gaveta. Descartado: `<dialog>` nativo (falta animar a saída e prender o foco de forma igual nos navegadores).
- `@radix-ui/react-dropdown-menu` 2.2.4: troca de loja e menu da pessoa. Descartado: lista feita à mão (navegação por setas, Esc e foco de volta dariam mais código que a biblioteca).
- `@radix-ui/react-tooltip` 1.4.4: nome do item no menu recolhido. Descartado: atributo `title` (não aparece no foco do teclado).
- `@radix-ui/react-toast` 1.3.4: avisos rápidos. Descartado: `sonner`, que chegou a ser instalado e foi removido porque traz aparência própria e movimento de 400 ms, acima do limite de 300 ms de docs/design.md, 15.
- `lucide-react` 1.88.0: único conjunto de ícones, de traço uniforme. Descartado: SVG desenhado à mão para cada ícone.
- `motion` 15.0.1: indicador do item ativo que desliza (`layoutId`), número que sobe até o valor e, na F4, itens do pedido que entram e saem. Descartado: só CSS (não anima a saída de um item removido da lista nem o deslize entre elementos diferentes).

Não entram agora: TanStack Table, React Hook Form com Zod e Recharts; entram quando a primeira tela precisar de tabela, formulário grande ou gráfico.

Motivo: menor conjunto que entrega acessibilidade de teclado e movimento sob controle dos tokens.
Afeta comportamento visível? Sim, dentro do pedido H99.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-21 [A] Tema e menu recolhido guardados por pessoa no próprio aparelho

Contexto: o tema e o estado do menu precisam ser lembrados por pessoa e aplicados antes da primeira pintura.

Decisão: `localStorage`, com chave por pessoa (`lancheiro.tema.<id>`, `lancheiro.menu.<id>`) e um ponteiro `lancheiro.usuario` para a última pessoa do aparelho. Um script curto no `<head>` de `resources/views/app.html` lê o ponteiro e aplica o tema antes de o CSS pintar.

Motivo: a opção mais simples que aplica sem piscar e não exige coluna nova nem requisição.

Alternativas:
- Coluna em `users` com o tema: segue a pessoa entre aparelhos, mas o HTML precisaria vir do servidor com o tema escrito e uma requisição a cada troca. Vale se a loja pedir.

Limite conhecido: na primeira página depois que outra pessoa entra no mesmo aparelho, o script usa o tema de quem estava antes até o JavaScript carregar.
Afeta comportamento visível? Não além do pedido.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-22 [A] Dados de exemplo do catálogo ficam para a Fase 3

Contexto: o pedido da H99 quer dados de exemplo com nomes de pessoas e uma loja com categorias, produtos, adicionais e combos.

Decisão: as pessoas de demonstração passam a ter nome de pessoa (José Almeida, Ana Souza, Bruno Lima na Lancheria do Zé; Marina Costa, Rafael Nunes, Júlia Martins na Hamburgueria Centro; Carla Mendes como contadora das duas). O cardápio de exemplo entra no seeder junto com as tabelas de catálogo da Fase 3 (nota já registrada na H26), porque as tabelas ainda não existem.

Alternativas:
- Criar já as tabelas de categoria e produto só para o exemplo: anteciparia histórias da Fase 3 sem os critérios delas.

Afeta comportamento visível? Sim: o PDV e o Painel aparecem vazios até a Fase 3, com o próximo passo escrito.
Data: 2026-12-07. Registrada por: agente, em modo autônomo.

## D-23 [D] Pix em dois modos por loja; modo 1 com BR Code montado no próprio sistema

Decisão: cada loja escolhe o modo de Pix (RN-15).
- Modo 1, Pix pela chave (RF-10 CA5 a CA12, Fase 5): o Proprietário cadastra chave, tipo, nome do recebedor e cidade; na venda o sistema monta o BR Code (QR e copia e cola) com o valor exato e o identificador da venda, sem provedor e sem chamada externa, também sem internet na estação de caixa; o operador confirma o recebimento à mão, com auditoria; pendentes aparecem no fechamento, onde o Pix pela chave é conferido à parte.
- Modo 2, Pix com confirmação automática: o RF-11 da Fase 12, sem mudança.
- Nos dois modos o dinheiro vai direto para a conta da loja, nunca por conta da plataforma. Chave e credenciais são dados da loja, isolados por RLS e no teste de cruzamento. Alterá-las é ação sensível (RN-16): só o Proprietário, com senha de novo, auditoria mascarada e e-mail a todos os proprietários; os demais perfis veem a chave mascarada.

Como é feito (arquitetura, 11.2.1 e 11.2.2): montagem no aparelho em TypeScript (para funcionar sem internet) e no servidor em Rust (comprovante e conferência na sincronização), com os mesmos vetores de teste e um decodificador que confere o CRC.

Motivo: pedido do usuário em 2026-12-07 ("Novo requisito, autorizado por mim"). O modo 1 permite receber Pix desde a Fase 5, sem conta em provedor, e o modo 2 continua para quem quer baixa automática.

Alternativas descartadas:
- Só o modo 2: a loja precisaria de conta em provedor e internet para receber qualquer Pix.
- Montar o código só no servidor: o caixa sem internet não conseguiria mostrar o QR Code.

Afeta comportamento visível? Sim, pedido pelo usuário.
Aprovador: usuário.
Data: 2026-12-07.

## D-24 [A] Fila local do aparelho separada por loja e por pessoa

Contexto: revisão da Fase 0 (F5). A contagem de pendentes somava eventos de todas as lojas, mas o envio só mandava os da loja ativa. Quem tem duas lojas e troca de loja com venda pendente via "vendas a sincronizar" que nunca zeravam, e a troca de versão ficava presa. Se outra pessoa entrasse no aparelho, os eventos subiriam com o usuário dela, porque o servidor grava o usuário da sessão.

Decisão: cada evento guarda a loja e a pessoa que o registrou. Uma sessão conta, envia e segura a troca de versão só com os eventos dela, naquela loja. Os eventos de outra loja ou de outra pessoa ficam guardados no aparelho e sobem quando essa pessoa voltar a essa loja. Nada é apagado.

Alternativas:
- Enviar os eventos de todas as lojas: o servidor recusa lote de outra loja (403), e a sessão não tem vínculo para isso.
- Bloquear a troca de loja ou o login de outra pessoa com venda pendente: travaria o caixa no meio do pico.

Afeta comportamento visível? Sim: o trilho mostra só as vendas pendentes de quem está no caixa, na loja ativa.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-25 [D] Permissões do papel de loja fora da RLS aceitas na Fase 0

Contexto: revisão da Fase 0 (F3). O papel `lancheiro_app_loja` lê `users` (inclusive o hash da senha) e `lojas`, e lê e grava `sessions` e `cache`, todas sem RLS. O guard de sessão e o bloqueio de login do framework precisam disso na mesma conexão.

Decisão: manter as permissões e reduzir a chance de abuso. Toda consulta com dado do usuário usa parâmetro (`bind`); SQL montado com `format!` só aparece em teste, com nome de tabela fixo. O papel de loja só altera em `users` as colunas de senha e de "lembrar de mim", conforme o teste de isolamento. Reavaliar antes da primeira loja real (Fase 15): RLS em `users` por vínculo, ou `sessions` e `cache` numa conexão separada.

Alternativas:
- RLS em `users` agora: o login acontece antes de existir loja ativa, e a política precisaria de uma exceção para ele.
- Conexão separada para sessão e cache: exige configuração do framework ainda não estudada; a troca é a mesma depois.

Afeta comportamento visível? Não.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10, com mudança: fechar agora, antes do resto. Feito na H145: RLS em `users` (com loja ativa, só quem tem vínculo nela) e sessão e cache na conexão de plataforma, sem permissão para o papel de loja. O guard de sessão do framework, sem loja ativa, continua lendo `users` pelo e-mail.

## D-26 [D] Cadastro de loja roda com o papel de plataforma, que insere sem ler

Contexto: a H16 pede usuário, loja, perfis, vínculo e configuração numa transação só. Em produção a plataforma e a loja usam conexões de banco diferentes (D-10), e uma transação não atravessa duas conexões.

Decisão: o cadastro inteiro roda com o papel `lancheiro_app_plataforma`. Ele ganha só INSERT em `perfis` e `configuracoes_loja`, com uma política `plataforma_cria` restrita a INSERT. Continua sem ler essas tabelas; o teste de isolamento confere as duas coisas.

Alternativas:
- Duas transações com desfazer manual em caso de erro: uma queda no meio deixaria usuário e loja sem perfis.
- Dar ao login da plataforma o direito de assumir o papel de loja: a plataforma passaria a poder ler dados de qualquer loja.

Afeta comportamento visível? Não.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10.

## D-27 [A] Conteúdo dos três modelos prontos de loja

Contexto: o RF-01 pede modelos prontos que aplicam a configuração inicial, mas não diz o que cada um liga.

Decisão: impressão e Pix ligados em todos. "Só delivery" liga delivery, cardápio digital e WhatsApp. "Balcão + mesas" liga mesa. "Hamburgueria completa" liga mesa, delivery, cardápio digital, WhatsApp, link de pagamento e cozinha por estação. Nota fiscal e perfis personalizados começam desligados em todos: a nota depende de provedor e contador, e perfis próprios são escolha do proprietário. Tudo pode ser mudado depois (H17).

Alternativas:
- Ligar tudo em todos os modelos: o modelo deixaria de servir para simplificar o começo.

Afeta comportamento visível? Sim: define o que aparece ligado na loja recém-criada.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-28 [A] Loja nova só pelo cadastro, por enquanto

Contexto: o UC-01 tem como pré-condição "proprietário autenticado". O cadastro da H16 cria a conta e a loja juntos e entra com a pessoa. A revisão da Fase 1 apontou que quem já tem conta (um contador, um proprietário que abre a segunda loja) não tem como criar outra loja: `/cadastro` é só para visitante e recusa e-mail já cadastrado.

Decisão: na Fase 1 a loja nasce só pelo cadastro, que autentica a pessoa no mesmo passo. Criar loja com a conta já existente fica como pendência C-007, para a Fase 2 (usuários e perfis), reaproveitando `lojas::criar` com o usuário da sessão.

Alternativas:
- Rota autenticada de loja nova já na Fase 1: mais uma tela e outro caminho de criação antes de existir a gestão de pessoas que define quem pode abrir loja.
- Deixar o cadastro aceitar e-mail existente pedindo a senha: mistura cadastro e login num formulário só.

Afeta comportamento visível? Sim: quem já tem conta ainda não abre uma segunda loja sozinho.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-29 [D] O que um perfil personalizado pode receber

Contexto: o RF-19 CA2 pede perfis personalizados com ações e limites, sem dizer quais ações. A matriz deixa algumas linhas só para o Proprietário.

Decisão:
- O perfil criado pela loja escolhe entre as permissões do Gerente.
- Ficam de fora as exclusivas do Proprietário: assinatura, configuração geral, Pix, dados fiscais, usuários e lucro.
- O limite de desconto é um percentual inteiro de 0 a 100; vazio quer dizer sem limite.
- Perfil padrão segue a matriz pela chave e ignora a lista gravada.

Alternativas:
- Liberar qualquer permissão: um perfil personalizado poderia gerenciar proprietários e quebrar a RN-02.
- Limite com casas decimais: mais complexo, sem pedido para isso.

Afeta comportamento visível? Sim: a tela de perfis só oferece essas permissões.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10.

## D-30 [A] Teste da H26 CA2 entra com a tabela de produtos (H27)

Contexto: a H26 CA2 pede que categoria com produto não seja excluída, mas a tabela de produtos só nasce na H27.

Decisão:
- A H26 já trata a recusa: a exclusão que bate em chave estrangeira mostra "Essa categoria tem produtos".
- A chave estrangeira `(tenant_id, categoria_id)` de `produtos` (ação padrão, que recusa a exclusão) e o teste do CA2 entram no commit da H27, em `tests/produtos.rs`.

Alternativas:
- Criar a tabela de produtos na H26: adianta a H27 e mistura duas histórias num commit.
- Conferir produtos no código antes de excluir: duplica a regra que a chave estrangeira já garante.

Afeta comportamento visível? Não: a mensagem já aparece na H26; só o teste espera a H27.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-31 [A] "Publicar o produto" é deixá-lo disponível para venda

Contexto: a H28 CA3 e o erro do RF-03 dizem que configuração inválida impede publicar o produto, mas o produto só tem o estado "disponível para venda" (H27 CA2).

Decisão:
- Publicar é marcar o produto como disponível. Produto com grupo inválido (mínimo maior que o máximo, ou menos opções que o mínimo) não fica disponível.
- Produto indisponível pode guardar grupo incompleto, como rascunho.
- Produto disponível não aceita grupo que ficaria inválido: a alteração é recusada e nada é gravado.
- O grupo é salvo junto com as opções dele, num formulário só. As opções que ficam mantêm o id.
- As regras ficam em `src/catalogo.rs` (`problemas` e `preco_do_item`), testadas por unidade.

Alternativas:
- Estado "publicado" separado de "disponível": duas chaves para o mesmo efeito no PDV.
- Recusar sempre grupo inválido: não haveria rascunho, e o CA3 ("impede publicar") não teria o que impedir.

Afeta comportamento visível? Sim: a página do produto lista o que falta para ele ficar disponível.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-32 [A] Combo é um produto marcado, com itens fixos e escolhas de produtos

Contexto: o RF-04 pede combo com itens, escolhas e preço próprio, e o PDV, o cardápio e a comanda precisam tratá-lo como algo que se vende.

Decisão:
- O combo é uma linha de `produtos` com `combo = true`: categoria, preço, disponibilidade e catálogo servem como para qualquer produto.
- Itens fixos ficam em `itens_do_combo`, com quantidade.
- Escolhas reaproveitam os grupos de opções (H28): cada opção de grupo de combo aponta para um produto comum da loja (`opcoes.produto_id`), leva o nome dele e pode ter acréscimo.
- Combo não entra em combo. Combo nasce indisponível e só fica disponível com pelo menos um item fixo ou uma escolha. Combo disponível não pode ficar vazio.
- O preço do combo vale para o conjunto: acréscimos das escolhas e adicionais pagos somam (`catalogo::preco_do_combo`). As escolhas obrigatórias são conferidas por `catalogo::conferir_escolhas`, que o PDV usa na confirmação (Fase 4).

Alternativas:
- Tabelas próprias de combo e de escolhas de combo: duplicaria grupos, validação e telas.
- Combo dentro de combo: sem pedido para isso e complica preço e comanda.

Afeta comportamento visível? Sim: "É um combo" no cadastro e as seções "Itens do combo" e "Escolhas do combo" na página do produto.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-33 [A] Venda confirmada no PDV e conferida pela versão do catálogo que o aparelho usou

Contexto: a H33 pede que o servidor confira opções e preços "pelo catálogo da versão informada", mas a versão sobe a cada alteração e o banco só guarda o catálogo atual. O pagamento só chega na Fase 5, e o PDV já tem o botão "Receber".

Decisão:
- Cada versão que `/sync/catalogo` entrega a um aparelho é guardada em `catalogos_servidos`. A venda é conferida pela cópia da versão que o aparelho usou. Versão que nunca foi entregue rejeita a venda. Assim, venda feita sem internet com o preço da época confere pelo preço da época.
- Até a Fase 5, "Receber" confirma o pedido sem registrar pagamento: grava a venda no aparelho e enfileira `venda_criada`. Na Fase 5, "Receber" abre o pagamento antes de confirmar.
- O número da venda é o prefixo do aparelho (4 caracteres, criado na primeira venda e guardado nele) mais a sequência do aparelho, com 4 dígitos.
- Os itens da venda guardam nome, opções e preço congelados em JSON, sem chave estrangeira para o produto: mudar o catálogo depois não muda a venda.

Alternativas:
- Conferir pelo catálogo atual: rejeitaria a venda feita sem internet logo antes de uma mudança de preço.
- Guardar uma cópia a cada alteração do catálogo: grava versões que nenhum aparelho usou.
- Botão separado "Confirmar pedido": seria um segundo botão principal no PDV, e o desenho (6.1) só tem "Receber".

Afeta comportamento visível? Sim: "Receber" confirma o pedido e mostra "Pedido A1B2-0001 confirmado.".
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-34 [A] O caixa é do aparelho e abre na tela Caixa
Contexto: o UC-02 diz "selecionar caixa", e a arquitetura (seção 8) diz que a sessão de caixa pertence a um único aparelho. Não há cadastro de caixas em nenhuma história.

Decisão:
- O caixa é identificado pelo aparelho: o mesmo prefixo de 4 caracteres que numera as vendas (D-33). "Selecionar caixa" é abrir a tela Caixa no aparelho que vai operar.
- `caixas` guarda cada sessão: usuário, aparelho, horário, valor inicial e, a partir da H39, o fechamento. O banco aceita um caixa aberto por aparelho na loja.
- A tela `/caixa`, na moldura Operação e no menu para quem opera caixa, mostra o caixa deste aparelho ou o formulário de abertura, e os outros caixas abertos da loja. Sem internet, o botão fica desativado.
- O trilho mostra "caixa XXXX" para o caixa que o usuário abriu.

Alternativas:
- Cadastro de caixas numerados ("caixa 02"): nenhuma história cria esse cadastro.
- Abrir o caixa dentro do PDV: o PDV de hoje vende sem caixa até a H38, e a abertura no meio da grade ocuparia o lugar do cardápio.

Afeta comportamento visível? Sim: item Caixa no menu e "caixa XXXX" no trilho.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-35 [D] Recebimento no PDV: venda e pagamento em eventos separados, venda pendente até quitar
Contexto: a H38 pede pagamento misto, troco, cartão sem TEF e "pagamento parcial deixa a venda pendente até completar ou cancelar". O PDV já confirma a venda pela fila (D-33), e a venda precisa ser recebida também sem internet.

Decisão:
- O pagamento é um evento próprio, `pagamento_registrado`, com uma ou mais partes (dinheiro com valor recebido; cartão com crédito ou débito e bandeira digitados). Entra no caixa aberto do aparelho do evento.
- A venda tem situação: `pendente` até as partes somarem o total, então `paga`. Pagamento que passa do total é rejeitado; só o dinheiro pode passar do que falta, e a diferença é o troco.
- No PDV, F9 abre o painel de pagamento no lugar da grade, com o dinheiro exato já preenchido; F9 de novo lança o valor e conclui. F2 e F3 escolhem a forma. Enquanto não cobre o total, o pedido fica aberto, mostrando o que falta; "Cancelar pedido" descarta tudo. Ao concluir, o aparelho grava a venda e o pagamento juntos.
- O PDV só recebe no aparelho com caixa aberto (a página traz os aparelhos com caixa aberto).
- No trilho, venda e pagamento da mesma venda contam como uma venda a sincronizar.

Alternativas:
- Pagamento dentro do evento `venda_criada`: não permitiria completar um pagamento parcial depois.
- Gravar cada parte assim que é lançada no PDV: um pedido cancelado deixaria pagamento sem venda.

Afeta comportamento visível? Sim: painel de pagamento, troco no aviso "Pedido X recebido. Troco: R$ Y." e "Receber" travado sem caixa aberto.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10.

## D-36 [D] Quem opera qualquer caixa
Contexto: a matriz diz "Caixa: operar — Vendedor: apenas caixa atribuído", e a H40 pede que gerente e proprietário possam operar o caixa de outra pessoa. Perfis criados pela loja (H22) não aparecem na matriz.

Decisão:
- O caixa atribuído é o que a pessoa abriu (D-34).
- Proprietário e Gerente operam qualquer caixa da loja: movimento, recebimento e fechamento.
- Vendedor e perfis criados pela loja operam só o caixa que abriram, mesmo com a permissão "Caixa: operar".
- O PDV só oferece receber nos aparelhos cujo caixa a pessoa pode operar.

Alternativas:
- Uma permissão nova "operar qualquer caixa": não está na matriz.
- Perfis criados pela loja operarem qualquer caixa: daria a um perfil personalizado mais que ao Vendedor sem que o Proprietário escolhesse isso.

Afeta comportamento visível? Sim: na tela Caixa, quem não abriu o caixa vê o aviso no lugar dos formulários.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10.

## D-37 [D] Pix da loja: senha antes dos campos e modo automático só como escolha
Contexto: a RN-16 pede a senha digitada de novo para alterar o Pix, e a H100 pede escolher o modo (RN-15) na mesma tela. O modo 2 (RF-11) só entra na Fase 12.

Decisão:
- A senha é conferida antes da validação da chave: com senha errada a resposta não diz nada sobre a chave, e nada é gravado. Até 5 tentativas por minuto por pessoa e loja.
- A auditoria guarda o valor anterior e o novo como texto, com a chave mascarada (dois primeiros e dois últimos caracteres).
- O modo "Pix com confirmação automática" pode ser escolhido e fica gravado, sem chave; a conexão com o provedor vem com o RF-11. A tela avisa que ainda não está disponível.

Alternativas:
- Validar a chave antes da senha: devolveria detalhes da chave a quem não confirmou a senha.
- Esconder o modo automático até a Fase 12: a H100 pede a escolha na mesma tela.

Afeta comportamento visível? Sim: o erro da chave só aparece com a senha certa.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10, pedindo também e-mail ao Proprietário quando a chave muda. Isso já existia desde a H100 (CA4): todo Proprietário ativo recebe o aviso, com a chave mascarada (H146, sem código novo).

## D-38 [A] QR Code do Pix: bibliotecas, chave no aparelho e identificador da venda
Contexto: a H101 pede o QR Code do Pix pela chave montado no aparelho, sem internet, conferido por um decodificador, e impresso pela fila de impressão.

Decisão:
- O BR Code (copia e cola) é montado por código do projeto, no Rust (`src/pix.rs`) e no TypeScript (`resources/js/pix.ts`), conferido pelos mesmos vetores (`tests/fixtures/pix.json`), gerados por uma terceira implementação em Python; o CRC confere com o exemplo do Banco Central.
- O desenho do QR Code na tela usa `uqr` 0.1.3 (MIT, sem dependências), fixado na versão exata. Instalado pelo usuário com a verificação TLS ligada.
- O teste de navegador lê o QR Code desenhado com `jsqr` 1.4.0 (Apache-2.0, sem dependências), só de desenvolvimento, e compara com o código do Rust.
- Na impressão, a impressora térmica desenha o QR Code pelo comando ESC/POS `GS ( k`; o servidor não gera imagem.
- O PDV recebe a chave inteira para montar o código sem internet. O QR Code mostrado ao cliente já contém a chave, então não há o que esconder do vendedor nessa tela; a tela de configuração continua mascarando (RN-16).
- O identificador da transação (campo 62-05) são os 25 primeiros dígitos do UUID da venda, criado quando o pedido começa, antes do pagamento.

Alternativas:
- Gerador de QR Code escrito no projeto: mais código para manter, e sem leitor na máquina para conferir a imagem.
- Biblioteca `qrcode`: tem dependências; o projeto só precisa da matriz de módulos.
- Mandar a chave mascarada ao PDV e montar o código no servidor: não funciona sem internet (CA3).

Afeta comportamento visível? Sim: o botão Pix do PDV (F4) mostra o QR Code, o copia e cola e o recebedor.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-39 [D] Pix pela chave a confirmar
Contexto: o RF-10 (CA8 e CA9) pede a confirmação manual do Pix pela chave e diz que a venda com Pix não confirmado fica pendente e aparece destacada no fechamento, sem dizer como o Pix não confirmado nasce nem se ele impede o fechamento.

Decisão:
- No PDV, o painel do Pix tem "Confirmar recebimento" e "Confirmar depois". Os dois concluem o pedido (vai para a cozinha); com "Confirmar depois" a parte em Pix fica registrada sem confirmação e a venda continua pendente.
- A confirmação posterior é na tela Caixa, pelo evento `pix_confirmado` na fila do aparelho, no caixa em que o Pix foi registrado e com as mesmas regras de quem opera o caixa (D-36).
- A parte em Pix ainda não confirmada conta para o limite do total (ninguém cobra a venda duas vezes), mas não quita a venda.
- No fechamento, o Pix pela chave é a forma `pix_chave`: registrado é o Pix confirmado e conferido é o que o operador vê no extrato. Só é exigido em caixa que teve Pix. O Pix não confirmado aparece destacado e não impede o fechamento.

Alternativas:
- Impedir o fechamento com Pix não confirmado: o RF pede destaque, não bloqueio; um Pix que nunca cai travaria o caixa.
- Só registrar a venda depois de confirmar o Pix: a venda não ficaria pendente (CA9) e a cozinha esperaria o banco.

Afeta comportamento visível? Sim: botões do Pix no PDV, lista "Pix a confirmar" no Caixa e campo do Pix no fechamento.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10.

## D-40 [A] Estações da cozinha: padrão, impressora e mesa/comanda
Contexto: o RF-07 pede a comanda separada por estação, com estação padrão, impressora compartilhável e mesa/comanda na comanda. As vendas ainda não têm mesa (o atendimento em mesa vem numa fase seguinte) e o RF não diz como a estação padrão é escolhida.

Decisão:
- A separação é uma chave da loja (`configuracoes_loja.separar_por_estacao`), desligada por padrão; só liga com uma estação cadastrada.
- Uma estação é a padrão por loja: a primeira cadastrada vira padrão, e marcar outra desmarca a anterior. Categoria sem estação vai para a padrão.
- A estação pode ficar sem impressora; a comanda dela fica pendente na fila e o agente só a recebe quando a estação ganha uma impressora. Separação desligada continua com uma comanda única no ponto da cozinha.
- A venda aceita `mesa_ou_comanda` (opcional, até 20 caracteres) e a comanda mostra a linha "Mesa/comanda" quando há valor. O PDV passa a mandar esse campo quando o atendimento em mesa existir.
- A configuração fica na tela Impressoras, com a permissão de impressoras.

Alternativas:
- Mandar a comanda de estação sem impressora para a impressora da cozinha: o RF diz que ela fica na fila.
- Esperar a fase de mesas para mostrar mesa/comanda: o CA4 ficaria sem teste.

Afeta comportamento visível? Sim: seção "Cozinha por estação" na tela Impressoras e o cabeçalho da comanda.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-41 [D] Falha de impressão: tentar de novo e descarte autorizado
Contexto: a H45 pede o documento falho na fila, o aviso no PDV com "Tentar de novo" e a saída da fila só por impressão ou por descarte autorizado com motivo, sem dizer quem autoriza nem como o aviso chega ao PDV.

Decisão:
- O agente continua recebendo os documentos em `falha` (RN-09: nada se perde). "Tentar de novo" volta o documento a `pendente`, e o aviso some até a próxima falha.
- O descarte usa a autorização na hora da H24: e-mail e senha de Gerente ou Proprietário da loja e motivo. A auditoria grava a ação `descarte_de_impressao`, quem pediu, quem autorizou e o motivo; o documento passa a `descartado` e aponta essa auditoria.
- Só documento em `falha` pode ser descartado. Se o agente informar depois que imprimiu um documento descartado, ele continua descartado.
- O PDV recebe os documentos em falha com a página e confere a fila a cada 10 segundos quando está com internet.

Alternativas:
- Parar de tentar sozinho depois da falha e esperar o operador: um papel trocado não voltaria a imprimir sem alguém clicar.
- Descarte sem autorização: o RF-18 e a RN-09 pedem que nada suma sem rastro.

Afeta comportamento visível? Sim: aviso "Um documento não imprimiu" no PDV, com "Tentar de novo" e "Descartar".
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10.

## D-42 [D] Cliente: quem cadastra e como o telefone é aceito
Contexto: o RF-25 lista os perfis P-01, P-02 e P-03 e pede telefone, CPF ou CNPJ validados, sem dizer qual permissão da matriz vale nem quais formatos de telefone entram.

Decisão:
- Ver e cadastrar cliente usa a permissão `vendas_criar` (Proprietário, Gerente e Vendedor); o contador recebe 403, porque cliente é dado pessoal e não entra na contabilidade.
- Telefone brasileiro com DDD: 10 dígitos (fixo) ou 11 com 9 depois do DDD (celular); aceita máscara e o 55 na frente; guarda só os dígitos.
- CPF ou CNPJ opcional, com dígito verificador (as mesmas regras da chave Pix); guarda só os dígitos.
- Telefone repetido é aceito: a mesma linha pode ser de duas pessoas da casa.

Alternativas:
- Permissão nova só de clientes: a matriz de permissões do requisito não tem uma.
- Telefone único por loja: recusaria famílias e empresas que dividem a linha.

Afeta comportamento visível? Sim: tela Clientes no grupo Clientes do menu.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.
Aprovada pelo usuário em 2026-12-10.

## D-43 [A] Endereço do cliente é opcional
Contexto: a H48 diz "cliente tem um ou mais endereços", mas o cadastro da H47 (RF-25 CA1) pede só nome e telefone, e quem retira no balcão não precisa de endereço.

Decisão:
- O cliente pode ter nenhum, um ou vários endereços; o endereço é cadastrado na página do cliente (`/clientes/{cliente}`).
- Rua ou avenida, número (aceita "s/n"), bairro e cidade são obrigatórios; referência é opcional.
- O endereço fica na mesma loja do cliente (chave composta); cliente de outra loja responde 404.
- Opcional só no cadastro do cliente. Pedido de entrega exige endereço completo antes da confirmação pelo RF-05 (CA1 e erro), na H68 (Fase 10); retirada não exige (RF-05 CA6).

Alternativas:
- Exigir um endereço no cadastro do cliente: atrasaria o balcão e mudaria o CA1 da H47.

Afeta comportamento visível? Sim: página do cliente com a lista e o formulário de endereços.
Data: 2026-12-08. Registrada por: agente, em modo autônomo.

## D-44 [D] Exportação e exclusão de dados do cliente
Contexto: a H50 (RNF-10) pede que o Proprietário exporte os dados do cliente e que a exclusão anonimize o cadastro, mantenha as vendas e fique na auditoria. Não diz quem mais pode excluir nem o que acontece com o cliente depois.

Decisão:
- Só o Proprietário exporta e exclui (o CA1 nomeia o Proprietário; excluir é mais grave que exportar). Gerente, Vendedor e Contador recebem 403.
- A exportação é um arquivo `cliente-{id}.json` com o cadastro, os endereços e as compras com os itens; cada exportação vira uma linha de auditoria.
- A exclusão troca o nome por "Cliente excluído", apaga telefone, documento e endereços e marca `anonimizado_em`; as vendas continuam ligadas ao registro anônimo.
- O cliente excluído some da lista, da página do cliente e do PDV; excluir ou exportar de novo responde 404.
- A auditoria guarda quem fez, quando e o número do cliente, sem nenhum dado pessoal.

Alternativas:
- Deixar o Gerente excluir: amplia o acesso a uma ação que não volta atrás.
- Apagar a linha do cliente e soltar as vendas: perde o vínculo que a obrigação fiscal pode pedir.

Afeta comportamento visível? Sim: botões "Exportar dados" e "Excluir dados" na página do cliente, só para o Proprietário.
Aprovada pelo usuário em 2026-12-10.

## D-45 [D] Regras das correções de venda
Contexto: a H51 (RF-24, RN-03, UC-09) pede cancelamento, estorno, devolução e reabertura com motivo, autorização na hora, efeito no caixa por forma de pagamento e auditoria com o estado anterior. Não diz a diferença entre cancelar e estornar, em que caixa entra a saída, em que forma sai a devolução nem o que a reabertura desfaz.

Decisão:
- Cancelamento vale para venda em aberto ou paga; estorno, devolução e reabertura só para venda paga. Venda cancelada ou estornada não aceita outra correção nem pagamento.
- Cancelamento, estorno e reabertura tiram do caixa tudo o que ainda está nele, uma saída por pagamento, na forma em que entrou. Devolução tira o valor dos itens devolvidos (preço da unidade vezes a quantidade), dos pagamentos mais antigos para os mais novos; a venda continua paga e o item guarda quantos foram devolvidos.
- Reabertura volta a venda para em aberto, tira o recebido do caixa e marca os pagamentos como desfeitos; a venda é recebida de novo no PDV. Venda com devolução não reabre (cancele ou estorne o que restou).
- A saída entra no caixa em que o pagamento foi recebido. Se esse caixa já fechou, a correção é recusada: um caixa conferido não muda.
- Venda com Pix pela chave ainda não confirmado não é corrigida antes da confirmação.
- Gerente e Proprietário autorizam a própria correção (eles são o autorizador); os outros perfis informam e-mail e senha de Gerente ou Proprietário no painel ao lado da venda. Devolução pede a mesma autorização, embora não esteja na RN-03, porque o RF-24 CA1 a inclui.
- A correção é rota de servidor, na tela Vendas (`/vendas`); não há evento de correção na fila do aparelho, então sem conexão não corrige.
- Correção, auditoria (com o estado anterior em JSON e o estado novo) e saídas vão numa transação, com a venda travada.
- O descarte de impressão (H45) continua na janela do aviso de falha, que aparece em várias telas sem coluna lateral; usa a mesma conferência de quem autoriza (`autorizacao::quem_autoriza`).
- Estoque (RF-24 CA4) e NFC-e (CA5) ficam para as fases deles (F8 e F13).

Alternativas:
- Lançar a saída no caixa aberto de quem corrige: permitiria corrigir depois do fechamento, mas mistura dinheiro de dois caixas.
- Pedir a forma da devolução ao operador: mais um campo no pico e risco de devolver em dinheiro o que entrou no cartão.

Afeta comportamento visível? Sim: tela Vendas com a lista, a venda escolhida e o painel de correção; saídas no registrado do caixa.
Aprovada pelo usuário em 2026-12-10.

## D-46 [A] Insumos e ficha técnica
Contexto: a H52 (RF-13, RF-12) pede insumo com nome, unidade, custo médio, saldo e estoque mínimo, e ficha técnica no produto e na opção. Não diz como o saldo e o custo médio nascem, se a unidade muda depois, nem quem edita a ficha.

Decisão:
- Saldo e custo médio nascem zerados e só mudam por movimento (compra na H54, baixa na H55, perda e ajuste na H56, inventário na H57); o cadastro edita nome e estoque mínimo.
- A unidade (un, kg, g, l, ml) não muda depois do cadastro, para não mudar o sentido das fichas e dos saldos já gravados.
- Quantidades em `NUMERIC(12,3)` (até três casas); a tela aceita vírgula ou ponto e as props andam em milésimos. Custo médio em `NUMERIC(14,4)` de centavos, mostrado arredondado.
- Nome do insumo único na loja, sem diferenciar maiúsculas.
- Cada opção tem a própria ficha, além da do produto; a ficha é trocada inteira a cada gravação e cada insumo entra uma vez. Combo não tem ficha: baixa pelos produtos que o compõem (H55).
- Quem tem `estoque_ver` vê os insumos; quem tem `estoque_editar` cadastra insumo e edita a ficha.

Alternativas:
- Saldo inicial no cadastro: criaria movimento sem registro; o saldo inicial entra por compra ou ajuste.
- Ficha com quantidade por unidade alternativa (ex.: gramas de um insumo em kg): conversão a mais sem pedido no RF-13.

Afeta comportamento visível? Sim: tela Insumos e seção Ficha técnica na edição do produto.

## D-47 [A] Fornecedores
Contexto: a H53 (RF-12 CA2) pede fornecedor com nome, documento opcional e contato, cadastrado por Proprietário e Gerente, sem acesso do vendedor. Não diz o que é o contato nem se o contador consulta.

Decisão:
- Contato é um texto livre obrigatório (telefone, e-mail ou nome de quem atende), até 120 caracteres; documento é CPF ou CNPJ com dígito verificador, opcional, guardado só com os dígitos (mesma regra do cliente).
- Nome único na loja, sem diferenciar maiúsculas.
- A tela e o cadastro pedem `estoque_editar`: só Proprietário e Gerente (os perfis do RF-12). O contador também não acessa, a opção mais restrita; se precisar consultar, basta trocar a leitura para `estoque_ver`.
- Sem exclusão nesta história: a compra da H54 aponta o fornecedor, e apagar perderia o histórico.

Alternativas:
- Telefone e e-mail em campos separados e validados: mais campos sem pedido no RF-12.
- Contador consultando fornecedores: o RF-12 lista só P-01 e P-02.

Afeta comportamento visível? Sim: tela Fornecedores no grupo Estoque.

## D-48 [D] Compra e entrada de mercadoria
Contexto: a H54 (RF-12 CA2 a CA4) pede compra com itens ligados a um fornecedor, entrada que soma ao saldo e recalcula o custo médio ponderado, e que quantidade ou custo menor ou igual a zero impeça confirmar. O RF-12 CA4 fala em "regra configurada", sem dizer qual outra regra existiria; não diz se a compra tem rascunho nem como fica o custo com saldo zerado ou negativo.

Decisão:
- A compra é registrada quando a mercadoria chega e é confirmada ao gravar ("Confirmar entrada"): sem rascunho nem edição depois. Quantidade ou custo menor ou igual a zero recusa a compra inteira; o banco também recusa (`CHECK`).
- Regra de custo única: custo médio ponderado. Novo custo = (saldo × custo médio + quantidade × custo unitário) ÷ (saldo + quantidade). Com saldo zerado ou negativo (venda sem internet abaixo de zero, H55), vale o custo da entrada. Outra regra fica para quando houver pedido.
- Custo unitário por unidade do insumo, em centavos; custo médio guardado com quatro casas de centavo (`NUMERIC(14,4)`), arredondado para a tela.
- O item da compra guarda saldo e custo médio de antes da entrada, para conferir o cálculo.
- O mesmo insumo pode aparecer em mais de uma linha: as linhas entram em ordem.
- Tela e registro pedem `estoque_editar` (Proprietário e Gerente), como os fornecedores (D-47).
- Compra registrada errada se corrige com ajuste de estoque (H56); não há estorno de compra no MVP.

Alternativas:
- Rascunho com confirmação depois: dois passos sem pedido no plano para o balcão.
- Custo do último preço pago: não é o que o CA2 da H54 pede.

Afeta comportamento visível? Sim: tela Compras no grupo Estoque; saldo e custo médio na tela Insumos.
Aprovada pelo usuário em 2026-12-10.

## D-49 [D] Baixa por ficha técnica e reversão
Contexto: a H55 (RF-13 CA1, RF-24 CA4, arquitetura 8.6) pede que a venda aceita baixe os insumos do produto e de cada adicional, que cancelamento e devolução revertam a baixa dos itens afetados e que a venda sem internet baixe mesmo sem saldo, gerando alerta. Não diz o que fazem estorno e reabertura, nem como o combo baixa, nem onde aparece o alerta.

Decisão:
- A baixa acontece quando o servidor aceita `venda_criada`, na mesma transação: ficha do produto, ficha de cada opção escolhida e, no combo, a ficha dos produtos fixos (vezes a quantidade de cada um) e a dos produtos escolhidos nas opções do combo. Produto sem ficha não baixa nada.
- Toda baixa e toda reversão viram uma linha em `movimentos_de_estoque` (insumo, quantidade com sinal, saldo anterior, venda, item, usuário e, na reversão, a auditoria da correção). Perdas, ajustes e inventário (H56, H57) usam a mesma tabela.
- A reversão devolve o que a venda baixou (a linha gravada), na proporção das unidades, e não a ficha de agora: mudar a ficha depois não distorce a volta.
- Cancelamento devolve ao estoque o que ainda não voltou; devolução, os itens devolvidos. Estorno não devolve: o dinheiro volta, mas o lanche já saiu; se a mercadoria voltar, registra-se a devolução. Reabertura não mexe no estoque, porque a venda continua e será paga de novo.
- Nenhuma venda é bloqueada por estoque nesta história (todas chegam pela fila do aparelho): o saldo fica negativo e a tela Insumos mostra o aviso "Estoque insuficiente" com os insumos negativos. Bloquear a venda com internet é escolha da loja na H58.

Alternativas:
- Estorno devolvendo ao estoque: aumentaria o saldo com mercadoria que não voltou.
- Reverter pela ficha atual: mais simples, mas erra quando a ficha muda entre a venda e a correção.

Afeta comportamento visível? Sim: saldos dos insumos mudam com as vendas e as correções; aviso de estoque insuficiente na tela Insumos.
Aprovada pelo usuário em 2026-12-10.

## D-50 [A] Perdas e ajustes
Contexto: a H56 (RF-13 CA2, CA3) pede perda com motivo, quantidade e usuário, e ajuste com saldo anterior, saldo novo e usuário. Não diz se o ajuste tem motivo, se a perda pode passar do saldo nem onde se registram.

Decisão:
- Perda e ajuste são linhas de `movimentos_de_estoque` (tipos `perda` e `ajuste`), como a baixa de venda (D-49). O banco exige motivo nos dois e quantidade negativa na perda.
- O ajuste também pede motivo, para a auditoria do estoque ficar completa. Ele recebe o saldo novo e grava o saldo anterior e a diferença; o saldo novo é a soma.
- A perda não passa do saldo: se o saldo do sistema está errado, primeiro se ajusta. Ajuste para o mesmo saldo é recusado.
- Registram na página do insumo (`/insumos/{insumo}`), aberta pelo nome na lista, com os últimos 50 movimentos. Quem tem `estoque_editar` lança; quem tem `estoque_ver` (contador) só consulta.

Alternativas:
- Ajuste sem motivo: atende o CA ao pé da letra, mas deixa o saldo mudar sem explicação.
- Perda acima do saldo deixando o saldo negativo: esconderia um saldo já errado.

Afeta comportamento visível? Sim: página do insumo com movimentos, perda e ajuste.

## D-51 [A] Inventário
Contexto: a H57 (RF-13 CA4) pede que o inventário registre a contagem por insumo, gere a diferença por item e, ao concluir, ajuste os saldos. Não diz se a contagem pode ser salva aos poucos, contra qual saldo se calcula a diferença nem o que acontece com o insumo não contado.

Decisão:
- O inventário abre com todos os insumos da loja; a contagem é salva quantas vezes for preciso e só a conclusão mexe nos saldos. Um inventário aberto por loja (índice único no banco).
- A diferença é calculada contra o saldo do momento da conclusão: vendas, perdas e compras lançadas durante a contagem entram na conta. O item guarda o saldo do sistema, o contado e a diferença.
- Insumo sem contagem não muda e aparece como "Não contado". Concluir sem nenhum insumo contado é recusado.
- Cada diferença diferente de zero vira um movimento `inventario` ligado ao inventário, com o saldo anterior e quem concluiu.
- Quem tem `estoque_editar` abre, conta e conclui; quem tem `estoque_ver` (contador) consulta.

Alternativas:
- Contar e concluir num passo só: perde a contagem se a tela fechar no meio.
- Diferença contra o saldo da abertura: ignora o que se movimentou durante a contagem e ajustaria errado.

Afeta comportamento visível? Sim: tela Inventário no grupo Estoque.

## D-52 [A] Estoque mínimo e estoque insuficiente
Contexto: a H58 (RF-13 CA5 e erro) pede alerta visível na retaguarda quando o saldo fica abaixo do mínimo e que a configuração da loja escolha bloquear ou avisar quando o estoque é insuficiente em venda com internet. A arquitetura (8.6) diz que a venda sem internet nunca é bloqueada.

Decisão:
- Alerta de mínimo: aviso "Abaixo do mínimo" na tela Insumos (saldo de zero até abaixo do mínimo; o negativo já aparece como estoque insuficiente, D-49) e, no Painel, a contagem de insumos abaixo do mínimo ou em falta para quem tem `estoque_ver`.
- A regra fica em `configuracoes_loja.estoque_insuficiente` (avisar ou bloquear), começa em avisar e só o Proprietário muda, por ser configuração da loja (RN-14). Gerente e contador veem a regra na tela Insumos.
- A conferência acontece no PDV, antes de abrir o pagamento, quando o aparelho está com internet (`POST /estoque/conferencia`, pela mesma ficha da baixa). Bloquear: o pagamento não abre e o PDV diz o que falta. Avisar: o PDV diz o que falta e o pagamento abre. Sem internet, ou com falha de rede na conferência, a venda segue. Se o servidor responde com erro (sessão vencida, erro interno), a venda segue só com "Avisar"; com "Bloquear", o PDV pede para recarregar e tentar de novo (revisão da Fase 8). A regra vai com a página do PDV para isso.
- O servidor nunca recusa `venda_criada` por estoque: o evento pode ter sido gravado sem internet e recusá-lo deixaria a venda em conflito.

Alternativas:
- Recusar no servidor a venda sem estoque: quebraria a regra da arquitetura para a venda feita sem internet, que chega pelo mesmo evento.
- Gerente mudando a regra: o RF-13 fala em configuração da loja, que a RN-14 reserva ao Proprietário.
- Deixar vender sempre que a conferência falha: mais simples, mas com "Bloquear" uma sessão vencida passaria a venda sem estoque estando com internet.

Afeta comportamento visível? Sim: avisos na tela Insumos e no Painel, seção "Venda sem estoque" e mensagem no PDV.

## D-53 [A] Trilho e operações que exigem servidor (H59)
Contexto: a H59 (RF-23 CA1, CA4 e CA6) pede resposta visual em menos de 200 ms com a rede lenta, o trilho com "Sem internet" e as vendas a sincronizar, e uma lista de ações desativadas sem internet, com o motivo: abrir e fechar caixa, cancelar, estornar, reabrir, desconto acima do limite, Pix, link e NFC-e.

Decisão:
- Medida dos 200 ms: no navegador, do toque (`pointerdown`) até a primeira mudança no conteúdo da tela, com 800 ms de latência e 50 KB/s, em três toques do PDV: produto, forma de pagamento e receber. A conferência de estoque da H58 espera a rede, por isso o PDV mostra "Conferindo o estoque…" no mesmo instante e desliga os botões de receber enquanto confere.
- "Pix" na lista é o Pix com confirmação automática (RF-11, Fase 12). O Pix pela chave continua funcionando sem internet, como manda a D-23 [D]: o QR Code é montado no aparelho e o operador confirma à mão.
- Abrir caixa, fechar caixa, cancelar, estornar e reabrir já ficavam desligados sem internet. O fechamento passou a dizer o motivo: "Sem internet: o caixa só fecha com conexão."
- O desconto acima do limite (PU-016, sem história), o link de pagamento (F12), o Pix automático (F12) e a NFC-e (F13) ainda não existem. Botão desativado de uma ação que não existe seria funcionalidade sem uso. A H59 fica parcial (C-013), e cada uma dessas histórias traz o desligamento sem internet e o teste.

Alternativas:
- Desligar o Pix pela chave sem internet: contraria a D-23, uma decisão do usuário.
- Mostrar agora botões desativados de link, NFC-e e desconto: a tela anunciaria ações que não existem.
- Tirar a conferência de estoque do caminho do pagamento quando a rede está lenta: com "Bloquear", a venda passaria sem conferir estando com internet (D-52).

Afeta comportamento visível? Sim: "Conferindo o estoque…" no PDV e o motivo no fechamento do caixa sem internet.

## D-54 [A] Limites da operação sem sincronizar (H60)
Contexto: a arquitetura (8.7) e a D-07 fixam até 12 horas ou 500 eventos pendentes por aparelho, com aviso em 80% e bloqueio de novas vendas no limite. A H60 pede os testes com os limites reduzidos por configuração de teste.

Decisão:
- O limite é do aparelho: conta todos os eventos pendentes guardados nele, de qualquer loja ou pessoa. Conta eventos, não vendas: uma venda paga são dois eventos (venda e pagamento).
- As horas contam desde o evento pendente mais antigo. Fila vazia não conta tempo.
- Aviso a partir de 400 eventos ou 9,6 h; bloqueio a partir de 500 eventos ou 12 h. O aviso aparece no modo de operação, abaixo do trilho, com os números. No bloqueio, os botões de receber ficam desligados e o PDV não grava venda nova.
- O bloqueio sai quando a fila volta para baixo do limite. Daí em diante vale o aviso, até a fila esvaziar.
- Os limites ficam no código (`LIMITE_DE_EVENTOS` e `LIMITE_DE_HORAS` em `resources/js/fila.ts`). Os testes de navegador enchem a fila do aparelho com 400 e 500 eventos, ou com eventos de 10 e 12 h atrás, e conferem os limites de verdade, sem configuração só para teste.

Alternativas:
- Limite por pessoa ou por loja: um aparelho com eventos de outra pessoa passaria do limite sem aviso.
- Limites reduzidos por configuração: exigiria um ajuste só para teste no PDV, que alguém poderia usar para mudar o limite real.
- Manter o bloqueio até a fila esvaziar de todo: fila grande demora a subir com internet ruim, e a loja ficaria parada com a fila já abaixo do limite.

Afeta comportamento visível? Sim: aviso "Perto do limite sem sincronizar" e bloqueio "Limite sem sincronizar atingido" no modo de operação.

## D-55 [D] Venda para revisão e conflito por permissão (H61)
Contexto: a H61 (RF-23 CA6, arquitetura 8.6) pede que a venda feita com preço antigo ou com produto desativado durante a queda seja aceita e marcada para revisão, e que o evento recusado por permissão fique em `conflito`, visível para Gerente e Proprietário.

Decisão:
- A venda continua conferida pela cópia do catálogo que o aparelho usou (D-33). Se a loja já está em outra versão, o servidor compara cada item com o catálogo de agora. Produto desativado ou removido, opção que saiu ou preço diferente viram um texto em `vendas.revisao`: o que mudou, o preço usado e o de agora. Sem diferença, a coluna fica nula.
- Em "Vendas", a venda marcada mostra "Para revisar" na lista e o motivo na venda. A marca não muda o total nem bloqueia correção.
- Recusa por permissão (perfil sem `caixa_operar` mandando movimento, pagamento ou confirmação de Pix) fica em `conflito` com o motivo, e não mais em `rejeitado`. O teste antigo da H37 que esperava `rejeitado` passou a esperar `conflito`. Os demais motivos (dado inválido, venda já paga, tipo desconhecido) continuam `rejeitado`.
- Quem vê os conflitos: quem opera qualquer caixa, isto é, Gerente e Proprietário. Eles aparecem em "Vendas", acima da lista, com o tipo, a pessoa, o aparelho, a hora e o motivo. A resolução de cada conflito não tem critério nesta história e fica para quando houver um.

Alternativas:
- Rejeitar a venda com preço antigo: contraria a arquitetura 8.6; a venda já foi feita e recebida.
- Marcar sem dizer o que mudou: quem revisa teria de comparar o catálogo à mão.
- Mostrar conflitos no Painel: o Painel é de todos os perfis; a tela Vendas já é onde Gerente e Proprietário corrigem venda.

Afeta comportamento visível? Sim: "Para revisar" em Vendas e a lista de conflitos de sincronização.
Aprovada pelo usuário em 2026-12-10.

## D-56 [D] Comanda sem servidor pelo agente local (H62)
Contexto: a H62 (RF-23 CA2, CA3 e CA5, RNF-13) pede que, com o servidor desligado, o operador lance, receba em dinheiro e gere a comanda, e que na reconexão tudo seja aplicado uma vez. O agente já tinha o caminho local (`POST /imprimir` em 127.0.0.1, com segredo e origem, arquitetura 10), mas o PDV não o usava, e o segredo só existia na configuração do agente.

Decisão:
- Cada loja tem um segredo do caminho local (`configuracoes_loja.segredo_do_agente`, 32 dígitos hexadecimais sorteados). A tela Impressoras mostra o segredo, com a instrução de configurar o agente (`LANCHEIRO_SEGREDO_LOCAL`), a quem gerencia impressoras. O PDV recebe o segredo com a página, só se a loja tem agente pareado.
- Ao receber, o PDV pergunta ao servidor se ele responde (`GET /up`, até 1,5 s). Sem resposta, cria o UUID da comanda, grava a venda com esse UUID (`comanda_local`) e manda a comanda ao agente da porta padrão (9123). O operador vê "comanda impressa por este computador" ou o aviso de que ela não imprimiu e sai quando a conexão voltar.
- Na reconexão, o servidor grava uma comanda só, com o UUID que veio na venda. O agente reconhece o UUID, não imprime de novo e informa "impresso". Venda sem `comanda_local` continua com uma comanda por estação (H43).
- A ficha do balcão e os demais documentos seguem pelo servidor.

Alternativas:
- Imprimir sempre pelo caminho local: a venda com internet perderia a comanda por estação, e o celular do garçom não alcança o agente.
- Separar por estação também sem servidor: o PDV precisaria da estação de cada categoria no catálogo do aparelho. A comanda sem servidor sai inteira, na impressora do agente da máquina do caixa.
- Porta do agente configurável no sistema: o agente já tem padrão (9123), e nenhuma história pede outra porta.

Limites conhecidos:
- Se o servidor cair entre a pergunta e o envio da venda, a comanda sai só na reconexão.
- Com a rede muito lenta, a pergunta pode passar de 1,5 s, e a comanda sai pelo agente mesmo com o servidor no ar. Não duplica, porque o servidor usa o mesmo UUID.

Afeta comportamento visível? Sim: segredo na tela Impressoras e avisos da comanda local no PDV.
Aprovada pelo usuário em 2026-12-10.

## D-57 [A] Venda aberta no PDV segura a troca de versão (H63)
Contexto: a H63 (RNF-16, RF-23) pede que, com venda aberta ou evento pendente no PDV real, a versão nova não recarregue a página. A troca já esperava a fila esvaziar (H18), mas o pedido em montagem (itens lançados e ainda não recebidos) fica só na memória da página: um recarregamento por versão nova o perderia.

Decisão:
- O PDV avisa `pwa.ts` quando tem itens lançados (`marcarVendaAberta`). Com venda aberta ou venda pendente, a visita que recebe 409 do Inertia é cancelada e aparece "Nova versão disponível.". O service worker novo fica em espera.
- "Atualizar agora" recusa com o motivo: venda aberta ("A atualização fica para depois que ela for recebida ou cancelada") ou vendas a sincronizar. Sem as duas, troca: `SKIP_WAITING` com o service worker em espera, ou recarrega.
- A visita cancelada não navega. Quem tocou em outro item do menu continua no PDV, com o pedido.

Alternativas:
- Guardar o pedido em montagem no aparelho e recarregar: mudaria o PDV inteiro (rascunho persistente), e nenhuma história pede isso.
- Navegar sem a versão nova: a página antiga montaria telas com props de outra versão, risco que o 409 do Inertia existe para evitar.

Afeta comportamento visível? Sim: o aviso de versão nova também espera a venda aberta e diz o motivo.


## D-58 [A] Venda desfeita continua na fila da cozinha, marcada (C-012)
Contexto: venda cancelada ou estornada depois de ir para a cozinha continuava na fila como se nada tivesse mudado; a cozinha podia preparar um pedido desfeito. O RF-24 não pede tirar da fila, e a decisão de sumir ou riscar ficou para a F9.

Decisão: o pedido desfeito continua na fila, com "Cancelada: não preparar" ou "Estornada: não preparar" em destaque e os itens riscados; o botão passa a "Tirar da fila" (o mesmo "Pronto"). A fila já é relida a cada 15 s, então a marca chega sem aviso novo no canal.

Alternativas:
- Sumir da fila: quem já começou a preparar não saberia por que o pedido sumiu e poderia achar que foi um erro da tela.
- Aviso sonoro ou no canal da cozinha: nenhuma história pede; a releitura de 15 s já mostra a mudança.

Afeta comportamento visível? Sim: na tela Cozinha.

## D-59 [A] Sessão sem rede no PDV guardado (C-005)
Contexto: a cópia do `/pdv` guardada para uso sem internet traz nome e e-mail de quem entrou por último. Se a sessão vence sem a pessoa sair e o aparelho fica sem rede, o PDV guardado abre com o operador anterior.

Decisão:
- Sem rede, o aparelho não confere quem está nele: o PDV guardado continua sendo da última pessoa que entrou, e o trilho mostra o nome dela. A fila é por loja e pessoa (D-24); as vendas guardadas sobem com a sessão de quem as fez.
- Com rede, sessão vencida leva ao login, e o login apaga a cópia guardada (já era assim desde a H10). Sair também apaga. O teste `e2e/sessao-sem-rede.spec.ts` confere a cópia antes e depois e que, sem rede, o nome de quem saiu não aparece.

Alternativas:
- Fazer a cópia vencer junto com a sessão: o PDV deixaria de abrir sem internet depois de algumas horas, contra o limite de 12 h da H60.
- Pedir senha local no PDV sem rede: credencial guardada no aparelho; nenhuma história pede.

Afeta comportamento visível? Não; registra a regra.

## D-60 [D] Pedido do cardápio digital (H64 a H66)
Contexto: o pedido público não tem pessoa logada, mas a venda guarda quem a fez (`vendas.usuario_id NOT NULL`), e a baixa de estoque e os documentos de impressão também.

Decisão:
- O cardápio abre por `/cardapio/{public_id}` só com `configuracoes_loja.cardapio_publicado`; Proprietário e Gerente publicam (`produtos_editar`).
- O pedido entra pelo mesmo `vendas::criar` da venda do PDV, com canal `cardapio` e número `C{n}`, em nome do Proprietário ativo mais antigo da loja.
- Catálogo diferente do atual recusa o pedido e o cardápio recarrega: sem internet não há pedido público, então não existe a "venda para revisar" do PDV (H61).
- Limite de 10 pedidos por minuto por IP (`Throttle` na rota) e 30 por minuto por loja.

Alternativas:
- `usuario_id` opcional na venda: muda baixa de estoque, correções e impressão; fica para quando houver relatório por vendedor.

Afeta comportamento visível? Sim: vendas do cardápio aparecem como do Proprietário.
Aprovada pelo usuário em 2026-12-10, com mudança: pedido do cardápio fica em nome de uma pessoa técnica "Cardápio online", e os limites por IP e por loja ficam configuráveis dentro de uma faixa Feito na H147: por IP de 5 a 30 por minuto (padrão 10) e por loja de 10 a 120 (padrão 30); a pessoa técnica não entra no sistema nem aparece em Usuários.

## D-61 [A] Taxa de entrega por distância sem serviço de mapas (H67)
Contexto: RN-06 pede taxa por distância, e o sistema não usa serviço de mapas nem de geocodificação.

Decisão:
- A loja grava latitude e longitude; o cliente toca "Usar minha localização" no cardápio (`navigator.geolocation`).
- A distância é em linha reta (haversine, `entrega::distancia_em_metros`); a taxa é a da menor faixa que cobre a distância. Além da maior faixa, não entrega.
- O servidor recalcula a taxa na confirmação; diferente da mostrada, recusa.

Alternativas:
- Distância por rua com serviço de mapas: custo e conta externa; pode substituir a função sem mudar as faixas.

Afeta comportamento visível? Sim.

## D-62 [D] Taxa de entrega lançada no PDV (C-014)
Contexto: a entrega lançada no PDV (H69) não cobrava taxa. O cardápio digital recalcula a taxa no servidor (D-61), mas a venda do PDV pode ser feita sem internet (H60) e sincronizar horas depois, quando a regra da loja pode ter mudado.

Decisão:
- O PDV calcula a taxa pela regra da loja que recebeu na página: sem regra, zero; fixa, o valor da loja; por bairro, o valor do bairro do endereço do cliente (sem diferenciar acento nem maiúscula). Por distância ou bairro fora da tabela, o operador digita a taxa no campo "Taxa de entrega (R$)".
- O servidor aceita a taxa que o PDV manda, de R$ 0,00 a R$ 500,00, sem recalcular pela regra. Fora disso recusa com "Taxa de entrega inválida.". Quem lança é pessoa logada com permissão de vender.
- O pagamento precisa cobrir itens mais taxa para a venda ficar quitada.

Alternativas:
- Recalcular no servidor, como no cardápio: recusaria venda feita sem internet, já entregue, quando a regra mudou no meio tempo; e a regra por distância não tem a localização do cliente no PDV.
- Sem limite de valor: um erro de digitação (5000 em vez de 5,00) passaria.

Afeta comportamento visível? Sim: a taxa aparece no PDV e soma ao que se recebe.
Aprovada pelo usuário em 2026-12-10.

## D-63 [A] Retirada e pré-conta impressas (C-010)
Contexto: a H42 pede retirada e pré-conta ativáveis por ponto, e elas ficaram desativadas até existir pedido para retirada (F10) e mesa (F11).

Decisão:
- Retirada sai na confirmação do pedido para retirada, no PDV e no cardápio digital, quando o documento está ativo no ponto: número do pedido, itens, total e "Apresente este número no balcão.".
- Pré-conta sai só quando alguém toca "Imprimir pré-conta" na mesa (vender e o módulo de mesas): itens por comanda, subtotal, total, pago, falta pagar e "Não é documento fiscal.". Desligada, a tela avisa e nada vai para a fila.
- O cupom fiscal segue desativado até a NFC-e (F13).

Alternativas:
- Pré-conta automática ao pedir a conta: não existe o passo "pedir a conta"; o garçom decide quando imprimir.

Afeta comportamento visível? Sim: botão na mesa e os dois documentos na tela Impressoras.

## D-64 [D] Mesa, comanda e conta dividida (H70 a H73)
Contexto: o RF-16 pede mapa de mesas, garçom lançando pelo celular, comanda da mesa ou da pessoa e conta dividida. O requisito não diz se a mesa é uma venda só que cresce ou várias, nem como o pagamento parcial se distribui.

Decisão:
- Mesa é cadastro da loja, só com o módulo de mesas ligado (desligado, as rotas respondem 404 e o item some do menu). Abrir a mesa cria a comanda dela; uma comanda aberta por mesa, garantida por índice único.
- Cada envio do garçom vira uma venda com canal `mesa` e número `M{n}`, ligada à comanda, com "Mesa 5" na comanda da cozinha. Cozinha, estoque e impressão seguem iguais ao balcão. O garçom lança só com conexão.
- Comanda por pessoa ("Mesa 5 Ana") só em mesa aberta; o garçom escolhe em qual lançar.
- A divisão (igual, por item ou por pessoa) é calculada na tela; na igual, os centavos que sobram ficam na primeira parte. Cada parte é recebida no caixa aberto do aparelho pelas regras do RF-10: o valor se reparte pelas vendas em aberto, da mais antiga, e dinheiro precisa cobrir a parte.
- Quando nada mais falta, as comandas fecham e a mesa fica livre. Mesa sem nada a pagar (aberta por engano) libera em "Liberar mesa"; com saldo, recusa com quanto falta.
- Pix na mesa fica para depois.

Alternativas:
- Uma venda só por mesa, que cresce a cada pedido: mudaria a venda conferida pela versão do catálogo (D-33) e a comanda da cozinha por envio.
- Liberar a mesa com saldo: a conta ficaria sem cobrar, sem correção auditada.

Afeta comportamento visível? Sim: telas Mesas e da mesa.
Aprovada pelo usuário em 2026-12-10.

## D-65 [A] Modos de WhatsApp e pedido pela integração (H74)
Contexto: o RF-17 pede os modos desligado, manual, link e integração. A integração precisa de webhook público, que vira alvo de abuso.

Decisão:
- Modos por loja: desligado, manual (o operador marca no PDV que o pedido veio do WhatsApp), link (responde com o link do cardápio, e o pedido entra com canal `whatsapp`), API oficial e QR Code (D-17).
- Na integração, o webhook assinado cria a venda; o que não confere (produto, preço, catálogo) fica pendente com o motivo na tela WhatsApp, sem travar a loja.
- Webhook limitado a 120 chamadas por minuto por loja e 1.200 por minuto por IP.

Alternativas:
- Recusar o pedido que não confere: o cliente da conversa ficaria sem resposta e a loja não saberia.

Afeta comportamento visível? Sim: tela WhatsApp e marca no PDV.

## D-66 [D] Envio só a quem escreveu nas últimas 24 horas (H98)
Contexto: o RF-17 CA10 permite enviar a quem escreveu ou tem pedido em andamento. A revisão da F11 achou que "pedido em andamento" incluía o telefone digitado no cardápio: qualquer pessoa poderia fazer a loja mandar mensagem para o número de outra, o que é spam e leva ao bloqueio do número.

Decisão:
- O único caminho de envio (`whatsapp::enfileirar`) exige mensagem do número à loja nas últimas 24 horas, ou pedido que chegou pela própria conversa nas últimas 24 horas.
- Aviso de status também precisa ser o telefone daquele pedido, ainda em andamento.
- O telefone digitado num pedido do cardápio, sozinho, não libera envio.
- Resposta automática: uma por número a cada 12 horas.
- Fila: uma mensagem por vez, intervalo sorteado de 4 a 9 segundos, no máximo 6 por minuto por loja, prazo de validade; o agendador roda a cada 5 segundos, e o erro de uma loja não para as outras.

Alternativas:
- Liberar o envio para o telefone do pedido do cardápio: o cliente que nunca escreveu receberia o status, mas o número da loja ficaria exposto a abuso.

Afeta comportamento visível? Sim: cliente que pede pelo cardápio sem nunca ter escrito não recebe aviso no WhatsApp. Muda a leitura do RF-17 CA10 e do H98 CA3.
Aprovada pelo usuário em 2026-12-10. O usuário pediu, na mesma conversa, que quem já falou com a loja ou já comprou receba o status do pedido do cardápio Feito na H149: no status de um pedido vale também conversa guardada (até 30 dias) ou cliente cadastrado com outra compra; o celular digitado sozinho não libera.

## D-67 [A] Cliente do serviço de WhatsApp fora de `src/adapters`
Contexto: `src/adapters` guarda só as interfaces e os provedores falsos, sem rede (H13 CA2 e CA4, com teste que varre a pasta). O cliente do serviço local por QR Code fala HTTP com 127.0.0.1.

Decisão: o cliente `WhatsAppPorQrCode` fica em `src/servico_whatsapp.rs`, implementando a mesma interface `ProvedorWhatsApp`.

Alternativas:
- Abrir exceção no teste para o serviço local: a regra "adaptador não usa rede" deixaria de ser verificável.

Afeta comportamento visível? Não.

## D-68 [A] Impressora Bluetooth do aparelho ao lado do agente local (H103)
Contexto: a D-08 escolheu o agente local e descartou Web Serial e Web Bluetooth por não funcionarem no celular. Desde o Chrome 138, o Android tem Web Serial pelo Bluetooth clássico, e a maioria das térmicas baratas de 58 mm é Bluetooth. Em 2026-12-09 o usuário aprovou a impressão pelo celular como exceção, sem copiar o RawBT.

Decisão:
- O agente local continua o caminho padrão (D-08): USB, rede, sem internet, qualquer navegador.
- A impressora "Bluetooth deste aparelho" é opcional, por impressora. O navegador gera o ESC/POS (`resources/js/escpos.ts`, a mesma saída do agente, com a página de código escolhida) e manda pela Web Serial (Bluetooth clássico, perfil serial) ou pela Web Bluetooth (BLE).
- Onde funciona: Chrome 138 ou mais novo no Android (serial e BLE); Chrome e Edge no computador (Windows, macOS, Linux, ChromeOS). Exige HTTPS (ou localhost) e a impressora pareada antes nas configurações do aparelho.
- Onde não funciona: iPhone e iPad (todo navegador lá usa o motor do Safari, sem Bluetooth para páginas), Firefox e Safari. A tela avisa e aponta o agente.
- Sem conexão com a impressora Bluetooth, o documento não se perde: volta para a fila do agente e o operador é avisado (RF-06 CA4).
- A integração no PDV (CA3 e CA4 da H103) só entra depois que o usuário confirmar a impressão de teste numa impressora real.

Alternativas:
- App próprio no Android, como o RawBT: loja de apps, atualização e permissões; o usuário pediu para não copiar.
- Manter só o agente: a loja que só tem celular e impressora Bluetooth precisaria de um computador ligado.

Afeta comportamento visível? Sim: página de teste em Impressoras e, depois do teste do usuário, a impressora Bluetooth no PDV.

## D-90 [D] Contas a pagar e a receber (H84)
Contexto: a H84 (RF-20 CA1) pede conta com tipo, valor, vencimento, status e origem, e parcelas com uma conta por vencimento. O requisito não diz o que é a origem, nem como os vencimentos das parcelas se espaçam e como o valor se divide. A Fase 14 corre em paralelo com a F9 a F11, feita por outra sessão; por isso as decisões desta fase começam em D-90 e as migrations em `2026_12_08_9000NN`.

Decisão:
- Origem é um texto curto, obrigatório, que diz de onde vem a conta (fornecedor, cliente, aluguel). A conta não aponta para fornecedor, cliente nem compra, e nenhuma conta nasce sozinha de compra ou venda: nenhum RF pede isso.
- O lançamento informa o valor total, o vencimento da primeira parcela e de 1 a 60 parcelas. As parcelas vencem uma por mês, a partir do primeiro vencimento; no mês mais curto, vencem no último dia (31/01 vira 28/02). O valor se divide em centavos inteiros e o resto vai na primeira (R$ 100,00 em 3: 33,34 + 33,33 + 33,33). Cada parcela precisa de pelo menos R$ 0,01.
- Parcelas lançadas juntas são contas separadas, ligadas por um `grupo` (UUID) com número e total de parcelas. Cada uma tem status próprio: `aberta` ao lançar; `parcial`, `quitada` e `cancelada` vêm com a baixa e o cancelamento (H85).
- Proprietário, Gerente e Contador veem a lista (`financeiro_ver`). Só Proprietário e Gerente lançam (`financeiro_lancar`). Vendedor não acessa, nem pelo menu.

Alternativas:
- Origem como ligação a fornecedor ou cliente: deixaria de fora aluguel, água e luz, e exigiria cadastro antes de lançar.
- Vencimento a cada 30 dias: muda o dia de vencimento a cada mês, e o lojista paga boleto em dia fixo.
- Resto dos centavos na última parcela: a soma fica igual. A primeira foi escolhida porque é a mais próxima, então o lojista confere logo.

Afeta comportamento visível? Sim: tela Contas no grupo Financeiro do menu.
Aprovada pelo usuário em 2026-12-10, com mudança: a conta pode apontar para um fornecedor cadastrado; o texto livre fica para o que não é fornecedor, como aluguel Feito na H148: a compra a prazo já nasce ligada e a página do fornecedor mostra o total devido.

## D-91 [D] Baixa parcial e cancelamento de conta (H85)
Contexto: a H85 (RF-20 CA2, CA3 e erro) pede baixa parcial com saldo restante, recusa de baixa acima do saldo e cancelamento que mantém o histórico. O requisito não diz se conta quitada pode ser cancelada, se o cancelamento pede motivo, nem que data a baixa leva.

Decisão:
- Cada baixa é uma linha em `baixas_de_conta`, com o valor, o saldo que restou depois dela, a data do pagamento ou recebimento (informada, hoje por padrão) e quem registrou. A conta guarda o total pago; a primeira baixa leva a conta a `parcial` e a que zera o saldo, a `quitada`. A conta fica travada durante a baixa (`FOR UPDATE`), para duas baixas ao mesmo tempo não passarem do saldo.
- Recusas com a mensagem no campo do valor: baixa sem valor, acima do saldo (diz quanto resta) e em conta quitada ou cancelada. A regra está em `financeiro::baixar`, com teste de unidade; o banco também barra pago acima do valor.
- Cancelar exige motivo e vale para conta aberta ou paga em parte. Muda o status para `cancelada` e grava quem, quando e o motivo; as baixas não são apagadas nem estornadas, e o histórico aparece na tela. Conta quitada não é cancelada: desfazer pagamento seria estorno, que nenhum RF pede.
- Baixa e cancelamento só para quem lança (`financeiro_lancar`); Contador e Vendedor recebem 403.

Alternativas:
- Cancelar conta quitada, estornando as baixas: criaria uma operação de estorno sem requisito.
- Cancelamento sem motivo: o histórico não diria por que a conta saiu do fluxo, e as outras correções do sistema pedem motivo (RN-03).
- Data da baixa sempre a do registro: o lojista costuma lançar depois de pagar, e o fluxo por período (H86) ficaria no dia errado.

Afeta comportamento visível? Sim: "Dar baixa" e "Cancelar" em cada conta aberta da tela Contas, com o histórico.
Aprovada pelo usuário em 2026-12-10.

## D-92 [D] Despesas e fluxo de caixa por regime de caixa (H86)
Contexto: a H86 (RF-20 CA4 e CA5) pede despesas por categoria e fluxo de caixa por período. O requisito não diz se as categorias são fixas, nem em que dia cada entrada e saída conta.

Decisão:
- Categoria é texto livre de até 40 caracteres, com sugestões das já usadas na loja; descrição opcional. Lança quem tem `financeiro_lancar`; vê quem tem `financeiro_ver`. Vendedor recebe 403.
- O fluxo é por regime de caixa, no dia em que o dinheiro entrou ou saiu: vendas pelo dia do pagamento; contas pelo `pago_em` de cada baixa; despesas pela data informada.

Alternativas:
- Lista fixa de categorias: o lojista teria de pedir categoria nova ao suporte.
- Regime de competência (venda no dia da venda, conta no vencimento): é o que o contador faz; o lojista quer saber quanto dinheiro tem.

Afeta comportamento visível? Sim: despesas lançadas e listadas na tela Fluxo de caixa.
Aprovada pelo usuário em 2026-12-10.

## D-93 [A] Período dos relatórios
Contexto: fluxo, relatórios e exportação recebem "de" e "até" pela URL; o requisito não diz o padrão nem o limite.

Decisão:
- Sem período, vale o mês corrente no fuso de São Paulo. Data inválida vira o padrão; "até" antes de "de" vira "de".
- No máximo 366 dias por consulta.

Alternativas:
- Recusar data inválida com erro: o link antigo ou digitado errado abriria uma página de erro em vez do mês.

Afeta comportamento visível? Sim.

## D-94 [D] Relatórios de vendas e de caixa (H87 e H88)
Contexto: o RF-21 pede vendas "por origem" e forma de pagamento e o relatório de caixa com conferência. O requisito não diz quem vê as vendas de quem.

Decisão:
- "Por origem" é por canal (balcão, cardápio, mesa, delivery, WhatsApp).
- Vendas contam pelo dia em que o aparelho criou a venda; formas de pagamento pelo dia do pagamento.
- Quem não tem `vendas_ver_todas` vê só as próprias vendas e os próprios caixas, nos relatórios e na exportação.

Alternativas:
- Origem como aparelho: o lojista pergunta por canal, não por aparelho.

Afeta comportamento visível? Sim.
Aprovada pelo usuário em 2026-12-10.

## D-95 [D] CMV e margem só com liberação (H89)
Contexto: a H89 (RF-21 CA3, RN-13) pede CMV e margem visíveis só a quem pode. O custo médio muda depois da venda.

Decisão:
- O custo vai junto em cada movimento de estoque, no momento da baixa. A devolução e o cancelamento revertem pelo custo da baixa original, não pelo custo médio do dia.
- Receita é a das vendas válidas menos o devolvido.
- Quem tem `lucro_ver` (o Proprietário) vê sempre. O Gerente vê só se o Proprietário liberar, e a liberação retirada vale na hora; cada liga e desliga vai para a auditoria. Vendedor e Contador nunca recebem o CMV nem a chave nas props.

Alternativas:
- CMV pelo custo médio do dia do relatório: o mesmo mês mudaria de valor a cada compra nova.

Afeta comportamento visível? Sim: margem e a chave de liberação no relatório de vendas.
Aprovada pelo usuário em 2026-12-10.

## D-96 [D] Exportação em CSV para o contador (H90)
Contexto: a H90 (RF-21 CA4) pede exportação para o contador. O requisito não diz o formato.

Decisão:
- Três arquivos por período: vendas, fechamentos de caixa e contas. Exporta quem tem `relatorios_exportar`; contas também exige `financeiro_ver`. Tipo desconhecido responde 404.
- Separador `;` e vírgula decimal, valores em reais ("12,34"), BOM UTF-8 e fim de linha CRLF, como o Excel em português abre sem configurar. Nome `{tipo}-{de}-a-{ate}.csv`.
- Texto com `;`, aspas ou quebra de linha vai entre aspas. Texto que começa com `=`, `+`, `-`, `@`, tabulação ou retorno ganha um apóstrofo, para a planilha não executar fórmula.

Alternativas:
- Vírgula como separador: o Excel em português abriria tudo numa coluna.
- Arquivo do sistema contábil (SPED): depende do contador da loja (pendência PU-005).

Afeta comportamento visível? Sim: "Exportar em CSV" no relatório de vendas.
Aprovada pelo usuário em 2026-12-10.


## D-97 [D] Fiscal começa por intermediário (decisão do usuário, 2026-12-10)
Contexto: a NFC-e pode sair por um intermediário (Focus NFe) ou por emissão própria direto na SEFAZ-SP. A Nuvem Fiscal encerrou o serviço em 31/07/2026.

Decisão: a F13 usa um intermediário, atrás do adaptador que já existe (`src/adapters/fiscal.rs`), começando pela Focus NFe. A emissão própria direto na SEFAZ-SP fica como evolução futura, sem história agora, e a decisão de fazê-la está em aberto em `docs/modulo-fiscal-proprio.md`.

Alternativas:
- Emissão própria já: depende de CNPJ credenciado para testar e de assinatura de XML em Rust ainda não provada.

Afeta comportamento visível? Não agora.
Decidida pelo usuário em 2026-12-10.

## D-98 [D] Fiscal fora do plano Balcão; adicional pago nos outros (decisão do usuário, 2026-12-10)
Contexto: o fiscal custa por nota (R$ 62,90 a R$ 117,90 por loja por mês na Focus NFe, conforme o movimento).

Decisão: o fiscal não entra no plano Balcão (decisão do usuário). Pela conta de `docs/custo-e-preco.md`, a recomendação é vendê-lo como adicional pago ("Nota fiscal", R$ 119 por mês com 1.000 NFC-e e R$ 0,10 por nota a mais) nos planos Delivery e Completo, em vez de incluí-lo no Completo. Preço final ainda é do usuário.

Alternativas:
- Incluir no Completo: a loja de maior movimento consome quase metade da sobra do plano.

Afeta comportamento visível? Sim: o fiscal aparece como adicional no painel da plataforma e na tela de planos.
Decidida pelo usuário em 2026-12-10 (fora do Balcão); adicional pago é recomendação a confirmar.

## D-99 [D] Cotação fiscal: preço por CNPJ ou pela conta (pedido do usuário, 2026-12-10)
Decisão: Focus NFe no Retail (por CNPJ, uma assinatura por loja na conta da plataforma) até umas 10 lojas; acima disso, Retail+ (pela conta, CNPJ ilimitado, notas somadas). Nuvem Fiscal descartada: encerrada em 31/07/2026. Tabela completa em `docs/custo-e-preco.md`, seção 3.

Afeta comportamento visível? Não.

## D-100 [D] iFood por integração direta, como fase nova depois do fiscal (decisão do usuário, 2026-12-10)
Contexto: a API oficial do iFood (módulos Merchant, Order e Events) exige homologação com conta profissional (CNPJ). O app precisa estar pronto, o iFood testa o app inteiro e o polling de eventos roda a cada 30 segundos para manter a loja aberta. Não há tabela pública de preço da API nem prazo oficial de homologação.

Decisão: integração direta pela API oficial, sem intermediário, como a fase F23 depois da F13 (fiscal). **Depende de o usuário ter CNPJ.** Os requisitos estão em `docs/plano.md`, F23.

Afeta comportamento visível? Sim, quando a fase acontecer: pedidos do iFood entram no PDV e na cozinha.
Decidida pelo usuário em 2026-12-10.

## D-101 [D] WhatsApp sem mudança (decisão do usuário, 2026-12-10)
Decisão: o serviço por QR Code com Baileys continua (D-17). A API oficial segue como modo opcional da loja.

Decidida pelo usuário em 2026-12-10.

## D-102 [D] Hospedagem: São Paulo, com backup diário fora do servidor (pedido do usuário, 2026-12-10)
Contexto: o usuário pediu a comparação de VPS barata fora do Brasil com opções em São Paulo, em reais, com IOF, e backup diário do banco fora do servidor no custo. A conta está em `docs/custo-e-preco.md`, seção 5.

Decisão proposta:
- Piloto sem receita: Oracle Always Free em São Paulo.
- Primeiras lojas pagantes: Hostinger KVM 2 em São Paulo (R$ 42,99 a R$ 77,99, em reais).
- Escala: Magalu Cloud.
- Sempre com `pg_dump` diário num armazenamento fora do servidor (Cloudflare R2, grátis até 10 GB) e restauração testada todo mês.

Fora do Brasil (Contabo, a partir de R$ 28,59, ou Hetzner, a partir de R$ 59,72) é mais barato, mas traz câmbio e IOF, uns 200 ms de latência e transferência internacional de dados pela LGPD.

Afeta comportamento visível? Não.
A aprovar pelo usuário.

## D-103 [D] Painel do administrador da plataforma com as recomendações da pesquisa (pedido do usuário, 2026-12-10)
Contexto: o usuário pediu o painel (`docs/pesquisa-painel-da-plataforma.md`) e mandou implementar. As decisões da seção 13 da pesquisa não foram respondidas, salvo o fiscal fora do Balcão (D-98).

Decisão: implementar com as recomendações da pesquisa, todas marcadas para revisão:
- planos Balcão R$ 119, Delivery R$ 189 e Completo R$ 279;
- teste de 14 dias no Completo, sem cartão;
- régua de 7 dias até restrita, 14 até suspensa, 60 até cancelada e 90 até encerrada;
- cardápio público fora do ar só na suspensa;
- faturamento da loja não guardado na plataforma;
- escrita do suporte só com autorização do dono, ou emergência confirmada pelo dono da plataforma com aviso ao dono da loja;
- sem revenda por enquanto.

Tudo isso é configuração da plataforma ou dado de plano, para mudar sem código.

Afeta comportamento visível? Sim: o painel `/plataforma` inteiro e a faixa de assinatura na retaguarda das lojas.
A revisar pelo usuário.

## D-104 [D] Nada de outro projeto entra no Lancheiro (regra permanente do usuário, 2026-12-10)
Decisão: nenhum código, credencial ou configuração de outro projeto do usuário, ou de empresa onde ele trabalha, entra no Lancheiro.

Afeta comportamento visível? Não. Vale para todo agente e toda história.
Decidida pelo usuário em 2026-12-10.

## D-105 [D] Equipe da plataforma: três papéis, segundo fator obrigatório e auditoria só de inserção (H150, 2026-12-10)
Decisão: quem administra a plataforma tem um de três papéis: dono da plataforma (tudo, inclusive equipe e auditoria), financeiro (assinaturas e cobranças) e suporte (lojas, uso e sessão de suporte só leitura). O painel só abre com o segundo fator ligado; sem ele, a pessoa cai em `/plataforma/seguranca`, que reaproveita a tela de segurança da retaguarda. Desativar tira o acesso na hora e guarda o histórico; ninguém muda o próprio acesso, para o último dono não se trancar fora. Toda ação de equipe exige motivo e grava em `auditoria_da_plataforma`, que o papel da aplicação só lê e insere.

Afeta comportamento visível? Sim: o painel ganhou moldura própria (barra escura do trilho) e as áreas Lojas, Equipe e Auditoria.
Aplica a D-103 (recomendações da pesquisa do painel).

## D-106 [D] Retrato de uso das lojas e saúde com motivo (H151, 2026-12-10)
Decisão: um trabalho agendado entra em cada loja pelo papel de loja e grava em `uso_das_lojas`, pelo papel da plataforma, só números do dia: pedidos por canal (sem cancelados e estornados), último pedido, impressões com falha, WhatsApp conectado, Pix configurado e a cidade da loja. Roda de hora em hora para o dia corrente e às 4 h (07:00 UTC) para fechar o dia anterior. O papel de loja não lê a tabela. A plataforma passou a ler só `id`, `tenant_id` e `nome` dos perfis, para a ficha mostrar quem trabalha na loja. A saúde vai de 0 a 100 com os pesos da pesquisa (uso da semana contra as 4 anteriores 40, dias com venda 25, impressão sem falha 15, pagamento 10 e chamados 10; os dois últimos ficam cheios até existirem assinatura e chamados), sempre com o motivo escrito. Faixas: boa de 70, atenção de 40, em risco abaixo.

Afeta comportamento visível? Sim: a lista de lojas ganhou busca, filtro de saúde, cidade e último pedido; a ficha mostra uso dos 30 dias, pessoas, integrações e ações da plataforma. Os filtros por estado e por plano chegam com a H152 e a H153.

## D-107 [D] Planos, exceções e interruptor geral decidem os módulos (H152, 2026-12-10)
Decisão: `acesso::modulos` devolve a escolha do dono desligada onde a plataforma bloqueia, na ordem da pesquisa: interruptor geral, exceção da loja com prazo (liberar ganha do plano, bloquear ganha de tudo abaixo), plano e assinatura suspensa. Assim todo lugar que já consultava os módulos passa a respeitar o plano sem mudar. Loja sem assinatura não tem limite. Planos ficam na tabela `planos` (funcionalidades em lista, limites em objeto; hoje só `pessoas`), com os três da D-103; lojas que já existiam entraram em teste de 14 dias no Completo. O fiscal fica fora dos três planos (adicional pago, D-98). O limite de pessoas é conferido ao convidar, ao aceitar o convite e ao reativar alguém. O suporte só libera funcionalidade, por até 7 dias; o dono da plataforma libera, bloqueia ou muda limite pelo prazo que quiser. A Configuração da loja mostra o módulo bloqueado com o motivo, sem esconder.

Pendente: o envio do WhatsApp (`src/whatsapp.rs`) e a tela de configuração do WhatsApp leem `modulos` direto no SQL e ainda não respeitam o plano; corrigir sem parar o serviço que está no ar. Versão de plano (pesquisa, 5.3) fica para quando houver loja pagante.

Afeta comportamento visível? Sim: área Planos no painel, exceções na ficha da loja, motivo do bloqueio na Configuração e recusa do convite no limite.
A revisar pelo usuário na PU-029 (conteúdo e preço dos planos).

## D-108 [D] Assinatura: teste na criação, troca de plano pelo provedor e webhook idempotente (H153, 2026-12-10)
Decisão: toda loja criada pelo cadastro ou por "Criar outra loja" nasce em teste no plano marcado como do teste (Completo), pelos dias desse plano. Trocar plano passa pelo adaptador de cobrança (`src/adapters/cobranca.rs`; só o provedor falso até a PU-004): na primeira vez cria a assinatura no provedor com o e-mail do dono; depois só muda plano e valor. Plano fechado para lojas novas não entra. O webhook (`POST /webhooks/cobranca`) confere o token do cabeçalho `asaas-access-token` em tempo constante (token vazio ou com menos de 32 caracteres recusa tudo), guarda o evento pelo id (repetido não faz nada), consulta a cobrança no provedor antes de mudar qualquer coisa e recalcula o estado a partir das cobranças guardadas: com cobrança vencida ou estornada, em atraso desde o vencimento mais antigo; sem nenhuma e com alguma paga, ativa na hora. Falha no tratamento fica anotada no evento e o provedor recebe 200, para não pausar a fila.

Afeta comportamento visível? Sim: "Trocar plano" na ficha da loja (dono da plataforma e financeiro). Configuração nova: `COBRANCA_PROVEDOR` e `COBRANCA_WEBHOOK_TOKEN`.

## D-109 [D] Abertura da loja automática ou manual, à vista no topo e sempre com confirmação (H180, 2026-12-10)
Decisão: a loja escolhe em Configurações como abre para pedidos do cardápio. Automática (padrão, o que já existia) segue os dias e horários; manual abre e fecha só pelo botão, e o estado fica em `configuracoes_loja.aberta_agora` (migração 000084, começa fechada). A pausa vale nos dois modos e vem antes de tudo. O editor de dias e horários sai do Cardápio digital e vai para a seção "Abertura da loja" em Configurações. O topo da retaguarda e o trilho da operação mostram a situação da loja (Aberta, Fechada, Pausada) entre o tema e o nome da pessoa; o menu dela abre e fecha (modo manual), pausa e retoma (os dois modos). Toda ação pede confirmação. Trocar o modo exige a permissão de configuração; abrir, fechar e pausar exigem `produtos_editar`, a mesma da pausa. Abrir ou fechar pelo botão no modo automático é recusado com o caminho para trocar de modo. Funcionalidade que ainda não existe (nota fiscal) aparece desabilitada com "Ainda não disponível.", em qualquer plano.

Afeta comportamento visível? Sim: novo seletor no topo, nova seção em Configurações, editor de horário fora do Cardápio digital.

## D-110 [D] Inadimplência: régua das 4 h, retaguarda só leitura na restrita, PDV nunca trava (H154, 2026-12-10)
Decisão: a régua roda todo dia às 4 h de São Paulo (07:00 UTC) e conta os dias desde o vencimento mais antigo sem pagamento: 7 dias, restrita; 14, suspensa; 60, cancelada. Os prazos ficam em constantes de `src/plataforma/assinaturas.rs`, o único lugar. A régua só anda para a frente e pula etapas se o agendador ficou parado. Teste vencido conta como tolerância já usada: vira restrita na troca do dia e suspensa 7 dias depois. Em atraso, todos veem a faixa com o prazo; em teste, só quem tem a permissão de assinatura. Restrita: a retaguarda só lê (o servidor recusa escrita com aviso), e continuam caixa, PDV e sincronização, cozinha, mesas e comandas, entregas, clientes, impressão e pareamento, abrir, fechar e pausar o cardápio. Suspensa ou cancelada: toda tela da loja leva a `/assinatura`; só ela e a exportação dos relatórios abrem; o cardápio público responde 410 "Loja indisponível no momento" e não recebe pedido. Pagamento confirmado reativa na hora pelo webhook (D-108). Nada é apagado. A loja escolhe o plano em `/assinatura` (permissão de assinatura, só o proprietário), com confirmação; passa pelo mesmo `trocar_plano` da equipe e fica na auditoria da plataforma. Mudança automática de estado não entra na auditoria da plataforma (ela exige autor); fica em `assinaturas.updated_at`.

Afeta comportamento visível? Sim: faixa no topo, tela Assinatura no menu de Configurações, página de erro 410 no cardápio. Atenção: lojas que já existiam entraram em teste de 14 dias em 10/12 (D-107) e passam a restrita em 24/12 se ninguém escolher plano e pagar; até a PU-004 (Asaas), a equipe estende o teste pela H156.

## D-111 [D] Sessão de suporte só leitura, 30 minutos, auditada nos dois lados (H155, 2026-12-10)
Decisão: o suporte e o dono da plataforma abrem a sessão pela ficha da loja, com motivo e chamado opcional (`POST /plataforma/lojas/{loja}/suporte`). A pessoa continua sendo ela mesma: a loja vem da sessão de suporte, não de vínculo, e ela vê como o proprietário ("Suporte do Lancheiro"). A sessão dura 30 minutos sem renovar (restrição no banco) e termina sozinha ou pela faixa do topo (`DELETE /suporte`). Toda requisição que não é GET é recusada em `exigir_loja` (403 em JSON; aviso e volta na tela); um teste percorre todas as rotas de escrita da loja. Telas com dado de cliente final (clientes, mensagens do WhatsApp, entregas, exportações) ficam fechadas na sessão, em vez de mascarar campo a campo. A auditoria da plataforma registra a abertura e cada tela vista; a `auditorias` da loja recebe "Suporte do Lancheiro acessou a loja para ler: motivo". Fica para depois, porque depende da resposta à pergunta 5 da pesquisa: escrita com autorização do dono e acesso de emergência. Limite conhecido: a venda aberta pelo detalhe mostra o nome do cliente.

Afeta comportamento visível? Sim: seção Suporte na ficha da loja (dono da plataforma e suporte) e faixa "Suporte do Lancheiro em X, só leitura, termina às HH:MM" com "Encerrar sessão".

## D-112 [D] Ações controladas da equipe sobre a assinatura (H156, 2026-12-10)
Decisão: pela ficha da loja, cada ação pede motivo e grava nas duas auditorias (a da plataforma e a `auditorias` da loja, que o dono vê). Estender teste: dono da plataforma ou financeiro, só para loja que nunca pagou, até 30 dias somados (`assinaturas.dias_estendidos`, migração 000086); teste vencido volta a teste. Suspender: só o dono da plataforma, com o nome da loja digitado; a régua não cancela uma suspensão manual sem atraso. Reativar: dono ou financeiro, para loja em atraso, restrita, suspensa ou cancelada; zera o atraso. Pagamento por fora (Pix direto, dinheiro): dono ou financeiro; quita a cobrança escolhida ou lança uma paga hoje, marcada como manual; o webhook não muda mais cobrança manual, e o estado é recalculado na hora. Liberar funcionalidade por prazo já existe (exceção da H152). Fica para depois: segundo fator pedido de novo na hora da ação (a equipe já entra com segundo fator) e aviso ao dono por e-mail e WhatsApp (hoje o aviso é o registro no histórico da loja).

Afeta comportamento visível? Sim: na seção Plano da ficha, conforme o papel: Estender teste, Registrar pagamento por fora, Reativar e Suspender.

## D-113 [D] Visão geral da plataforma: contas pelas assinaturas e pelo retrato de uso (H157, 2026-12-10)
Decisão: `/plataforma/visao-geral` mostra lojas por estado (com atalho para a lista filtrada), receita mensal recorrente (soma do preço do plano das lojas ativas, em atraso ou restritas), testes que viraram pagantes (lojas com alguma mensalidade paga contra as que passaram do teste sem pagar), cancelamentos do mês, lojas paradas (sem pedido há 3 dias ou mais, pelo retrato de uso), inadimplência por idade (1 a 7, 8 a 14, 15 a 30 e mais de 30 dias, com valor parado) e avisos do provedor que chegaram com erro. O suporte vê as contagens; receita e valores vêm nulos do servidor. Sem histórico mês a mês nem variação da receita: precisa de foto diária das assinaturas, que entra quando houver loja pagante de verdade.

Afeta comportamento visível? Sim: nova área "Visão geral" no menu do painel.

## D-114 [D] Comunicados da plataforma em faixa na retaguarda (H158, 2026-12-10)
Decisão: só o dono da plataforma publica (`/plataforma/comunicados`), com texto de até 300 caracteres, para todas as lojas ou para as de um plano, com início e fim no fuso de São Paulo (fim depois do início e no futuro). A loja vê como faixa azul "Aviso do Lancheiro" no topo da retaguarda enquanto o comunicado está no ar; a tela de operação (PDV, cozinha) não mostra, para não atrapalhar o atendimento. Tirar do ar antes do fim encerra na hora. Publicar e encerrar vão para a auditoria da plataforma. A faixa não se fecha; sem leitura confirmada por loja.

Afeta comportamento visível? Sim: área "Comunicados" no painel (dono) e faixa na retaguarda das lojas.

## D-115 [D] Regras da plataforma no banco, para valer dentro da transação da loja (acerto da D-107, 2026-12-10)
Decisão: o JSON das regras (interruptor geral, exceções vigentes, plano e estado da assinatura) sai do Rust e vira a função `regras_da_loja(loja)` (migração 000088), que o painel usa pelo papel da plataforma. A loja só executa `regras_da_loja_atual()`, presa à loja da transação; ninguém mais executa (revogado de PUBLIC). Com isso, `whatsapp::modo`, que roda dentro da transação da loja (venda, fila de envio, webhook, cardápio), passa a respeitar plano, exceção, interruptor e suspensão, sem abrir outra conexão. A tela do WhatsApp mostra o módulo desligado quando o plano não inclui. Fecha a pendência anotada na D-107. O serviço de WhatsApp no ar não muda: as lojas existentes estão no teste do Completo, que inclui WhatsApp.

## D-116 [D] Acertos da revisão independente da Fase 22 (2026-12-10)
Decisão: a revisão achou falhas reais, todas corrigidas com teste:
- Loja restrita: a conferência de estoque do PDV (`/estoque/conferencia`) entra na lista da operação, para o PDV não travar.
- Sessão de suporte: além de clientes, entregas e exportação, fecha PDV e sincronização (lista de clientes e segredo do agente), WhatsApp (telefones e segredo do webhook) e Assinatura (valores). A sessão acaba na hora se a pessoa sai da equipe ou perde o papel. O suporte não vê preço nem cobranças na ficha da loja.
- Suspensão manual segura o estado: pagamento confirmado pelo provedor não a desfaz; só "Reativar" (`assinaturas.suspensa_manualmente`, migração 000091).
- Reativação manual perdoa as cobranças vencidas até a data dela (`assinaturas.atraso_perdoado_ate`): o próximo aviso da mesma cobrança não põe a loja de volta em atraso. Cobrança que vencer depois conta normalmente.
- Régua das 4 h só muda o estado que leu (sem corrida com o webhook) e não mexe em suspensão manual. Recalcular sem pagamento não apaga o início do atraso.
- Exceções: bloqueio vigente ganha de liberação mais nova. Loja cancelada também perde as funcionalidades.
- Pagamento por fora aparece no histórico da loja. Incluir na equipe não serve para trocar papel de quem já está, nem o próprio.
- Lojas paradas na visão geral ignoram suspensas e canceladas e contam dias pelo fuso de São Paulo.
Ficam como problemas conhecidos: aviso do provedor que falhou no tratamento não se reprocessa (entra com o Asaas de verdade, H159) e aceitar convite entra sem pedir o segundo fator (vem de antes da fase).

Afeta comportamento visível? Sim: na sessão de suporte, PDV, WhatsApp e Assinatura não abrem; na ficha, o suporte não vê valores; o histórico da loja mostra o pagamento registrado pela plataforma.

## D-117 [D] Acertos da revisão independente das Fases 16 a 21 (2026-12-10)
Contexto: duas revisões sem o contexto da implementação, uma das Fases 16 a 18 e outra das Fases 19 a 21, acharam 13 defeitos. Todos foram corrigidos (commit 6452d0c).

Decisão:
- A pessoa técnica "Cardápio online" nasce com e-mail sorteado. Conta de gente nunca vira técnica, e conta técnica não abre loja nem tem perfil numa sessão. Antes, quem cadastrasse o e-mail previsível da pessoa técnica virava vendedor da loja no primeiro pedido do cardápio.
- Taxa de serviço: liberar a mesa cobra a taxa que falta; a recusa da taxa espera o pagamento em curso; a venda guarda a porcentagem de quando foi lançada (migração 000092); acompanhamento do pedido e lista de Mesas somam a taxa.
- Chamar o garçom pelo QR só com a mesa aberta pela casa, como o pedido pela mesa.
- Tendências mostram os clientes sumidos só a quem atende cliente; o Contador vê o relatório sem nome e telefone (D-42).
- O acerto do entregador conta pela hora da entrega (migração 000093), e o dia do acerto vira às 5 h, para a loja que fecha de madrugada acertar a noite inteira.
- Desfazer o cancelamento no PDV volta o pedido inteiro, com cliente, entrega e pedido do WhatsApp; produto com opções vindo do WhatsApp monta todas as unidades.
- Excluir os dados do cliente (LGPD) solta as mensagens do WhatsApp dele; o PDV escolhe o cliente do pedido do WhatsApp pela mesma regra da conversa.
- Em Contas, os links para a compra e o fornecedor só aparecem para quem mexe no estoque.
- Aceitar convite com uma conta que tem segundo fator pede o código antes de entrar (problema conhecido da D-116).

Afeta comportamento visível? Sim: chamado de mesa livre recusado com "Mesa fechada. Peça ao garçom para abrir a mesa."; o Contador não vê clientes sumidos em Tendências; o acerto do entregador da madrugada inclui a noite; convite de conta com segundo fator pede o código.

## D-118 [D] Aviso ao dono por e-mail nas ações da plataforma; segundo fator na hora da ação fica fora (2026-12-10)
Contexto: a D-112 deixou para depois o aviso ao dono por e-mail e WhatsApp e o segundo fator pedido de novo na hora da ação. A loja não tem tela de auditoria: o registro só aparecia para a plataforma.

Decisão: toda ação da equipe que chega à loja (estender teste, suspender, reativar, pagamento por fora e sessão de suporte) manda e-mail pela fila a cada Proprietário ativo, com o mesmo texto da auditoria (`AvisoDaPlataforma`). O WhatsApp não entra: o número é da loja, e mandar a ela mesma não avisa ninguém. O segundo fator na hora da ação fica fora: a equipe já entra com ele, e o código usado no login não vale de novo, então pedir outro logo depois obrigaria a esperar o próximo código a cada ação. Volta se houver equipe com mais de uma pessoa em máquina compartilhada.

Afeta comportamento visível? Sim: o Proprietário recebe "Aviso do Lancheiro sobre a {loja}" a cada ação da plataforma. O envio real segue desligado por padrão (`LANCHEIRO_EMAIL_REAL`).

## D-119 [U] Taxa de serviço da mesa opcional, com porcentagem do dono (2026-12-09, PU-027)
Contexto: a PU-027 perguntava se a conta da mesa cobra taxa de serviço e de quanto.

Decisão: resposta do usuário em 2026-12-09. O dono liga ou desliga a taxa e escolhe a porcentagem. O cliente pode recusar, e a taxa sai daquela conta. Virou a H125 na Fase 20; a venda guarda a porcentagem do lançamento (migração 000092).

Afeta comportamento visível? Sim: a conta da mesa mostra a taxa e o botão de tirar.

## D-120 [U] Resposta automática do WhatsApp com a loja fechada (2026-12-10)
Contexto: pedido do usuário. Com a loja fechada ou pausada, a resposta automática convidava a pedir pelo cardápio, que recusa o pedido.

Decisão: fechada ou pausada, a resposta diz o estado, quando abre, o horário da semana (dias iguais seguidos juntos, como "Terça a sexta: 18:00 às 23:00") e o link do cardápio só para ver. Com abertura manual, sem horário. Aberta, a resposta continua a mesma.

Afeta comportamento visível? Sim: o cliente que escreve fora do horário recebe o horário em vez do convite a pedir.

## D-121 [U] Aviso da plataforma pode ser fechado (2026-12-10)
Contexto: pedido do usuário. A faixa "Aviso do Lancheiro" (H158) ficava fixa no topo da retaguarda.

Decisão: a faixa tem um X. Fechar esconde o aviso nesta aba; ele volta ao abrir o sistema de novo ou entrar depois de sair. Nada vai ao servidor: a lista de fechados fica no `sessionStorage`.

Afeta comportamento visível? Sim: cada pessoa fecha o aviso para si, e ele volta na próxima entrada.

## D-122 [U] Entrega por distância conta do pino da loja no mapa (2026-12-10)
Contexto: pedido do usuário. A tela de Entrega pedia latitude e longitude digitadas, e ninguém sabe a coordenada da própria loja.

Decisão: o endereço da loja (cadastro e Configurações) ganha um mapa do OpenStreetMap com Leaflet. O CEP preenche a rua, o endereço completo põe o pino no lugar, e o dono arrasta o pino ou toca no mapa para acertar. A Entrega não pede mais coordenada: por distância, conta do pino; sem pino, recusa e manda ao endereço. Ao abrir Configurações com o pino guardado, o mapa não procura de novo, para não desfazer o acerto à mão.

Afeta comportamento visível? Sim: some o campo de latitude e longitude da Entrega e aparece o mapa no endereço da loja. Nova dependência de frontend: `leaflet` (carregada só na tela do endereço).

## D-123 [U] Texto do WhatsApp com a loja fechada, padrão e personalizável (2026-12-10)
Contexto: pedido do usuário. Com a loja fechada, a resposta automática deve dizer quando abre e convidar a olhar o cardápio, e a loja deve poder trocar o texto.

Decisão: o padrão é "Olá! Estamos fechados agora. Abrimos hoje às 18:00, mas você já pode olhar nosso cardápio: <link>", seguido do horário da semana. Na tela do WhatsApp, ao lado do texto da loja aberta, entra o texto da loja fechada; `{quando}` vira a hora que abre ("hoje às 18:00", ou "em breve" sem horário). O link e o horário da semana vão sempre no fim. A pausa usa sempre o texto padrão. Texto em branco volta ao padrão, nos dois campos (migração 000096).

Afeta comportamento visível? Sim: novo campo na tela do WhatsApp e novo texto padrão com a loja fechada.

## D-124 [U] Conta do cliente no cardápio pelo celular, com CPF único (2026-12-10)
Contexto: pedido do usuário. O cliente do cardápio quer salvar o endereço e repetir pedidos sem digitar tudo de novo.

Decisão: o cliente se cadastra só com o celular e o CPF. O CPF é único na loja: dois cadastros com o mesmo CPF são recusados. Para entrar, recebe um código de 6 números pelo WhatsApp da loja. Com o WhatsApp da loja desconectado, o e-mail passa a ser obrigatório no cadastro e o código vai por e-mail. A conta guarda os endereços e os pedidos para repetir.

Afeta comportamento visível? Sim: o cardápio ganha "Entrar" e "Criar conta"; quem não quiser conta pede como hoje.

## D-125 [U] Retirada: "Retirado" no Caixa (2026-12-10)
Contexto: o painel de senhas só mostra; o pedido saía do painel 15 minutos depois de pronto, sem ninguém confirmar.

Decisão: o Caixa lista as retiradas prontas. O operador recebe o que não foi pago e marca "Retirado"; aí o pedido sai do painel.

Afeta comportamento visível? Sim: nova lista e novo botão no Caixa.

## D-126 [U] Pagamento do pedido do cardápio: retirada no Caixa, entrega no acerto do entregador (2026-12-10)
Contexto: nenhuma tela registrava o pagamento do pedido do cardápio, e o dinheiro do entregador não entrava no caixa.

Decisão: a retirada é recebida no Caixa, ao entregar ao cliente (D-125). A entrega é recebida no acerto do entregador, e o valor entra no caixa aberto. Uma tela de pedidos entregues por entregador mostra quantas entregas cada um fez, para relatório.

Afeta comportamento visível? Sim: recebimento no Caixa e no acerto; nova tela de entregas por entregador.

## D-127 [U] Pedido solto no WhatsApp recebe o link do cardápio (2026-12-10)
Contexto: o pedido do WhatsApp integrado chegava sem dizer se era entrega ou retirada e caía no painel de senhas como balcão.

Decisão: o WhatsApp não aceita pedido solto. Ele responde com o link do cardápio, e o cliente escolhe entrega ou retirada lá.

Afeta comportamento visível? Sim: o pedido escrito na conversa deixa de virar venda.

## D-128 [U] Levar na mesa aparece na tela Mesas, com "Entregue na mesa" (2026-12-10)
Contexto: o pedido do QR do balcão para levar na mesa só aparecia na Cozinha, no ticket e na comanda.

Decisão: o pedido aparece na mesa escolhida, na tela Mesas, com o botão "Entregue na mesa". Ele não entra na comanda da mesa: foi pago como retirada (D-126).

Afeta comportamento visível? Sim: a tela Mesas mostra os pedidos para levar.
