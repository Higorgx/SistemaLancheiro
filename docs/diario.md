# Diário de desenvolvimento — Sistema Lancheiro

Uma entrada por história, da mais recente para a mais antiga.

## 2026-12-08 — Fase 5

- H36 abrir caixa: tabela `caixas` (RLS forçada, cruzamento) com um caixa aberto por aparelho na loja (índice parcial); `/caixa` na moldura Operação mostra o caixa deste aparelho ou abre com o valor inicial (`POST /caixas`, permissão `caixa_operar`, botão desativado sem internet); o trilho mostra "caixa XXXX" (`auth.caixa`); item Caixa no menu; evento de abertura pela fila é rejeitado (D-34). Testes: `tests/caixas.rs` (3), `e2e/caixa.spec.ts` (1), captura `caixa` em `e2e/telas.spec.ts`.
- H37 sangria e suprimento: tabela `movimentos_do_caixa` (RLS forçada, cruzamento, UUID do evento único na loja) e o evento `movimento_caixa` da fila do aparelho (`src/caixa.rs`): valor positivo e motivo de 1 a 140 letras, grava o usuário; entra só no caixa aberto do aparelho do evento (caixa fechado ou de outro aparelho rejeita); o lote continua exigindo quem vende e o movimento exige também `caixa_operar`, lido uma vez antes da transação. A tela Caixa ganhou o formulário (funciona sem internet) e a lista dos movimentos. O movimento usa a mesma sequência do aparelho que numera as vendas, então o número da venda pode pular. Testes: `tests/movimentos_do_caixa.rs` (4), unidade em `src/caixa.rs` (1), `e2e/caixa.spec.ts` (+1).
- H38 receber venda: evento `pagamento_registrado` com partes (dinheiro com valor recebido e troco; cartão com crédito ou débito e bandeira, sem TEF) no caixa aberto do aparelho (`src/pagamentos.rs`, regra pura `conferir` com teste de unidade); `vendas.situacao` fica `pendente` até as partes somarem o total, pagamento acima do total é rejeitado e venda paga não recebe de novo (D-35). No PDV, F9 abre o painel de pagamento com o dinheiro exato e F9 de novo conclui; F2 e F3 escolhem a forma; o que falta e o troco aparecem no painel; sem caixa aberto no aparelho, Receber trava com o aviso e o link para abrir. Venda e pagamento da mesma venda contam como uma no trilho. Os testes de navegador do PDV abrem o caixa e recebem em dinheiro (`abrirCaixa`, `receberEmDinheiro`). Testes: `tests/pagamentos.rs` (4), unidade em `src/pagamentos.rs` (5), `e2e/caixa.spec.ts` (+1).
- H39 fechar caixa: tabela `conferencias_do_caixa` (RLS forçada, cruzamento) com registrado, conferido e diferença por forma (dinheiro e cartão; o banco confere que a diferença é conferido menos registrado); `caixas` ganha quem fechou e a justificativa. O registrado em dinheiro soma valor inicial, suprimentos e o recebido em dinheiro (sem o troco) e tira as sangrias (`caixa::registrado`, com teste de unidade). `POST /caixas/{caixa}/fechamento` exige o conferido das duas formas e `pendentes = 0` (a fila do aparelho, informada pela tela); caixa fechado ou de outra loja dá 404. A tela Caixa mostra o registrado e a diferença enquanto digita, e trava o fechamento com venda a sincronizar ou sem internet. Testes: `tests/fechamento_do_caixa.rs` (3), unidade em `src/caixa.rs` (+2), `e2e/caixa.spec.ts` (+1).
- H40 caixa atribuído: `PerfilNaLoja::opera_qualquer_caixa` (Proprietário e Gerente; D-36); `caixa::caixa_do_aparelho` recusa movimento e pagamento no caixa aberto por outra pessoa para quem não opera qualquer caixa; o fechamento dá 403 nesse caso; o PDV só lista os caixas que a pessoa pode operar e a tela Caixa troca os formulários por um aviso. A sincronização passa o perfil inteiro, lido uma vez antes da transação. Testes: `tests/caixa_atribuido.rs` (2).
- H100 chave Pix da loja: tabela `chaves_pix` (uma por loja, RLS forçada, cruzamento) com modo, tipo, chave, recebedor (25) e cidade (15); `src/pix.rs` valida a chave por tipo (CPF e CNPJ com dígito verificador, e-mail, telefone +55, aleatória) e mascara. `GET/PUT /pix`: todos da loja veem, só o Proprietário vê a chave inteira e altera, com a senha de novo (D-37); a auditoria ganha `valor_anterior` e `valor_novo` mascarados; o e-mail `ChavePixAlterada` vai pela fila a todos os proprietários ativos. Item Pix no menu. Testes: `tests/chave_pix.rs` (5), unidade em `src/pix.rs` (3), `e2e/pix.spec.ts` (1), captura `pix`.
- H101 QR Code do Pix: BR Code no Rust e no TypeScript com os mesmos vetores (`tests/fixtures/pix.json`, gerados por implementação independente; CRC conferido com o exemplo do Banco Central) e decodificador nos dois. O PDV recebe a chave e mostra, no F4, QR Code (`uqr`), copia e cola, valor e recebedor, sem internet; sem chave, Pix desativado com o motivo e, para o Proprietário, atalho para cadastrar. `POST /pix/impressoes` põe o Pix na fila de impressão; a impressora desenha o QR (`GS ( k`). D-38. Testes: unidade em `src/pix.rs` (+3) e `src/impressao/escpos.rs` (+1), `tests/pix_impresso.rs` (2), `e2e/pix.spec.ts` (+2, com leitura do QR da tela pelo `jsqr`).
- H102 confirmação do Pix pela chave: `pagamentos` aceita a forma `pix_chave` com quem e quando confirmou; Pix não confirmado não quita a venda. No PDV, "Confirmar recebimento" ou "Confirmar depois", com o aviso de que o sistema não sabe se o Pix caiu. A tela Caixa lista o Pix a confirmar e confirma pelo evento `pix_confirmado` na fila (sem duplicar); cada confirmação vai para a auditoria. No fechamento, o Pix pela chave é forma própria, com o não confirmado destacado (D-39). Testes: `tests/pix_pela_chave.rs` (3), unidade em `src/caixa.rs` (+1) e `src/pagamentos.rs` (+1), `e2e/pix.spec.ts` (+1).
- Fase 5 fechada: revisão independente (três lacunas parciais de teste, corrigidas), QR Code com tokens próprios de cor (no tema escuro faltava o fundo branco), lint limpo, suíte completa com 170 testes Rust e 54 de navegador, build de release, relatório `docs/relatorios/fase-5.md`, tag `fase-5`. Cerca de 8 minutos por história, 12 com o fechamento.
- H41 impressoras e pontos: tabelas `impressoras` (nome, conexão USB ou rede, endereço, largura 58 ou 80 mm) e `pontos_de_impressao` (caixa, balcão, cozinha, uma impressora cada), com RLS forçada e no cruzamento. `impressao::ponto_do_documento` manda o cupom fiscal e os outros documentos do caixa para a térmica do caixa. Tela Impressoras em Configurações, com a permissão própria `impressoras` (Proprietário e Gerente; RN-14). Testes: `tests/impressoras.rs` (3), unidade em `src/impressao/mod.rs` (+1), captura `impressoras`.

## 2026-12-08 — Fase 4

- H31 PDV busca e catálogo: `resources/js/catalogo.ts` guarda o catálogo da loja no aparelho (`localStorage`, por loja) e pergunta a `/sync/catalogo?versao=N` ao abrir, a cada 30 s e ao voltar a internet; o PDV mostra a grade por categoria (abas "Todos" e categorias com produto, sem mostarda: "Receber" segue o único botão principal), a busca sem acento procura em todas as categorias, produto sem opções entra na comanda na hora (tocar de novo soma) e indisponível fica desativado com o selo. Testes: `e2e/pdv.spec.ts` (1, com a rede desligada depois de carregar).
- H32 PDV opções e combos: produto com grupo abre o painel "Montar …" no lugar da grade, ao lado da comanda (`components/painel-de-opcoes.tsx`); grupo de escolha única vira rádio, os outros caixas de seleção limitadas ao máximo; "Adicionar R$ …" fica desativado até completar os obrigatórios e mostra o que falta; adicional pago soma, grátis não mostra valor; observação no painel ou direto na linha da comanda (produto sem opções); combo mostra os itens fixos e a escolha feita. Testes: `e2e/pdv.spec.ts` (+1).
- H33 confirmar venda: "Receber" grava a venda no aparelho (UUID, número com o prefixo do aparelho e a sequência) e enfileira `venda_criada`, com ou sem internet; o servidor confere pela cópia da versão do catálogo que entregou ao aparelho (`catalogos_servidos`, D-33) com `vendas::conferir` (produto disponível, opções do produto, obrigatórias, preço e total) e grava `vendas` e `itens_da_venda` com nome, opções e preço congelados; venda que não confere fica `rejeitada` com motivo, sem gravação pela metade. As estruturas do catálogo foram para `src/catalogo.rs` (`catalogo::atual`). Texto vazio chega nulo ao servidor: a observação é opcional. Testes: `tests/vendas.rs` (3), unidade em `src/vendas.rs` (4), `e2e/pdv.spec.ts` (+1).
- H34 comanda na cozinha: venda aceita grava a comanda (`comanda_cozinha`) na fila de impressão e dispara `PedidoConfirmado` no canal privado da loja, que só sai depois do commit (reenvio e venda rejeitada não geram nada); `/cozinha` (quem vende) lista os pedidos sem `vendas.pronta_em`, do mais antigo para o mais novo, com itens, opções e observação, sempre no tema escuro (o seletor do tema escuro passou a valer também para um trecho com `data-tema="escuro"`); "Pronto" (`PUT /cozinha/{pedido}/pronto`) tira da fila; a tela relê com o aviso do canal e a cada 15 s; item Cozinha no menu, grupo Operação. Testes: `tests/cozinha.rs` (3), unidade em `src/vendas.rs` (+1), `e2e/pdv.spec.ts` (+1).
- H35 indisponível e tempo de lançamento: o pedido aberto é conferido contra o catálogo mais novo do aparelho a cada atualização (preço e opções da versão atual, para a venda conferir no servidor); item que ficou indisponível ganha o selo, "Receber" trava com o aviso "Tire os itens indisponíveis para receber." e o resto do pedido continua; produto que fica indisponível com o painel aberto não entra. Tempo medido no navegador local: venda simples 128 a 383 ms, típica (3 itens, um com opção e adicional) 406 a 676 ms. Testes: `e2e/pdv.spec.ts` (+2; o CA1 adianta o relógio do navegador para a releitura de 30 s).
- Fechamento da Fase 4: suíte completa (127 Rust, 46 de navegador, build do Vite), revisão independente (C-009: a venda usa `catalogo::preco_do_combo` e ganhou teste do adicional pago dentro do combo; teste de cores lia o seletor antigo do tema escuro), comanda da cozinha ocupa a coluna da fila e a conferência de borda de `e2e/telas.spec.ts` aceita a faixa que rola de lado; capturas `pdv-pedido` e `cozinha`; C-008 para a F7, C-005 para a F9, PU-016 (desconto sem história); build de release em 42 s.

## 2026-12-08 — Fase 3

- H26 categorias: tabela `categorias` com RLS forçada e no teste de cruzamento; `/categorias` lista para quem vê produtos e cria, renomeia, ordena (`PUT /categorias/ordem`) e exclui para quem edita; seeder dá à Lancheria do Zé Lanches, Porções, Bebidas e Sobremesas; item Categorias no grupo Catálogo do menu. Teste do CA2 com a H27 (D-30). Testes: `tests/categorias.rs` (3).
- H27 produtos: tabela `produtos` (preço em centavos, disponível, nome único na loja) com chave composta `(tenant_id, categoria_id)`, que recusa categoria de outra loja (CA3) e categoria com produto na exclusão (H26 CA2, D-30); `/produtos` por categoria, com edição na linha; Painel conta os produtos de verdade; seeder dá 9 produtos ao Zé, e os testes de "loja sem produtos" usam a Hamburgueria Centro. Testes: `tests/produtos.rs` (4), `e2e/catalogo.spec.ts` (2).
- H28 grupos de opções: tabelas `grupos_de_opcoes` e `opcoes` (RLS forçada, cruzamento, chaves compostas); regras em `src/catalogo.rs` (`problemas` e `preco_do_item`, com teste de unidade); grupo salvo com as opções em `/produtos/{id}/grupos` e `/grupos-de-opcoes/{id}`; página `/produtos/{id}/editar` com os grupos (design 6.3); produto com grupo inválido não fica disponível (D-31); X-Salada do exemplo ganha ponto da carne e adicionais. Testes: `tests/grupos_de_opcoes.rs` (3), `e2e/catalogo.spec.ts` (+1).
- H29 combos: combo é produto com `combo = true` (D-32); tabela `itens_do_combo` (RLS forçada, cruzamento) salva por `PUT /produtos/{id}/itens-do-combo`; escolhas são grupos cujas opções apontam para produtos comuns da loja (`opcoes.produto_id`); combo nasce indisponível e não fica vazio quando disponível; `catalogo::conferir_escolhas` e `catalogo::preco_do_combo` com teste de unidade; seeder ganha o "Combo X-Burger". Testes: `tests/combos.rs` (3), unidade em `src/catalogo.rs` (+2), `e2e/catalogo.spec.ts` (+1).
- H30 catálogo versionado: tabela `versoes_do_catalogo` (RLS forçada, cruzamento) que gatilhos nas cinco tabelas do catálogo sobem a cada alteração; a cascata de exclusão (que roda como dono da tabela) não sobe, porque a linha-mãe já subiu no mesmo comando; `GET /sync/catalogo?versao=N` devolve o catálogo inteiro da loja ativa em JSON quando há versão mais nova e 204 quando não há. Loja de banco já existente fica na versão 0 até a próxima alteração (a RLS forçada impede preencher na migration). Testes: `tests/sync_catalogo.rs` (3).
- Fechamento da Fase 3: suíte completa (115 Rust, 40 de navegador, build do Vite), revisão independente (um teste de cruzamento sem efeito corrigido; gatilho de `opcoes`, criação de produto e reordenação entraram no teste da H30), aparelho sem versão passa a receber o catálogo da loja na versão 0, grade de cinco telas com `grid-cols-1` (preço cortado no celular) e teste de transbordo em `e2e/telas.spec.ts`; C-009 no plano; build de release em 35 s.

## 2026-12-08 — Fase 2

- Cadência nova (pedido do usuário): por história, só os testes da história e dos módulos tocados, `cargo check`, `cargo fmt --check` e tipos; suíte completa, revisão, status, dashboard e relatório no fim da fase. Compilação: o rustc 1.100 já liga com `rust-lld` e o `profile.dev` já usa `debug = "line-tables-only"`; sem outro ganho possível sem pacote de sistema.
- H19 perfis padrão e matriz de permissões: `src/permissoes.rs` com a matriz; `acesso::exigir` e `acesso::autorizar` como ponto único; PDV, configurações e `/sync/eventos` conferem a permissão; `auth.permissoes` na página e menu filtrado por permissão; helper de teste dá a chave da matriz aos nomes padrão. Testes: `tests/permissoes.rs` (matriz por perfil, CA1 a CA3).
- H20 convite e aceite: tabela `convites` (RLS, só o hash do token, 7 dias, no teste de cruzamento); `/usuarios` lista pessoas e convites e convida; e-mail `ConviteParaLoja` pela fila; aceite público em `/convites/{loja}/{segredo}` cria a conta ou pede a senha de quem já tem, com limite de 5 tentativas por minuto; Gerente só convida Vendedor. Testes: `tests/convites.rs` (CA1 a CA4).
- H21 contador em várias lojas: nenhum código novo; o aceite da H20 já vincula a conta existente. Teste `tests/contador.rs` (CA1 sem usuário novo; CA2 três lojas no mesmo login e a comanda com falha de uma loja não aparece no Painel da outra).
- H22 perfis personalizados: `perfis.permissoes` (jsonb) e `limite_desconto` (0 a 100); `/perfis` lista e cria; só permissões do Gerente (D-29 [A]); módulo desligado recusa; `auth.permissoes` e `auth.perfil.limite_desconto` seguem o perfil. Testes: `tests/perfis.rs` (CA1 a CA3).
- H23 gestão de usuários: `PUT /usuarios/{vinculo}` muda perfil e ativo; último Proprietário ativo protegido com `FOR UPDATE` nos vínculos de dono; Gerente só mexe em vendedor; linha editável na página de Pessoas. Testes: `tests/usuarios.rs` (CA1 a CA3).
- H24 autorização sensível: tabela `auditorias` (RLS, no teste de cruzamento); `autorizacao::sensivel` confere Gerente ou Proprietário ativo da loja pela senha, grava ação, quem pediu, quem autorizou, motivo e hora, e limita 5 tentativas por minuto; recusa não grava nada. O painel lateral do PDV ficou como C-008 (F4), porque ainda não há ação sensível na tela. Testes: `tests/autorizacao.rs` (CA1 a CA3 e limite).
- H25 segundo fator: TOTP da RFC 6238 em `src/segundo_fator.rs` (HMAC-SHA1 com `hmac`, `sha1` e `data-encoding`, que já estavam no `Cargo.lock`); segredo cifrado em `users.totp_segredo`, último passo guardado contra repetição; `/seguranca` ativa (só Proprietário) e `/login/codigo` pede o código depois da senha, com 5 tentativas por minuto e 5 minutos de validade. Testes: `tests/segundo_fator.rs` (CA1 a CA3) e vetores da RFC no próprio módulo.
- C-007 loja nova para quem já tem conta: `GET /lojas/nova` e `POST /lojas` (handler `lojas`) criam loja, perfis padrão, vínculo de proprietário e configuração com `lojas::criar_para`, que divide o miolo com o cadastro; 5 lojas por minuto por pessoa; link "Criar outra loja" na escolha de lojas. Testes: `tests/lojas_novas.rs` (2) e `e2e/cadastro.spec.ts` (fluxo no navegador).

## 2026-12-08 — Fechamento da Fase 1: correções da revisão independente

O que foi feito (relatório em `docs/relatorios/fase-1.md`):
- Migration `cadastro_so_na_loja_em_criacao`: o INSERT da plataforma em `perfis` e `configuracoes_loja` só vale para a loja marcada em `app.loja_em_criacao` na transação do cadastro.
- Cadastro: até 5 por minuto por IP; mensagens de tamanho em português; senha com no máximo 128 caracteres; só a unicidade de `users.email` vira "já tem conta".
- Configurações: permissão no `authorize`, antes da validação; `WHERE tenant_id` nos UPDATE; 404 quando a loja não tem configuração.
- Interface: foco no primeiro campo com erro (`FocoNoPrimeiroErro`), erro dos módulos visível, "Aplicar modelo" com estado de envio e erro, confirmação ao sair com alteração não salva, `select` com o mesmo estilo dos campos.

Testes: política com `with_check` em `tests/isolamento.rs`; inserção da plataforma sem marca e com marca de outra loja, falha no último passo do cadastro e limite de cadastro em `tests/cadastro.rs`; 403 com corpo inválido e 404 sem configuração em `tests/configuracoes.rs`; foco no erro e confirmação ao sair em `e2e/cadastro.spec.ts` e `e2e/configuracoes.spec.ts`. Suíte completa passou (68 Rust, 35 de navegador).

Decisões: D-28 [A] (loja nova só pelo cadastro por enquanto; C-007 na Fase 2).

Dúvidas: nenhuma.

## 2026-12-08 — H18 Instalar o aplicativo e painel inicial com estados

O que foi feito:
- `resources/js/pwa.ts`: guarda o evento `beforeinstallprompt` e o esquece em `appinstalled` ou depois de usado; `usePodeInstalar` e `instalar`.
- Painel: botão "Instalar o Lancheiro" no cabeçalho só quando o navegador oferece; nome da loja ativa sob o título (`CabecalhoPagina` ganhou a linha `apoio`); o primeiro passo por fazer leva o selo "Próximo passo".
- `situacao.produtos` no painel: fica 0 até a tabela de produtos existir (F3, H26), quando vira contagem.

Testes: `tests/painel.rs` (CA2: nome da loja nas props, `situacao` adiada com `produtos` 0), `e2e/painel.spec.ts` (CA1 botão com evento simulado, some depois de usado e depois de `appinstalled`; CA2 nome da loja e próximo passo), `e2e/interface.spec.ts` olha o selo "Por fazer" no segundo passo, porque o primeiro agora é o próximo passo. Suíte completa passou (65 Rust, 34 de navegador).

Decisões: nenhuma nova.

Dúvidas: nenhuma.

## 2026-12-07 — H17 Proprietário altera a configuração da loja e reaplica o modelo

O que foi feito:
- `src/acesso.rs`: `exigir_proprietario`, com a mesma checagem de perfil do `exigir_quem_vende`.
- `handlers/configuracoes.rs`: `GET /configuracoes` mostra nome, telefone, modelo e módulos; `PUT /configuracoes` salva telefone e módulos na loja (RLS) e o nome em `lojas` (plataforma). `handlers/modelos_aplicados.rs`: `POST /configuracoes/modelo` troca o modelo e volta os módulos ao padrão dele, sem tocar em perfis, vínculos ou outra linha.
- O seeder passou a criar a configuração das lojas de demonstração (modelo completo), sem duplicar ao rodar de novo.
- Página `Configuracoes/Edit` na retaguarda, com confirmação antes de aplicar o modelo; item "Configurações" no menu só para o Proprietário.
- Correção de teste instável em `tests/agente_impressao.rs`: o teste do caminho local criava o cliente HTTP sem o provedor TLS e só passava quando outro teste do arquivo rodava antes.

Testes: `tests/configuracoes.rs` (CA1 nome, telefone e módulos salvos e campos inválidos recusados; CA2 modelo aplicado duas vezes sem mudar a contagem de perfis, vínculos e configuração, e a outra loja intacta; CA3 gerente, vendedor e contador recebem 403 nas três rotas), `e2e/configuracoes.spec.ts` (edição, confirmação do modelo e menu sem o item para o vendedor), `e2e/telas.spec.ts` com a tela nova. Suíte completa passou (64 Rust, 32 de navegador).

Decisões: nenhuma nova.

Dúvidas: nenhuma.

## 2026-12-07 — H16 Proprietário cria conta e loja com modelo pronto

O que foi feito:
- Migration `configuracoes_loja` (modelo, módulos em JSON, telefone), protegida por RLS; a plataforma ganhou INSERT sem leitura em `perfis` e `configuracoes_loja` (D-26).
- `src/lojas.rs`: `criar` insere usuário, loja, os quatro perfis padrão, o vínculo de proprietário e a configuração do modelo numa transação só. `src/models/configuracao.rs`: os três modelos e os dez módulos (D-27). `PERFIS_PADRAO` passou para `src/models/perfil.rs` e o seeder usa a mesma lista.
- Rotas `GET` e `POST /cadastro` (`handlers/cadastro.rs`): valida, cria, entra com a pessoa e abre o painel da loja nova. Página `Cadastro/Create` com a mesma placa do login e link entre as duas.

Testes: `tests/cadastro.rs` (CA1 usuário com hash, loja com identificador público, quatro perfis, vínculo de proprietário e painel aberto; CA2 configuração de cada modelo e modelo inválido recusado; CA3 e-mail repetido no campo e falha no meio sem sobra; CA4 duas lojas criadas só enxergam os próprios dados), `tests/cruzamento_lojas.rs` com a tabela nova, `tests/isolamento.rs` com as políticas `plataforma_cria` só de INSERT, `e2e/cadastro.spec.ts` (cadastro completo e e-mail repetido), `e2e/telas.spec.ts` com a tela de cadastro nos dois temas. Suíte completa passou (61 Rust, 30 de navegador).

Decisões: D-26 [A], D-27 [A].

Dúvidas: nenhuma.

## 2026-12-08 — Fechamento da Fase 0: correções da revisão independente

O que foi feito: a revisão independente da Fase 0 apontou 16 achados (F1 a F16); o resultado completo está em `docs/relatorios/fase-0.md`.
- Agente de impressão: gravação atômica da fila local, arquivo ilegível separado em `fila/invalidos/`, documento impresso marcado mesmo se o disco falhar, origem inválida recusa a partida.
- Servidor: resultado do agente autentica antes de validar; `documentos_impressao` com chave `(tenant_id, id)`; `PROXIES_CONFIAVEIS` para o bloqueio de login atrás de balanceador; seeder de demonstração recusa produção; assinatura do provedor falso sobre os bytes, comparada em tempo constante.
- Aparelho: fila contada e enviada por loja e por pessoa (D-24); o selo marca os primeiros passos do Painel.
- Testes fortalecidos: cruzamento exige o erro da RLS no INSERT, políticas e acesso da plataforma conferidos tabela a tabela, logout pelo cookie antigo, expiração por inatividade e renovação, PDV sem servidor com o Painel aberto pelo worker (mutação conferida), atualização adiada sem espera fixa.

Testes: `tests/impressao.rs` (+3), `tests/agente_impressao.rs` (+1), `tests/acesso.rs` (+2), `tests/demonstracao.rs` (+1), `tests/adaptadores.rs` (+1), `tests/isolamento.rs`, `tests/cruzamento_lojas.rs`, `tests/interface.rs`, `e2e/sincronizacao.spec.ts` (+1), `e2e/interface.spec.ts` (+1), `e2e/pdv-offline.spec.ts`, `e2e/atualizacao-versao.spec.ts`. Suíte completa passou (57 Rust, 29 de navegador).

Decisões: D-24 [A] (fila por loja e pessoa), D-25 [A] (permissões do papel de loja fora da RLS aceitas na Fase 0). Pendências aceitas C-004 a C-006 no plano.

Dúvidas: nenhuma.

## 2026-12-08 — Requisito novo: Pix em dois modos por loja (pedido do usuário)

O que foi feito, com autorização do usuário para editar requisitos, PRD, arquitetura e decisões só neste item:
- `docs/requisitos.md`: RF-10 ganhou CA5 a CA12 (Pix pela chave: cadastro validado por tipo, BR Code montado no aparelho com chave, valor exato e identificador da venda, QR grande e imprimível, "Confirmar recebimento" auditado, pendente destacado no fechamento, forma de pagamento própria); nota no RF-11 (modo 2); RN-15 (dois modos por loja) e RN-16 (alteração de chave ou credencial é sensível: só Proprietário, senha de novo, auditoria mascarada, e-mail a todos os proprietários); linha nova na matriz de permissões; INT-07 e INT-08; riscos R-14 e R-15; rastreabilidade.
- `docs/prd.md` versão 1.3, `docs/arquitetura.md` versão 0.4 (11.2.1 Pix pela chave e 11.2.2 fluxo da RN-16), D-23 [D].
- Plano: H100 (chave Pix da loja), H101 (QR Code e copia e cola no aparelho) e H102 (confirmação e fechamento) na Fase 5; a Fase 12 (modo 2) continua igual.
- Pendência PU-015: provedor real de e-mail; até lá o e-mail vai para o log e os testes usam `mail::fake`.

Testes: nenhum nesta entrada; os critérios viram testes nas histórias H100 a H102.

Decisões: D-23 [D] (pedido do usuário).

Dúvidas: nenhuma.

## 2026-12-07 — H99 Estrutura do aplicativo, temas e movimento (pedido do usuário)

O que foi feito:
- `docs/design.md`: seções novas 12 (Estrutura do aplicativo, com wireframes de computador e celular), 13 (Temas), 14 (Padrões de listagem, formulário e retorno) e 15 (Movimento); a regra de 150 ms da seção 4 passou a apontar para a 15.
- `resources/css/app.css`: tema escuro pelos mesmos nomes de token (`:root[data-tema='escuro']`), tokens novos `elevada`, `sobre-mostarda`, `sobre-ketchup`, `trilho` e `trilho-texto`; verde claro de `#1E7F4F` para `#1B7A4B` (4,41:1 sobre o fundo); durações e curvas de movimento como tokens, mais curtas no modo de operação; versão "menos movimento" das animações só com opacidade.
- Script no `<head>` de `resources/views/app.html` aplica o tema da última pessoa do aparelho antes da primeira pintura; `resources/js/tema.ts` guarda tema e menu recolhido por pessoa e faz a transição de cor na troca.
- Molduras: `layouts/Retaguarda.tsx` (barra superior, menu lateral recolhível com dica nos ícones, gaveta no celular) e `layouts/Operacao.tsx` (só o trilho, com botão Menu que abre a gaveta), ambas como layout persistente do Inertia, para a barra e o menu ficarem parados entre páginas. Peças em `components/navegacao.tsx` (menu em grupos filtrado por perfil, troca de loja, conexão, tema, menu da pessoa, gaveta) e `components/retorno.tsx` (avisos rápidos e confirmação destrutiva). `components/ui.tsx` ganhou esqueleto, cabeçalho de página, número animado e o botão de confirmação destrutiva; botão desativado sem transparência.
- Páginas refeitas: login com a placa da marca, Painel (indicadores do dia, primeiros passos com progresso, avisos, últimos pedidos e atalho; avisos e passos carregam depois, com esqueleto), PDV (busca com borda e foco automático só no computador, total em destaque com "R$"), erro e escolha de loja.
- Servidor: perfil da pessoa na loja ativa compartilhado com as telas (`auth.perfil`); troca de loja manda o aviso "Loja trocada para …"; o PDV responde 403 ao Contador (matriz de permissões: não vende nem opera caixa).
- Seeder: pessoas com nome de pessoa (José Almeida, Ana Souza, Bruno Lima; Marina Costa, Rafael Nunes, Júlia Martins; Carla Mendes).
- Bibliotecas com versão fixa: Radix (dialog, dropdown-menu, tooltip, toast), lucide-react, motion. `sonner` foi instalado e removido (movimento de 400 ms e aparência própria).
- Revisão `web-design-guidelines`: aplicados `theme-color` acompanhando o fundo do tema, foco automático da busca só no computador, foco visível na área de avisos, área segura do celular no rodapé do PDV e nos avisos, `scroll-padding-bottom` no modo de operação por causa do rodapé fixo, rótulo da área de avisos em português, foco de volta ao botão ao fechar a gaveta. Não aplicado: Title Case (o design pede frase normal em português); estado do menu na URL (é preferência da pessoa, não estado de página).

Testes: `e2e/telas.spec.ts` (login, Painel e PDV nos dois temas, em computador e celular, com capturas em `docs/relatorios/telas/`; contraste de 18 pares nos dois temas; tema por pessoa e aplicado sem o JavaScript do aplicativo; movimento visto sem e com "menos movimento"; sair com venda a sincronizar pede confirmação com foco no botão seguro; esqueleto e primeiros passos do Painel), `e2e/interface.spec.ts` e `e2e/acesso.spec.ts` reescritos para a estrutura nova (menu recolhido por pessoa, dica nos ícones, modo de operação com gaveta, troca de loja com aviso, Contador sem PDV), `tests/acesso.rs` (PDV para quem vende e 403 para o Contador; perfil compartilhado), `tests/interface.rs` (tokens do tema escuro e de movimento). Testes de PDV sem servidor e de atualização adiada continuam passando; o de atualização passou a esperar os avisos do Painel carregarem antes do deploy simulado, porque a carga adiada em voo atravessava o reinício do servidor e deixava o teste instável. Suíte completa passou (49 Rust, 27 de navegador).

Decisões: D-19 [D] (pedido do usuário, substitui D-18 no PDV), D-20 [A] (bibliotecas), D-21 [A] (tema e menu guardados no aparelho por pessoa), D-22 [A] (cardápio de exemplo fica para a F3).

Dúvidas: nenhuma.

## 2026-12-07 — Navegação: mesma barra e menu lateral em todas as telas (D-18)

O que foi feito, a pedido do usuário:
- `resources/js/layouts/Aplicacao.tsx`: barra superior comum (botão "Menu" à esquerda, marca, loja com "Trocar loja", pessoa e "Sair" com borda) e menu lateral com Painel e PDV, página atual marcada com barra `chapa` à esquerda. Computador: menu ao lado, aberto por padrão, lembra se foi fechado. Celular: menu por cima, com "Fechar", Esc, fundo escurecido e foco levado para dentro e devolvido ao botão.
- Retaguarda e Operação passaram a usar essa estrutura; no PDV o trilho fica fixo logo abaixo da barra.
- Revisão `web-design-guidelines`: aplicados `overscroll-behavior: contain` no menu, foco no menu do celular, nome de loja e de pessoa longos truncados, `translate="no"` na marca e `scroll-padding-top` de 7rem por causa da barra mais o trilho. Não aplicado: Title Case (o design pede frase normal em português).
- Plano: a partir da H26, o seeder dá à Lancheria do Zé um cardápio de exemplo (pedido do usuário; hoje não há tabela de produtos).

Testes: `e2e/interface.spec.ts` (painel e PDV com a mesma barra e menu, preferência de menu fechado lembrada, Sair pela barra; no celular o menu abre, fecha por botão e por Esc, com foco, e navega). Suíte completa passou.

Decisões: D-18 [D] (pedido do usuário).

Dúvidas: nenhuma.

## 2026-12-07 — H15 Dados de demonstração: duas lojas e usuários de cada perfil

O que foi feito: o seeder `database/seeders/mod.rs` (escrito na H09) ganhou os testes desta história. Nenhuma mudança no seeder.

Testes: `tests/demonstracao.rs` (CA1 vínculos exatos das duas lojas, com o mesmo contador nas duas, lidos loja por loja com o papel de loja, e login com a senha de demonstração; CA2 segunda execução não duplica lojas, perfis, usuários nem vínculos). Suíte completa passou (48 Rust, 13 de navegador).

Decisões: nenhuma nova.

Dúvidas: nenhuma.

## 2026-12-07 — H14 Sincronização idempotente de eventos do aparelho

O que foi feito:
- Migration `eventos_sincronizacao` (chave `tenant_id` + UUID do aparelho, usuário, aparelho, sequência, tipo, dados, horário no aparelho, estado `confirmado`/`conflito`/`rejeitado`, motivo), com RLS forçada e no teste de cruzamento.
- `src/sincronizacao.rs`: `POST /sync/eventos` (sessão, loja ativa, CSRF) processa o lote em ordem de aparelho e sequência. Cada evento é gravado uma vez por loja; reenvio devolve o resultado guardado sem novo efeito. Aplicação por tipo vazia: os tipos entram nas fases seguintes, e até lá todo evento fica `rejeitado` com o motivo "Tipo de evento desconhecido".
- Lote com evento de outra loja: 403; sessão sem loja ativa em rota JSON: 409 em vez de redirecionar.
- `resources/js/fila.ts`: `enviarPendentes` envia a fila da loja ativa em lotes de 100 com o token CSRF e grava o estado devolvido; o layout de operação envia a cada 5 segundos e quando a internet volta.

Testes: `tests/sincronizacao.rs` (CA1 e CA3 estado por evento e rejeitados gravados com motivo; CA2 reenvio com dados diferentes devolve o resultado anterior; CA4 sem sessão 401, sem loja ativa 409, evento de outra loja 403, nada gravado; mesmo UUID em duas lojas não colide; lote inválido 422), `e2e/sincronizacao.spec.ts` (PDV envia a fila e guarda o estado, inclusive no reenvio). Suíte completa passou (46 Rust, 13 de navegador).

Decisões: nenhuma nova.

Dúvidas: nenhuma.

## 2026-12-07 — Requisito novo: WhatsApp por conexão QR Code (RF-17, D-17)

O que foi feito: o usuário autorizou, só para este item, editar `docs/requisitos.md`, `docs/prd.md`, `docs/arquitetura.md` e `docs/decisoes.md`.
- RF-17 ganhou o quinto modo "Conexão por QR Code (não oficial)" e os CA5 a CA15; INT-06 e riscos novos (R-12 e R-13, ver entrada seguinte); RT-01 registra a exceção do serviço em Node.
- PRD 1.2 e arquitetura 0.3 (seção 11.4 e pasta `servicos/whatsapp/`).
- Decisão aprovada pelo usuário registrada como D-17 [D]. O usuário a chamou de D-10, mas esse número já é "Duas conexões nomeadas com papéis distintos", citada no código; a observação está na própria D-17.
- Plano: histórias H95 a H98 na Fase 11, depois da H74.

Testes: nenhum código mudou. Os testes estão previstos em cada história nova.

Decisões: D-17 [D] (aprovada pelo usuário). D-12 marcada como substituída pela D-16.

Dúvidas: a mensagem do usuário terminou cortada em "Testes automáticos do". Os testes foram planejados a partir dos critérios de aceite, com o Baileys simulado; se faltou alguma exigência de teste, ela entra quando o usuário reenviar o restante.

## 2026-12-07 — H13 Adaptadores fiscal e Pix/link com provedor falso

O que foi feito:
- `src/adapters/fiscal.rs`: trait `ProvedorFiscal` (autorizar, cancelar, inutilizar, consultar) e `FiscalFalso`, determinístico e em memória: a mesma nota gera a mesma chave de 44 dígitos e o mesmo protocolo; nota sem itens é rejeitada para exercitar o caminho de rejeição.
- `src/adapters/pagamentos.rs`: trait `ProvedorPagamento` (criar cobrança, consultar, cancelar, verificar webhook) e `PagamentoFalso`: chave de idempotência repetida devolve a mesma cobrança; a mesma chave com dados diferentes é recusada; webhook confere assinatura com o segredo da loja.
- Seção de configuração `Provedores` (`FISCAL_PROVEDOR`, `PAGAMENTO_PROVEDOR`, padrão `falso`); pedir um provedor que ainda não existe falha em vez de cair no falso. `.env.example` atualizado.

Testes: `tests/adaptadores.rs` (CA1 e CA3 contratos genéricos por trait, que o provedor real vai rodar nas Fases 12 e 13; CA2 duas instâncias dão o mesmo resultado; CA2 e CA4 o código dos adaptadores não usa rede nem lê ambiente ou credencial; CA4 padrão `falso` e provedor real recusado). Suíte completa passou (41 Rust, 12 de navegador).

Decisões: nenhuma nova. Ocorrência: com `npm run dev` ligado, o arquivo `public/hot` faz o servidor dos testes de navegador buscar assets no Vite e o teste da fonte falha; a suíte roda com o Vite de desenvolvimento desligado (anotado em `docs/status.md`).

Dúvidas: nenhuma.

## 2026-12-07 — H12 Fila de impressão e agente com impressora simulada

O que foi feito:
- Migration `fila_de_impressao`: tabelas `documentos_impressao` (UUID, loja, tipo, conteúdo, estado `pendente`/`impresso`/`falha`, tentativas, último erro) e `agentes_impressao` (só o SHA-256 do segredo), as duas protegidas por loja com RLS forçada e incluídas no teste de cruzamento.
- `src/impressao/`: `enfileirar`, `criar_agente` (token `{loja}.{agente}.{segredo}`, mostrado uma vez), `loja_do_agente` (401 para token ausente, errado, de outra loja ou revogado), `fila_da_loja` e `registrar_resultado` (falha conta tentativa e não desfaz impressão já feita; documento de outra loja dá 404).
- Rotas do agente fora do grupo web, sem sessão nem CSRF: `GET /agente/documentos` e `POST /agente/documentos/{id}/resultado` (`src/routes/agente.rs`).
- Agente (`src/impressao/agente.rs` e programa `examples/agente_impressao.rs`): impressora simulada que grava ESC/POS em arquivo; caminho com internet (`sincronizar`) e caminho local (`POST /imprimir` em 127.0.0.1, segredo no cabeçalho, CORS e Private Network Access); fila local em disco para nova tentativa; lista de impressos em disco, então o mesmo UUID imprime uma vez só pelos dois caminhos, mesmo depois de reiniciar.

Testes: `tests/impressao.rs` (CA1 documento nasce pendente; CA2 fila só da própria loja, tokens inválidos e revogado recusados, resultado em documento de outra loja recusado; CA3 ESC/POS gravado e estado `impresso`; CA4 falha conta tentativas e mantém na fila, no servidor e na fila local do agente; CA5 mesmo UUID não imprime duas vezes, inclusive após reiniciar), `tests/agente_impressao.rs` (sincronização com servidor dublê e caminho local com segredo), `tests/cruzamento_lojas.rs` com as duas tabelas novas. Suíte completa passou (35 Rust, 12 de navegador).

Decisões: D-15 [A] (cliente HTTP do agente com rustls e ring). A rota de consulta ficou `GET /agente/documentos` em vez de `POST .../consulta`; `docs/rotas-e-paginas.md` atualizado.

Dúvidas: nenhuma. A impressora física continua em `docs/pendencias-do-usuario.md`.

## 2026-12-07 — H11 Tempo real local: canal da cozinha por loja

O que foi feito:
- Canal privado `loja.{loja}.cozinha` em `src/routes/channels.rs`, autorizado só para quem tem vínculo ativo com a loja (consulta pela plataforma).
- Evento `PedidoConfirmado` (`src/events/mod.rs`) transmitido no canal da própria loja com payload mínimo (`pedido_id`, `numero`); a loja vai só no nome do canal. Quem dispara o evento é o PDV, a partir da Fase 4.
- `resources/js/tempo-real.ts`: camada única com Echo (`@laravel/echo-react`, `laravel-echo`, `pusher-js`), ligada só quando o build tem `VITE_REVERB_APP_KEY`. Feature `reverb` do framework habilitada para o servidor local (`laravel reverb:start`); `.env` de desenvolvimento usa `BROADCAST_CONNECTION=reverb` com credenciais locais.
- Exemplo de evento e ouvinte gerados pelo framework removidos.

Testes: `tests/tempo_real.rs` (CA1 e CA2 autorização do canal com Reverb configurado no teste, inclusive visitante recusado; CA3 `broadcast::fake` com canal e payload exatos; CA4 nenhum arquivo do frontend além de `tempo-real.ts` usa Echo ou Pusher). Suíte completa passou.

Decisões: nenhuma nova; D-05 segue adiada (produção). Não há teste de navegador com Reverb rodando: a latência real fica com a medição de piloto (PU-013).

Dúvidas: nenhuma.

## 2026-12-07 — H10 PDV instalável que abre sem servidor e atualização adiada

O que foi feito:
- `vite-plugin-pwa` com a configuração da arquitetura, seção 4: `public/sw.js` com escopo `/`, manifesto em `/build/manifest.webmanifest` (início em `/pdv`, ícone `public/icone.svg`), precache de assets e fonte, `NetworkFirst` só para a navegação de `/pdv`, visitas Inertia sempre na rede.
- `resources/js/fila.ts`: fila local mínima no IndexedDB (`lancheiro`/`eventos`, índice por estado) que conta pendências; o trilho mostra a contagem.
- `resources/js/pwa.ts`: registro do worker, adiamento da troca de versão com venda pendente (`inertia:location` e worker em espera) e `aplicarAtualizacao`, que recusa enquanto houver pendência. Aviso "Nova versão disponível" com "Atualizar agora" nos dois layouts. Sem gancho em `window`.
- A cópia do PDV guardada no aparelho é apagada no "Sair" e ao abrir o login, para não mostrar offline a tela de quem saiu.
- `scripts/servidor-e2e.sh` aceita `E2E_PORTA` e `E2E_SEM_MIGRAR`, para os testes que desligam o servidor subirem um próprio na porta 8101.

Testes: `e2e/pdv-offline.spec.ts` (CA1 manifesto, ícone e escopo do worker; CA2 recarga do PDV com o servidor desligado vinda do worker; CA3 o painel não abre sem servidor), `e2e/atualizacao-versao.spec.ts` (CA4: com venda pendente a página não recarrega e o aviso aparece, "Atualizar agora" recusa; com a fila vazia recarrega na versão nova). Os dois rodaram 3 vezes seguidas sem falha. Suíte completa passou.

Decisões: nenhuma nova. Ajuste em relação à prova: a contagem de pendências é lida a cada segundo desde o início da página, não só no PDV, porque a troca de versão pode chegar em qualquer tela.

Dúvidas: nenhuma. Safari, Firefox e aparelho real seguem em PU-007, PU-008 e PU-009.

## 2026-12-07 — H09 Login, bloqueio por tentativas, logout e troca de loja

O que foi feito:
- `POST /login` com `auth.validate` e mensagem própria ("E-mail ou senha incorretos."), limite de 5 falhas por minuto por e-mail e IP (`rate_limit`), loja escolhida automaticamente quando o usuário tem uma só. `POST /logout` limpa sessão e histórico (Inertia com histórico criptografado).
- `src/acesso.rs`: lojas do usuário (pela plataforma) e loja ativa da requisição (contexto). Middleware `exigir_loja` confere o vínculo ativo a cada requisição.
- Páginas `Auth/Login` e `Lojas/Escolher`; cabeçalho da retaguarda com loja, "Trocar loja", usuário e "Sair"; painel mostra o perfil do usuário na loja ativa (lido com `em_loja`).
- Dados compartilhados `auth.usuario`, `auth.loja`, `auth.lojas`.
- Seeder de demonstração adiantado da H15 (os testes de navegador precisam de usuários). A H15 acrescenta os testes dele.
- Achado do teste de navegador: o logout do framework grava `remember_token` com o papel de loja, que só lia `users`. Migration nova dá UPDATE só em `password`, `remember_token` e `updated_at`, com teste. Os testes Rust rodam como dono das tabelas (D-13) e não pegam esse tipo de falha; o servidor dos testes de navegador usa os papéis reais e pegou.

Testes: `tests/acesso.rs` (5: CA1 a CA5, incluindo expiração da sessão com o relógio do teste e vínculo desativado), `tests/isolamento.rs` (+1 colunas de `users` do papel de loja), `e2e/acesso.spec.ts` (2: senha errada; contador entra, escolhe, troca de loja e sai). Testes de navegador antigos passaram a entrar com usuário de demonstração. Suíte completa passou.

Decisões: nenhuma nova.

Dúvidas: nenhuma.

## 2026-12-07 — H08 Lojas, usuários, perfis e vínculos com RLS forçada

O que foi feito:
- Migrations `isolamento_por_loja` (permissão do dono para assumir os papéis, função `loja_atual()` que falha sem loja, função `lancheiro_proteger_tabela_de_loja`) e `lojas_perfis_vinculos` (lojas da plataforma; perfis e vínculos como tabelas de loja; FK composta garante que o perfil do vínculo é da mesma loja).
- `src/tenant.rs` com `em_loja` e `na_plataforma`, únicos pontos de acesso com papel e loja definidos.
- Models `Loja`, `Perfil`, `Vinculo`.
- Testes rodam como dono e trocam de papel com `SET LOCAL ROLE` (D-13); `PLATFORM_DATABASE_URL` vazio em `src/testing.rs`.

Testes: `tests/isolamento.rs` (CA1 papéis separados e sem BYPASSRLS; CA2 toda tabela com `tenant_id` com RLS forçada e política; CA3 sem loja a consulta falha e o dono não vê linhas; CA5 plataforma lê vínculos das duas lojas e não lê perfis), `tests/cruzamento_lojas.rs` (CA4 por SQL direto em cada tabela de loja: ler, atualizar, apagar, inserir e mover para a outra loja; por model e query builder em perfis; lista de tabelas igual ao catálogo). Mutação conferida: com a política trocada por `USING (true)` os testes de cruzamento falham. Suíte completa passou.

Decisões: nenhuma nova (aplicação da D-10 e da D-13). `users` do framework fica no lugar de `usuarios` da arquitetura; registrado na seção 6.4.

Dúvidas: nenhuma.

## 2026-12-07 — H07 Tokens de design, fonte Archivo e layouts base

O que foi feito:
- `resources/css/app.css` é o único arquivo de cor, tipografia, espaço e forma: as 10 cores do `docs/design.md`, paleta padrão do Tailwind desligada (`--color-*: initial`), escala de texto (placa, seção, produto, corpo, apoio), raio de 3 px, sem sombras, comanda com base serrilhada.
- Fonte Archivo variável (peso e largura) empacotada pelo `@fontsource-variable/archivo`; removidas as fontes externas e a página de boas-vindas gerada (WebGPU, imagens).
- Componentes base em `resources/js/components/ui.tsx`: botão principal, secundário e destrutivo, campo com rótulo/ajuda/erro, selo de estado, aviso, comanda, carregando, vazio e link para pular ao conteúdo.
- Layout de operação com o trilho (loja e caixa, conexão, vendas a sincronizar, operador) e layout de retaguarda com menu. Páginas `Painel/Index` e `PDV/Index` com estado vazio; página de erro em português.
- Revisão `web-design-guidelines`: aplicados link para pular ao conteúdo, hover só em botão ativo, `touch-action`, `scroll-padding-top` por causa do trilho fixo, `Intl.NumberFormat` para valores e `name`/`autocomplete` no campo. Não aplicado: título em caixa de título (o `docs/design.md` pede frase normal em português) e `theme-color` (entra com o manifesto na H10).

Testes: `tests/interface.rs` (3: nenhuma cor fora do `app.css`, tokens do design presentes, detector de cor), `e2e/interface.spec.ts` (6: fonte só do próprio servidor, trilho na ordem e "Sem internet" offline, menu da retaguarda, componentes no PDV com um só botão principal, página de erro, pular para o conteúdo). Suíte completa passou.

Decisões: nenhuma nova. O trilho lê os dados compartilhados `auth.loja`, `auth.caixa` e `auth.usuario`, nulos até a H09.

Dúvidas: nenhuma.

## 2026-12-07 — H06 Projeto real, versão fixada e suíte completa

O que foi feito:
- Projeto gerado com `laravel new` (Laravel for Rust 0.2.0, Inertia + React + TS + Vite + Tailwind) e trazido para a raiz, preservando `docs/`, `dashboard/`, `.github/` e `.claude/`.
- `Cargo.toml` fixa `laravel-rust = "=0.2.0"`; `Cargo.lock` versionado.
- Bancos `lancheiro_desenvolvimento`, `lancheiro_teste` e `lancheiro_e2e` e papéis `lancheiro_app_loja` e `lancheiro_app_plataforma` criados por `scripts/preparar-banco.sh` com o papel `lancheiro_dev` (senhas só no `.env`).
- Migration `papeis_da_aplicacao`: cria os papéis se faltarem e dá acesso às tabelas do framework (sessões, cache, filas; `users` só leitura para o papel de loja).
- `src/config/database.rs`: conexão `plataforma` registrada quando `PLATFORM_DATABASE_URL` existe (D-10, D-13).
- `scripts/suite.sh` (fmt, testes Rust, tipos, lint, build, Playwright) e `scripts/servidor-e2e.sh`.
- Playwright como dependência de desenvolvimento, com o Chrome da máquina (D-14).

Testes: `tests/projeto.rs` (5: `/up`, versão no `Cargo.toml` e no `Cargo.lock`, `.env` fora do Git e `.env.example` sem segredo, ordem e parada da suíte), `e2e/projeto.spec.ts` (abre a aplicação sem erro de script). Suíte completa passou.

Decisões: D-13 [A] (papéis por `SET LOCAL ROLE` nos testes), D-14 [A] (Chrome da máquina e servidor de e2e próprio).

Dúvidas: nenhuma. O CA3 do plano foi ajustado: a exigência de login na página inicial é da H09 (CA5).
- 2026-12-08 H42: documentos do caixa e do balcão ligam e desligam um a um (tabela documentos_ativos, com RLS e no cruzamento); sangria, suprimento, comprovante de pagamento e fechamento só entram na fila quando ativos. Fiscal, ficha, retirada e pré-conta ficam só na chave até as fases que criam esses documentos.
- 2026-12-08 PU-015: transporte SMTP (lettre, STARTTLS, TLS verificado) e comando email:teste; aguardando a senha de app no .env.
- 2026-12-08 PU-015: e-mail real pelo Resend (nativo do framework) com a chave do usuário; teste enviado. Domínio próprio ainda pendente.
- 2026-12-08 H43: estações da cozinha (tabela estacoes com RLS e no cruzamento), estação por categoria e padrão, comanda separada por estação com mesa/comanda; estação sem impressora segura a comanda na fila. D-40.
- 2026-12-08 H44: pareamento do agente por código de uso único (15 min, só o hash no banco, tabela codigos_de_pareamento com RLS e no cruzamento), troca por token, revogação na tela Impressoras; teste do agente com o mesmo documento pelos dois caminhos.
- 2026-12-08 H45: falha de impressão no PDV com "Tentar de novo" e descarte autorizado com motivo (estado descartado ligado à auditoria); teste de navegador com agente pareado pela tela. D-41.
- 2026-12-08 H46: reimpressão como documento novo ligado ao original (dono e original_id em documentos_impressao), marca de cópia, tela Impressões no menu Operação; vendedor só o próprio, contador recusado.
- 2026-12-08 Revisão da Fase 6: FK composta do agente no código de pareamento (migration 000027, teste de agente de outra loja), hora da reimpressão conferida contra o relógio do banco, 403 e 404 no PUT de impressora, ficha do balcão gerada pela venda quando ativa (RF-18 CA2); retirada, pré-conta e cupom fiscal viram C-010.
- 2026-12-08 Suíte da Fase 6: servidor do e2e com `MAIL_MAILER=log` (o `.env` de desenvolvimento usa o Resend e os testes não podem enviar e-mail real); teste do selo no Painel busca o passo pelo nome, porque a impressora vira feita quando outro teste pareia agente.
- 2026-12-08 PU-015: e-mail só no log por padrão; envio real só com `LANCHEIRO_EMAIL_REAL=sim` e nunca no ambiente de testes; transportes Resend e SMTP próprios descartam destinatário de exemplo (`.test`, `example.com`); testes exigem `.env.testing` e zeram credenciais externas; `tests/servicos_externos.rs` falha se a suíte puder usar e-mail, Pix, fiscal ou WhatsApp reais ou se o servidor dos testes de navegador perder as travas.
- 2026-12-08 H42 parcial (C-010): cupom fiscal, retirada e pré-conta aparecem desativados na tela Impressoras com a etapa em que chegam e o servidor recusa ligá-los (`impressao::DOCUMENTOS_FUTUROS`); teste de integração e `e2e/impressoras.spec.ts` em loja própria; grade da tela sem estourar no celular. Regra nova na definição de feito: história com critério pela metade fica parcial.
- 2026-12-08 C-011: testes de navegador novos rodam em loja própria (`lojaPropria` em `e2e/ajuda.ts`, cadastro com categoria e produto); `e2e/falha-impressao.spec.ts` passou para loja própria e termina desligando o agente pela tela; os antigos migram quando o arquivo for alterado.
- 2026-12-08 Suíte da Fase 6: o teste da falha de impressão conferia o 401 antes de o servidor revogar o agente (com a confirmação aberta, o resto da página fica oculto e o botão "sumia" antes da resposta); agora espera o aviso "Agente revogado".
- 2026-12-08 Fase 6 fechada: suíte completa (199 Rust, 56 de navegador, build do Vite), revisão independente com quatro correções, os três ajustes pedidos (e-mail só no log, H42 parcial, testes novos em loja própria), relatório `docs/relatorios/fase-6.md`, release em 273 s, tag `fase-6`.
- 2026-12-08 H47 cadastro de cliente: tabela `clientes` (RLS forçada, cruzamento) com nome, telefone e CPF ou CNPJ opcional guardados só com dígitos; validação em `src/clientes.rs` (reusa CPF e CNPJ do Pix); tela Clientes no grupo Clientes para quem vende, contador recebe 403 (D-42). Testes: `tests/clientes.rs` (CA1, CA2 e perfis), unidade em `src/clientes.rs`, `e2e/clientes.spec.ts` em loja própria, captura `clientes`.
- 2026-12-08 Suíte otimizada a pedido do usuário: completa de 523 s para 152 s, navegador de 421 s para 115 s (6 processos, cada um com servidor e banco copiado do modelo, sessão reaproveitada, animações desligadas, senha com custo 4), testes Rust num binário só com dependências em `opt-level = 1`, conjunto rápido `scripts/rapido.sh` em 27 s; três estados compartilhados corrigidos nos testes. Relatório `docs/relatorios/tempo-da-suite.md`.
- 2026-12-08 H48 endereços do cliente: tabela `enderecos_de_cliente` (RLS forçada, chave composta com o cliente, cruzamento), página `/clientes/{cliente}` com a lista e o formulário (referência opcional, D-43); cliente de outra loja responde 404. Testes: `tests/integracao/enderecos_de_cliente.rs` (CA1, CA2 e chave composta), `e2e/clientes.spec.ts` em loja própria.
- 2026-12-08 Auditoria de segredos em todo o histórico do Git (93 commits; refs master, origin/master e tags fase-0 a fase-6; sem stash), só leitura. Comandos: `git log --all --full-history --name-only -- '.env' '.env.*'`, `git log --all -p` com busca por chave do Resend (`re_…`), `*_PASSWORD`/`*_KEY`/`*_SECRET`/`*_TOKEN` com valor, URL de banco com senha, chave privada, `base64:` de APP_KEY, e os valores reais do `.env` e do `.env.testing` (contagem, sem imprimir). Resultado: nenhum segredo. `.env` e `.env.testing` nunca entraram em commit (só `.env.example`, com o marcador `SENHA`); chave do Resend, senhas de e-mail, senhas de banco, APP_KEY e REVERB_APP_SECRET reais: 0 ocorrências. Encontrados e não sigilosos: a senha `password` do PostgreSQL descartável do CI (`.github/workflows/ci.yml`); a VITE_REVERB_APP_KEY do `.env` igual à do `.env.example` antigo (chave pública, vai para o navegador; gerar outra na publicação); `dono@gmail.com`, endereço fictício no teste de unidade de `src/email.rs`; hosts SMTP só em comentário e no relatório da Fase 6, sem usuário nem senha.
- 2026-12-08 Custo de senha: 12 fora dos testes (padrão do framework e `.env.example`); 4 só em `src/testing.rs` (testes Rust) e `scripts/servidor-e2e.sh` (testes de navegador). Teste `projeto::o_custo_de_senha_fora_dos_testes_e_seguro` falha se o padrão ou o exemplo ficarem abaixo de 12 ou se outro arquivo mexer no custo (conferido: falhou com `BCRYPT_ROUNDS` em `src/app.rs`). `opt-level = 1` só em `[profile.dev.package."*"]`, sem perfil de release alterado (teste `projeto::a_otimizacao_leve_fica_fora_do_release`). Entrega sem endereço: coberta pelo RF-05 CA1 na H68, anotada na D-43; não é pendência.
- 2026-12-08 H49 cliente na venda: `vendas.cliente_id` opcional com chave composta; `venda_criada` aceita `cliente_id` e rejeita cliente que não é da loja; PDV escolhe o cliente (lista vem com a página); página do cliente lista as compras só com número, data e total (RN-10, sem fiado); vendedor vê só as próprias vendas no histórico (mesma regra da reimpressão). Testes: `tests/integracao/cliente_na_venda.rs` (CA1 a CA3), `e2e/clientes.spec.ts` (PDV ao histórico).
- 2026-12-08 H50 LGPD do cliente: `clientes.anonimizado_em` (telefone pode ficar vazio só no cliente excluído), exportação `cliente-{id}.json` e exclusão por anonimização, só pelo Proprietário (D-44), com auditoria sem dado pessoal; vendas mantidas; cliente excluído some da lista, da página e do PDV. Ajudante `comum::vender` compartilhado pelos testes de cliente. Testes: `tests/integracao/lgpd_do_cliente.rs` (CA1, CA2), `e2e/clientes.spec.ts` (exportar e excluir em loja própria).
- 2026-12-08 H51 correções de venda: tabela `saidas_de_correcao` (RLS forçada, chaves compostas, cruzamento), `vendas.situacao` com cancelada e estornada, `itens_da_venda.devolvidos`, `pagamentos.revertido_em`; regras em `src/correcoes.rs` (D-45) com testes de unidade dos efeitos; `autorizacao::quem_autoriza` separado da gravação, para a correção e a auditoria irem numa transação; o registrado do caixa desconta as saídas. Tela `/vendas` com o painel lateral de autorização (C-008). Testes: `tests/integracao/correcoes_de_venda.rs` (CA1 a CA5), `e2e/vendas.spec.ts` (devolução, estorno e botão desligado sem internet). Outra sessão trabalhava no mesmo diretório (reenvio de convite e QR Code do segundo fator); o commit da H51 levou só os arquivos e trechos desta história.
- 2026-12-08 Fechamento da Fase 7: revisão independente sem achado grave; reforços na H51 (a venda só muda se ainda está na situação lida, `CHECK` contra devolver mais do que foi vendido testado no banco, falta de autorizador testada nas quatro ações, cinco nomes de evento de correção recusados pela fila). Suíte completa: a 1ª parou na formatação de `e2e/clientes.spec.ts`; a 2ª falhou em 8 testes de navegador porque o `npm run dev` estava ligado (o `public/hot` desviava os assets para `localhost:5173`), corrigido com a raiz sem `hot` em `scripts/servidor-e2e.sh` e no teste de atualização; a 3ª passou (225 Rust nos commits, 69 de navegador, 171 s). Release em 77 s. Os horários das entradas da H50 e da H51 no painel estavam errados (14:40 e 15:40, à frente do relógio); corrigidos para 13:41 e 13:55, os horários dos commits. C-012 (venda cancelada na fila da cozinha) para a F9.
- 2026-12-08 H52 insumos e ficha técnica: tabelas `insumos` e `itens_da_ficha` (RLS forçada, chaves compostas, cruzamento; item da ficha é do produto ou da opção, nunca dos dois); quantidades em milésimos com `estoque::milesimos` (testes de unidade); tela `/insumos` no grupo Estoque e seção Ficha técnica na edição do produto, com uma ficha por opção (D-46). Testes: `tests/integracao/insumos.rs` (CA1, CA2), `e2e/estoque.spec.ts` em loja própria, captura `insumos`. O rótulo que envolvia o `select` somava o texto das opções ao nome acessível; o rótulo passou a apontar o campo por `htmlFor`.
- 2026-12-08 H53 fornecedores: tabela `fornecedores` (RLS forçada, cruzamento; documento só com dígitos, conferido também no banco), tela `/fornecedores` no grupo Estoque só para Proprietário e Gerente (D-47), reaproveitando a validação de CPF e CNPJ do cliente. O teste de navegador achou o campo de edição com "CNPJ" na frente do número (o formato de exibição), que o servidor recusava; o campo passou a vir só com os dígitos. Testes: `tests/integracao/fornecedores.rs` (CA1), `e2e/estoque.spec.ts` em loja própria, captura `fornecedores`.
- 2026-12-08 H54 compras e entrada: tabelas `compras` e `itens_da_compra` (RLS forçada, chaves compostas com fornecedor e insumo, cruzamento; quantidade e custo maiores que zero também no banco); custo médio ponderado em `estoque::custo_medio`, sem ponto flutuante, com testes de unidade (saldo zerado ou negativo usa o custo da entrada); a entrada trava o insumo (`FOR UPDATE`) e grava saldo e custo anteriores no item (D-48). Tela `/compras` com prévia do total. Testes: `tests/integracao/compras.rs` (CA1 a CA3), `e2e/estoque.spec.ts` em loja própria, captura `compras`.
- 2026-12-08 H55 baixa por ficha técnica: tabela `movimentos_de_estoque` (RLS forçada, chaves compostas com insumo, venda, item e auditoria, cruzamento; `itens_da_venda` ganhou `UNIQUE (tenant_id, id)`); `estoque::baixar_venda` numa consulta com a ficha do produto, das opções e dos produtos do combo, travando os insumos em ordem de id; `estoque::reverter_venda` proporcional ao que foi baixado, chamada pela correção (cancelamento e devolução; estorno e reabertura não mexem, D-49). Aviso de estoque insuficiente na tela Insumos. Testes: `tests/integracao/baixa_de_estoque.rs` (CA1 a CA3, ficha alterada depois da venda, estorno, produto sem ficha), `e2e/estoque.spec.ts` (PDV, aviso e devolução em loja própria).
- 2026-12-08 H56 perdas e ajustes: tipos `perda` e `ajuste` em `movimentos_de_estoque` com coluna `motivo` e `CHECK` de motivo, de venda só na baixa e na reversão e de perda negativa (migration 000037); `estoque::movimentar` passou a receber um `Movimento` e devolver o saldo anterior; página `/insumos/{insumo}` com o histórico e os dois lançamentos (D-50). Testes: `tests/integracao/perdas_e_ajustes.rs` (CA1, CA2, recusas no banco, perfis e outra loja), `e2e/estoque.spec.ts` em loja própria.
- 2026-12-08 Correção do commit da H56 (`71b3812`): o `web.rs` filtrado para não levar os trechos da outra sessão saiu sem as três rotas da história (o script parou num `assert` e o índice ficou com a versão anterior); o `cargo check` da árvore filtrada passou porque as rotas não são conferidas na compilação. Commit seguinte só com as rotas; no índice, `web.rs` agora sai de edições conferidas uma a uma contra o arquivo do último commit.
- 2026-12-08 H57 inventário: tabelas `inventarios` (um aberto por loja, índice único parcial) e `itens_do_inventario` (RLS forçada, chaves compostas, cruzamento); movimento `inventario` ligado ao inventário (migration 000038); contagem salva aos poucos e conclusão em `conclusoes_de_inventario`, com a diferença contra o saldo da conclusão (D-51). Testes: `tests/integracao/inventario.rs` (contagem, perda no meio, diferença, ajuste, item não contado, segundo aberto recusado no banco, perfis e outra loja), `e2e/estoque.spec.ts` em loja própria, captura `inventario`.
- 2026-12-08 H58 mínimo e insuficiente: `configuracoes_loja.estoque_insuficiente` (avisar ou bloquear, migration 000039); `estoque::faltas` com a mesma ficha da baixa; `POST /estoque/conferencia` chamada pelo PDV ao abrir o pagamento, só com internet; regra mudada só pelo Proprietário em `/regra-de-estoque`; aviso de mínimo na tela Insumos e contagem no Painel para quem vê o estoque (D-52). Testes: `tests/integracao/estoque_minimo.rs` (CA1, CA2, fila nunca bloqueada, perfis e outra loja), `e2e/estoque.spec.ts` (aviso, bloqueio e aviso no PDV, em loja própria).
- 2026-12-08 Fechamento da Fase 8: revisão independente sem tabela nem teste com problema. Ajustes na H58 CA2: o PDV recebe a regra com a página, e com "Bloquear" a conferência com erro do servidor não deixa vender (só falha de rede segue, D-52). O teste de navegador confere erro 500, venda sem internet com "Bloquear" e a mensagem de "Avisar". No inventário, as respostas da perda e da reabertura passaram a ser conferidas. Suíte completa: a 1ª falhou em 7 testes de navegador (captura da retaguarda com 19 telas passou de 30 s, dividida em dois testes sem mudar o tempo limite; máquina disputada por testes Rust rodados ao mesmo tempo); a 2ª falhou no seletor do aviso da H50 (texto repetido na região de avisos, agora `exact`); a 3ª passou (240 Rust nos commits, 80 de navegador, 218 s). Release em 98 s. As capturas de Pessoas, Segurança e pagamento do PDV ficam fora do commit: mostram mudanças da outra sessão.
- 2026-12-08 H59 parcial (C-013): o PDV mostra "Conferindo o estoque…" no toque e desliga os botões de receber enquanto confere (a conferência da H58 esperava a rede antes de qualquer resposta: 841 ms com a rede lenta, medido sem a mudança); o fechamento do caixa sem internet diz o motivo. Teste `e2e/operacao-sem-internet.spec.ts` em loja própria: toque com 800 ms de latência e 50 KB/s, medido do `pointerdown` à primeira mudança na tela (produto, forma de pagamento e receber, todos abaixo de 200 ms); trilho com "Sem internet" e 1 e 2 vendas a sincronizar; abrir e fechar caixa, cancelar, estornar e reabrir desativados com o motivo. Pix pela chave segue sem internet (D-23); desconto, link, Pix automático e NFC-e entram com as próprias histórias (D-53).
- 2026-12-08 H60 limites sem internet: `situacaoDoLimite` em `resources/js/fila.ts` (500 eventos ou 12 h por aparelho, aviso em 80%), lida a cada segundo com a contagem do trilho; aviso no modo de operação (`components/aviso-de-limite.tsx`) e PDV sem receber no limite (D-54). Testes em `e2e/operacao-sem-internet.spec.ts`, enchendo a fila do aparelho com eventos de teste (399 sem aviso, 400 com aviso, 500 bloqueia; 9 h sem aviso, 10 h com aviso, 12 h bloqueia); ao sincronizar, a venda volta. O teste achou dois erros dele mesmo: "0 vendas a sincronizar" casava dentro de "300 vendas", e a internet desligava antes de a fila acabar de subir. Agora o teste espera o texto exato.
- 2026-12-08 H61 conflitos de sincronização: `vendas.revisao` (migration 000040) preenchida por `vendas::revisao` quando a venda chega com versão do catálogo diferente da atual (preço, produto desativado ou opção removida, com testes de unidade); recusa por permissão em `sincronizacao::sem_permissao` grava `conflito`; tela Vendas com "Para revisar" e lista de conflitos para Gerente e Proprietário (D-55). Testes: `tests/integracao/conflitos_de_sincronizacao.rs` (CA1 a CA3, reenvio do conflito, outra loja); `movimentos_do_caixa::perfil_que_so_vende_nao_movimenta_caixa` passou a esperar `conflito`. Na primeira rodada depois da migration nova, vários testes falharam ao subir a aplicação; a segunda passou sem mudança (preparo do banco de testes com a migration nova; não voltou nas rodadas seguintes). Banco de desenvolvimento estava 8 migrations atrás (toda a Fase 8): migrate rodado.
- 2026-12-08 H62 venda sem rede: segredo do caminho local por loja (migration 000041), mostrado na tela Impressoras e entregue ao PDV com agente pareado; `resources/js/impressao-local.ts` pergunta `/up` e, sem resposta, manda a comanda ao agente em 127.0.0.1:9123 com o UUID que segue na venda (`comanda_local`); o servidor grava a comanda com esse UUID e o agente não reimprime (D-56). Testes: `tests/integracao/venda_sem_rede.rs` (lote com venda, pagamento e sangria reenviado sem duplicar; comanda única com o UUID; segredo só com agente) e `e2e/operacao-sem-internet.spec.ts` H62 com o servidor próprio desligado de verdade (a comanda chega ao endereço local com o segredo; ao religar, a fila sobe, a fila do agente tem a mesma comanda e a venda aparece uma vez). O primeiro teste de navegador travou porque o aparelho é guardado por endereço (o caixa estava aberto no outro servidor). `ON CONFLICT (id)` não serve: a chave de `documentos_impressao` não é só o id.
- 2026-12-08 Falha ao subir a aplicação nos testes, causa achada: depois de qualquer recompilação, a impressão digital do build muda e os bancos de teste (um por linha de execução) se reconstroem todos ao mesmo tempo; cada reconstrução apaga dezenas de tabelas num comando só, e juntas esgotam a tabela de locks do PostgreSQL ("out of shared memory"), sem superusuário para aumentar `max_locks_per_transaction`. Reproduzido com `touch src/lib.rs` (19 testes falhando). Correção em `src/testing.rs`: o provider `UmBancoPorVez` pega a vez no registro e solta no próprio boot, que roda depois do provider do banco (espera no máximo 2 min; app solto sem boot devolve a vez); o preparo do banco fica em fila, os testes seguem em paralelo. Duas rodadas seguidas depois de recompilar: 198 passaram. É a falha "na primeira rodada depois da migration" registrada na H61.
- 2026-12-08 H63 atualização com PDV real: `pwa.ts` ganhou `marcarVendaAberta`, chamada pelo PDV quando há itens lançados; venda aberta segura o 409 do Inertia e o "Atualizar agora", que agora diz o motivo da recusa (D-57). Testes em `e2e/atualizacao-versao.spec.ts`, em loja própria e servidor próprio: venda aberta com deploy simulado (visita cancelada, pedido intacto, recusa com o motivo; recebida e enviada, a versão nova entra e a venda aparece uma vez em Vendas); venda real pendente com `sw.js` novo em espera (recusa sem recarregar, o novo segue em espera; com a fila enviada, `SKIP_WAITING` e `controllerchange` trocam a página), o que fecha a C-004. Conferido que o teste da venda aberta falha sem a mudança. O teste antigo do arquivo passou para loja própria (C-011). O menu da operação fica atrás do botão "Menu" e continua aberto depois da visita cancelada; o teste o fecha.
- 2026-12-08 Divisão do trabalho com a outra sessão (sistemalancheiro-master-ca), que o usuário também pôs no modo autônomo: esta sessão segue F9, F10, F11 e o que vier depois; a outra faz só a F14 (H84 a H90), com migrations `2026_12_08_9000NN`, decisões a partir de D-90, stage só dos próprios trechos e aviso antes da suíte completa. Durante a H63, o `rapido.sh` falhou no cruzamento por causa da tabela `contas`, da F14 em andamento na árvore; a H63 não mexe em Rust.
- 2026-12-08 H84 contas a pagar e a receber (Fase 14, feita por esta sessão em paralelo com a F9 a F11 da outra; migrations `9000NN`, decisões a partir de D-90): tabela `contas` (RLS forçada, cruzamento; tipo, origem, valor, vencimento e status checados no banco; parcelas ligadas por `grupo`, migration 900001); divisão do valor em `financeiro::dividir`, com teste de unidade; parcelas mensais num `INSERT … generate_series` com `make_interval`, que leva o dia 31 ao último dia do mês curto; tela `/contas` no grupo Financeiro (D-90). Testes: `tests/integracao/contas.rs` (CA1 com quatro contas e as recusas de validação; CA2 com vendedor recusado, contador só lendo e a outra loja sem ver). Data sem hora vinda do servidor ganhou `dia()` em `formatos.ts`: `data()` passa por `new Date`, e "2026-12-10" viraria 09/12 no fuso de Brasília.
- 2026-12-08 H85 baixa parcial e cancelamento: tabela `baixas_de_conta` (RLS forçada, chave composta com a conta, cruzamento) e colunas de pago e cancelamento em `contas`, com `CHECK` de pago até o valor e de cancelamento completo (migration 900002); regra em `financeiro::baixar` com testes de unidade (parcial, quitação, acima do saldo, conta quitada ou cancelada); rotas `POST /contas/{conta}/baixas` e `/contas/{conta}/cancelamento`; tela Contas com saldo, histórico e os dois formulários por conta, com o número da parcela no rótulo (D-91). Testes: `tests/integracao/baixas_de_conta.rs` (CA1 e CA2 com recusas sem efeito e quitação; CA3 com motivo, quem cancelou e baixas mantidas; perfis e outra loja).
- 2026-12-08 Pendências da F9 antes do fechamento. C-012: a fila da cozinha recebe a situação da venda; cancelada ou estornada aparece "não preparar", riscada, com "Tirar da fila" (D-58); testes `tests/integracao/cozinha.rs` (cancelamento pela rota de correção) e `e2e/cozinha.spec.ts` (estorno pela tela Vendas). C-005: o login já apagava a cópia do PDV (H10), sem teste; regra da sessão sem rede em D-59 e teste `e2e/sessao-sem-rede.spec.ts`, conferido que falha sem a limpeza. C-006 investigada sem mudança de código: a versão do Inertia é o hash do manifesto do Vite (`laravel-rust-http` `inertia::config`), e o manifesto só é relido a cada pedido com `APP_DEBUG` ligado (`view::assets`, `watch(config.app.debug)`); assim, um pedido em andamento quando o teste troca o manifesto pode sair com a versão nova sem 409. Em produção, com `APP_DEBUG=false`, o manifesto fica em cache e a versão não muda dentro do processo. C-004 fechada na H63.
- 2026-12-08 Fechamento da F9. Revisão independente (só leitura, três perguntas da cadência): todo CA com teste, nenhum teste enfraquecido, nenhuma tabela nova. Correções: comanda local com `ON CONFLICT (tenant_id, id)` em vez de conflito sem alvo; teste da comanda local com separação por estação; "0 vendas a sincronizar" com texto exato em `e2e/operacao-sem-internet.spec.ts`; C-005 como aceita como regra (D-59). Suíte completa: a 1ª rodada teve 16 falhas de navegador por "pool timed out" com carga média 60 na máquina (processos de outros projetos); a 2ª passou sem mudança em teste, 256 Rust e 90 de navegador em 258 s. Relatório em `docs/relatorios/fase-9.md`; commit e tag `fase-9` em 2026-12-09 (a gravação do relatório ficou parada à espera do usuário).
- 2026-12-09 H64 cardápio publicado (commit 14:21): `configuracoes_loja.cardapio_publicado` (migration 000042), tela `/cardapio-digital` para Proprietário e Gerente com link pelo identificador público e QR Code; `/cardapio/{loja}` sem login, só produtos disponíveis, 404 fora do ar. Testes: `tests/integracao/cardapio.rs` (CA1, CA2).
- 2026-12-09 H65 e H66 pedido no cardápio (commit 14:27): painel de opções do PDV reaproveitado no cardápio; o pedido entra pelo `vendas::criar` com canal `cardapio`, número `C{n}`, comanda e ficha, em nome do Proprietário mais antigo (D-60); catálogo diferente do atual recusa e recarrega; 10 pedidos por minuto por IP e 30 por loja. Testes: `tests/integracao/cardapio.rs`, `e2e/cardapio.spec.ts`.
- 2026-12-09 H67 e H68 taxa e delivery (commit 14:36): tabelas `taxas_por_bairro`, `faixas_de_distancia` (000044) e `entregadores` (000045), todas com RLS forçada e no cruzamento; regra fixa, por bairro ou por distância em linha reta (D-61); cotação pública `/cardapio/{loja}/taxa`; painel `/entregas` com entregador e status; o cliente acompanha pelo link. Testes: `tests/integracao/entregas.rs`, unidade em `src/entrega.rs`.
- 2026-12-09 H69 delivery no PDV (commit 14:39): "Como recebe" no PDV (balcão, entrega, retirada); entrega exige cliente e endereço dele. Taxa no PDV ficou como C-014. Testes: `entregas.rs::entrega_do_pdv_exige_cliente_e_endereco`, `e2e/delivery-pdv.spec.ts`.
- 2026-12-09 C-010 retirada (commit 18:27, junto com a pré-conta da F11): `vendas::imprimir_retirada` depois dos itens gravados, no PDV e no cardápio, por `gerar_se_ativo`; a retirada saiu de `DOCUMENTOS_FUTUROS` (D-63). A primeira versão chamava antes de gravar os itens e o documento saía vazio; o teste pegou.
- 2026-12-09 C-014 taxa no PDV (commit 18:40): o PDV calcula a taxa pela regra (fixa, bairro sem acento) ou o operador digita; o servidor aceita de R$ 0 a R$ 500 e o pagamento cobre itens mais taxa (D-62). Teste `entregas.rs::entrega_do_pdv_cobra_a_taxa`.
- 2026-12-09 Fechamento da F10. A revisão independente (três perguntas da cadência) achou: H65 CA3 passava pela recusa de versão, não pela indisponibilidade; combo sem teste no cardápio; mensagens não conferidas nas recusas de bairro, área e obrigatória; "retirado" só em unidade; telas da F10 fora de `e2e/telas.spec.ts`; plano e status desatualizados; C-014 sem decisão. Correções: o teste da H65 CA3 lê a versão nova entregue pela página e confere "indisponível"; combo no `e2e/cardapio.spec.ts`; mensagens conferidas com `assert_json_path_where`; retirada levada até "retirado" em `entregas.rs`; capturas de cardápio digital, entrega, entregas, mesas, WhatsApp, fluxo, relatórios e cardápio público; regra fixa de R$ 5,00 no `e2e/delivery-pdv.spec.ts` (recebe R$ 12,00); D-62 e D-63. Antes, a suíte completa achou duas quebras da F11 (cliente do WhatsApp em `src/adapters` e o teste do 403 da Configuração), corrigidas em 1844c6f.
- 2026-12-09 H70 mesas (commit 14:45): tabela `mesas` com RLS forçada e no cruzamento; mapa em `/mesas` com Livre ou Ocupada escrito e o valor em aberto; índice único de comanda aberta por mesa; módulo desligado responde 404 e os módulos passaram às props compartilhadas (`auth.modulos`) para o menu.
- 2026-12-09 H71 e H72 garçom e comanda por pessoa (commit 14:50): tabela `comandas`; cada envio do garçom vira venda com canal `mesa` e número `M{n}`; `vendas::criar_no_servidor` junta os caminhos do cardápio e da mesa. Testes: `tests/integracao/mesas.rs`, `e2e/mesas.spec.ts` em 390x844.
- 2026-12-09 H73 divisão da conta (commit 14:54): igual (resto na primeira), por item e por pessoa, calculada em `components/conta-da-mesa.tsx`; cada parte reparte o pagamento pelas vendas em aberto (`mesas::repartir`) e passa por `pagamentos::registrar`; Pix na mesa fica para depois.
- 2026-12-09 H74 modos de WhatsApp (commit 15:03): desligado, manual, link e API oficial; webhook assinado com o provedor falso; o que não confere fica pendente com o motivo (tabela `pedidos_whatsapp`).
- 2026-12-09 H95 serviço por QR Code (commit 15:10): `servicos/whatsapp` em Node e TypeScript com Baileys 7.2.0 fixado, só em 127.0.0.1 com segredo, sessão cifrada (AES-256-GCM), reconexão com espera crescente e webhook com HMAC; 8 testes com a conexão simulada na suíte.
- 2026-12-09 H96 a H98 (commits 15:16, 15:24 e 15:32): adaptador `WhatsAppPorQrCode`, mensagens recebidas (`mensagens_whatsapp`, retenção de 30 dias), conexão pelo Proprietário com aviso aceito e estado no trilho, resposta automática e avisos de status pela fila (`fila_whatsapp`) com intervalo, limite por minuto e validade.
- 2026-12-09 Revisão das F10, F11 e F14 (commits das 18:27 às 18:36): a fila do WhatsApp não tinha agendamento (agora a cada 5 s, `src/console/mod.rs`); pagamento em dinheiro na mesa abaixo da parte passou a ser recusado; webhook limitado por loja; envio só a quem escreveu nas últimas 24 horas; "Liberar mesa" para mesa sem pendência; pré-conta impressa (C-010).
- 2026-12-09 Fechamento da F11. A suíte completa da F10 achou o cliente do serviço em `src/adapters` (só interfaces e falsos sem rede) e o teste do 403 da Configuração lendo a prop compartilhada `auth.modulos`; corrigidos em 1844c6f (D-67). Revisão independente: a janela de 24 horas mudou o H98 CA3 sem decisão nem teste; intervalo "variável" sem teste; varredura contra envio em massa só em duas pastas; limite do webhook conferido como "não 429"; trilho só no estado do QR Code; escuta local sem teste; `mesas::dividir_por_item` sem uso. Correções: D-64 a D-67; plano, RF-17 CA10 e arquitetura alinhados à D-66; teste com conversa de 25 horas que não libera; intervalo medido em três envios (entre 4 e 9 s e diferente entre eles); varredura de todo `src/`; status 403 exato da outra loja; trilho "reconectando" no `e2e/whatsapp.spec.ts`; teste de que o serviço só escuta em 127.0.0.1; `dividir_por_item` apagada.
