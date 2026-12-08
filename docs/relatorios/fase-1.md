# Relatório da Fase 1 — Criar loja, login e configuração inicial

Data: 2026-12-08. Histórias: H16 a H18. Tag: `fase-1`.

## O que ficou pronto

- Cadastro da loja por autoatendimento (H16):
  - conta, loja, os quatro perfis padrão, o vínculo de proprietário e a configuração do modelo, numa transação só;
  - três modelos prontos (D-27): só delivery, balcão + mesas e hamburgueria completa;
  - e-mail repetido mostra o erro no campo, e o foco vai para ele;
  - até 5 cadastros por minuto por IP.
- Configuração da loja só para o Proprietário (H17):
  - nome, telefone e módulos ligados em `/configuracoes`;
  - reaplicar um modelo volta os módulos ao padrão dele sem duplicar perfis, pessoas ou configuração;
  - gerente, vendedor e contador recebem 403, mesmo com formulário inválido;
  - sair da tela com alteração não salva pede confirmação.
- Instalação e painel inicial (H18):
  - botão "Instalar o Lancheiro" quando o navegador oferece; usado ou instalado, ele some;
  - nome da loja ativa sob o título do Painel;
  - o primeiro passo por fazer aparece como "Próximo passo" (loja sem produto: cadastrar o primeiro).

## Como testar

Pré-requisitos: os mesmos da Fase 0 (container `lancheiro-pg` ligado e `.env` preparado). As senhas do banco ficam só no `.env`.

1. Na pasta `SistemaLancheiro/`:

   ```bash
   . "$HOME/.cargo/env"
   cargo run -- migrate
   cargo run -- db:seed
   npm run build
   cargo run
   ```

2. Abra http://localhost:8000.

Usuários de demonstração (senha `lancheiro123`): os mesmos da Fase 0, por exemplo `proprietario@lancheriadoze.test` (José Almeida, Proprietário) e `vendedor@lancheriadoze.test` (Bruno Lima, Vendedor).

Passos sugeridos:

1. Na tela de login, clique em "Criar minha loja". Preencha os dados, escolha um modelo e clique em "Criar loja". O Painel da loja nova abre com o nome dela sob o título.
2. Tente criar outra loja com o mesmo e-mail: o erro aparece no campo E-mail, que recebe o foco.
3. Entre como José Almeida e abra "Configurações" no menu:
   - mude o telefone e desligue "Mesas"; clique em "Salvar configurações" e recarregue a página;
   - escolha outro modelo e clique em "Aplicar modelo"; confirme no diálogo; os módulos mudam para o padrão do modelo;
   - altere um campo e clique em "Painel" no menu: o navegador pede confirmação.
4. Entre como Bruno Lima: "Configurações" não aparece no menu, e `/configuracoes` responde "Sem permissão".
5. No Chrome, o botão "Instalar o Lancheiro" aparece no Painel quando o navegador considera o aplicativo instalável (ícone de instalação na barra de endereço). Depois de instalado, o botão some.

## Revisão independente

Feita por um agente separado sobre `git diff fase-0..HEAD`. Resultado: 0 achados altos, 6 médios e 8 baixos confirmados, além de 2 suspeitas.

| # | Gravidade | Achado | O que foi feito |
|---|---|---|---|
| 1 | Média | A política `plataforma_cria` deixava a plataforma inserir perfil e configuração em qualquer loja | Corrigido: migration `2026_12_08_000003` limita o INSERT à loja marcada em `app.loja_em_criacao` na mesma transação. Testes: `tests/isolamento.rs` confere o `with_check`; `tests/cadastro.rs` tenta inserir sem a marca e com a marca de outra loja |
| 2 | Média | `POST /cadastro` sem limite de tentativas permitia descobrir e-mails e criar lojas em série | Corrigido: 5 por minuto por IP. Teste: o sexto cadastro recebe 429 |
| 3 | Média | Loja sem configuração: as rotas diziam "salvo" sem salvar | Corrigido: 404 quando o UPDATE não altera nenhuma linha. Teste: `loja_sem_configuracao_responde_404`. Não houve preenchimento retroativo na migration: não existe loja em produção, e o seeder cria a configuração das lojas de demonstração |
| 4 | Média | Mensagens de tamanho máximo em inglês e campos sem `maxLength` | Corrigido: mensagens em português e `maxLength` nos campos. A senha ganhou limite de 128 caracteres (suspeita 16) |
| 5 | Média | O foco não ia para o primeiro campo com erro; erros de módulos não apareciam | Corrigido: componente `FocoNoPrimeiroErro` nos dois formulários, e o erro de módulos aparece com `role="alert"`. Testes no navegador nos dois formulários |
| 6 | Média | Quem já tem conta não consegue criar outra loja (UC-01 pede proprietário autenticado) | Decisão D-28 [A]; pendência C-007 para a Fase 2 |
| 7 | Baixa | Validação antes da permissão: um gerente com formulário inválido recebia 422 | Corrigido: `authorize` chama a checagem de Proprietário antes da validação. Teste com corpo inválido esperando 403 |
| 8 | Baixa | UPDATE sem `WHERE` (protegido só pela RLS) | Corrigido: `WHERE tenant_id = loja` nos dois UPDATE |
| 9 | Baixa | Nome da loja e configuração salvos em duas transações | Aceito (ver Problemas conhecidos): a D-10 separa o papel de loja e o de plataforma |
| 10 | Baixa | Qualquer violação de unicidade virava "e-mail já tem conta" | Corrigido: só a constraint de `users.email` |
| 11 | Baixa | O teste de falha no cadastro só cobria a falha no segundo passo | Corrigido: o teste força falha no último passo (configuração) com um trigger e confere que nada sobra |
| 12 | Baixa | `situacao.produtos` é constante 0 | Aceito até a H26 (marcado com `ponytail:` no código). Ver Problemas conhecidos |
| 13 | Baixa | O botão de instalação some mesmo se a pessoa cancelar | Não alterado: o navegador aceita `prompt()` uma vez só por evento. Depois de um cancelamento, o botão volta quando o navegador oferecer de novo |
| 14 | Baixa | "Aplicar modelo" sem estado de envio e sem erro visível; sem aviso de alteração não salva | Corrigido: botão desligado com "Aplicando…", erro em aviso e confirmação ao sair com alteração. Teste no navegador da confirmação ao sair |
| 15 | Suspeita | A H16 CA2 fala em "valores padrão" além dos módulos | Sem mudança: ainda não há valor de configuração além dos módulos. Os próximos (taxa de entrega, impressoras) entram com as fases deles |
| 16 | Suspeita | Senha sem tamanho máximo | Corrigido junto com o 4 |

Sem achado: seeder rodando duas vezes, reaplicar modelo, nome alterado fora da loja ativa, CSRF, fixação de sessão e funcionalidade sem RF.

## Checklist de interface

- [x] As telas novas usam a estrutura do aplicativo (D-19):
  - Configurações e Painel ficam na retaguarda;
  - o cadastro usa a mesma placa do login.
- [x] Funcionam nos dois temas, com capturas em computador e celular em `docs/relatorios/telas/` (cadastro, configurações e Painel).
- [x] Os formulários seguem a seção 14 do `docs/design.md`:
  - erro embaixo do campo e foco no primeiro campo com erro;
  - confirmação antes de aplicar o modelo, com o foco no botão seguro;
  - confirmação ao sair com alteração não salva.
- [x] Revisão com `web-design-guidelines` nas telas novas:
  - aplicado: `select` com cor de texto, borda e foco iguais aos do `Campo`, `autocomplete` no nome da loja, `maxLength` nos campos e "…" nos estados de envio;
  - não aplicado: Title Case, porque o design pede frase normal em português.
- [x] Movimento: nada novo além dos tokens existentes.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Cadastro | ![](telas/cadastro-claro-computador.png) | ![](telas/cadastro-escuro-celular.png) |
| Configurações | ![](telas/configuracoes-claro-computador.png) | ![](telas/configuracoes-escuro-celular.png) |
| Painel | ![](telas/painel-claro-computador.png) | ![](telas/painel-escuro-celular.png) |

## Problemas conhecidos

- C-007 (D-28): quem já tem conta ainda não cria uma segunda loja. Entra na Fase 2.
- O Painel conta produtos como 0 até existir a tabela de produtos (H26, Fase 3). Por isso o teste da H18 CA2 só passa a depender de dado real nessa fase.
- Salvar configurações grava o telefone e os módulos (papel de loja) e depois o nome (papel de plataforma). São duas transações: se a segunda falhar, o nome fica como estava e a tela mostra erro.
- A mensagem de modelo inválido no cadastro é a padrão do framework, em inglês. A página só oferece os três modelos válidos, então só aparece para quem envia o formulário fora dela.
- Pendências da Fase 0 seguem como estavam: C-003 a C-006 e D-25.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado: 68 testes Rust e 35 de navegador passando.

Linhas da saída, sem o registro de requisições do servidor de teste (`[WebServer]`):

```text
==> cargo fmt --check
==> cargo test
     Running unittests src/lib.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cc504ae9a4df68d3/out/app-cc504ae9a4df68d3)
test impressao::escpos::tests::inicia_escreve_sem_acento_e_corta ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/main.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/33c2f4e3aa4270a5/out/sistema_lancheiro-33c2f4e3aa4270a5)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/acesso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b0cbd7e94a95bad0/out/acesso-b0cbd7e94a95bad0)
test senha_fica_com_hash_e_senha_errada_nao_entra ... ok
test loja_sem_vinculo_responde_404_e_rota_sem_login_vai_para_o_login ... ok
test atras_do_balanceador_o_bloqueio_vale_so_para_quem_errou ... ok
test logout_encerra_a_sessao_no_servidor ... ok
test sessao_expira_por_inatividade_e_uso_renova ... ok
test cinco_falhas_bloqueiam_a_proxima_tentativa ... ok
test usuario_com_duas_lojas_troca_a_loja_ativa ... ok
test pdv_abre_para_quem_vende_e_nao_para_o_contador ... ok
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
     Running tests/adaptadores.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2bd1ebf6645b1c70/out/adaptadores-2bd1ebf6645b1c70)
test assinatura_do_falso_cobre_os_bytes_do_corpo ... ok
test adaptadores_nao_usam_rede_nem_leem_credencial ... ok
test provedor_de_pagamento_falso_cumpre_o_contrato ... ok
test provedores_falsos_sao_deterministicos ... ok
test provedor_fiscal_falso_cumpre_o_contrato ... ok
test provedor_padrao_e_o_falso ... ok
test provedor_real_ainda_nao_e_aceito ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
     Running tests/agente_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c65a5c747c090cd4/out/agente_impressao-c65a5c747c090cd4)
test origem_invalida_impede_a_partida_do_caminho_local ... ok
test caminho_local_exige_o_segredo_e_imprime ... ok
test sincronizar_imprime_a_fila_do_servidor_e_informa_os_resultados ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
     Running tests/cadastro.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/176eeff67aece6e6/out/cadastro-176eeff67aece6e6)
test loja_nova_nao_enxerga_dados_de_outra_loja ... ok
test plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando ... ok
test cadastro_cria_usuario_loja_perfis_e_vinculo_de_proprietario ... ok
test cadastro_tem_limite_por_ip ... ok
test erro_no_cadastro_nao_deixa_nada_pela_metade ... ok
test cada_modelo_aplica_a_configuracao_inicial ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
     Running tests/configuracoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cc1624486a2edc3e/out/configuracoes-cc1624486a2edc3e)
test reaplicar_modelo_nao_duplica_nada ... ok
test loja_sem_configuracao_responde_404 ... ok
test proprietario_altera_nome_telefone_e_modulos ... ok
test so_o_proprietario_mexe_na_configuracao ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s
     Running tests/cruzamento_lojas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a81e66ce90b1f37b/out/cruzamento_lojas-a81e66ce90b1f37b)
test toda_tabela_com_tenant_esta_no_teste_de_cruzamento ... ok
test model_e_query_builder_da_loja_a_nao_alcancam_a_loja_b ... ok
test sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
     Running tests/demonstracao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/27c8d189a39e32cb/out/demonstracao-27c8d189a39e32cb)
test seeder_de_demonstracao_recusa_producao ... ok
test seeder_cria_duas_lojas_com_um_usuario_por_perfil ... ok
test seeder_roda_duas_vezes_sem_duplicar ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s
     Running tests/impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/ffe4c17e3d851e21/out/impressao-ffe4c17e3d851e21)
test falha_ao_registrar_o_impresso_nao_imprime_de_novo ... ok
test arquivo_corrompido_nao_trava_a_fila_local ... ok
test falha_no_caminho_local_fica_na_fila_do_agente ... ok
test mesmo_documento_nao_imprime_duas_vezes ... ok
test documento_nasce_pendente_na_fila_da_loja ... ok
test mesmo_uuid_de_documento_em_outra_loja_nao_colide ... ok
test impressao_simulada_grava_escpos_e_marca_impresso ... ok
test agente_nao_informa_resultado_de_documento_de_outra_loja ... ok
test agente_busca_so_a_fila_da_propria_loja ... ok
test falha_mantem_na_fila_e_conta_tentativas ... ok
test token_invalido_nao_acessa_a_fila ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
     Running tests/interface.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/4f50f5405f5dd87d/out/interface-4f50f5405f5dd87d)
test a_deteccao_de_cor_reconhece_os_formatos ... ok
test o_app_css_tem_as_cores_do_design_e_desliga_a_paleta_padrao ... ok
test so_o_app_css_define_cor ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests/isolamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/f3c39f4b39d6a95a/out/isolamento-f3c39f4b39d6a95a)
test toda_tabela_com_tenant_tem_rls_forcada ... ok
test os_papeis_da_aplicacao_sao_separados_do_dono_das_tabelas ... ok
test o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios ... ok
test consulta_de_loja_sem_loja_ativa_falha ... ok
test a_plataforma_le_vinculos_e_nao_le_outras_tabelas_de_loja ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
     Running tests/painel.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/19673e4013344b9e/out/painel-19673e4013344b9e)
test painel_traz_o_nome_da_loja_e_a_loja_vazia ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s
     Running tests/projeto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/254ba97d9f20ac72/out/projeto-254ba97d9f20ac72)
test a_suite_roda_todas_as_etapas_e_para_no_primeiro_erro ... ok
test a_versao_do_framework_fica_fixada ... ok
test o_lockfile_registra_a_versao_fixada ... ok
test o_env_fica_fora_do_git_e_o_exemplo_nao_tem_segredo ... ok
test a_rota_de_saude_responde ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running tests/sincronizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/38d7f2b791aa3ba0/out/sincronizacao-38d7f2b791aa3ba0)
test lote_invalido_e_recusado_com_o_campo ... ok
test lote_responde_o_estado_de_cada_evento_e_guarda_os_rejeitados ... ok
test evento_repetido_devolve_o_resultado_anterior_sem_novo_efeito ... ok
test mesmo_uuid_em_outra_loja_nao_colide ... ok
test lote_sem_sessao_ou_de_outra_loja_e_recusado ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
     Running tests/tempo_real.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/23f1869b66393ea4/out/tempo_real-23f1869b66393ea4)
test o_frontend_usa_uma_camada_unica_de_tempo_real ... ok
test pedido_confirmado_vai_so_para_a_cozinha_da_loja ... ok
test so_quem_tem_vinculo_assina_a_cozinha_da_loja ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
==> verificação de tipos do frontend
==> lint e formatação do frontend
==> build do Vite
✓ 3309 modules transformed.
✓ built in 1.33s
==> testes de navegador (Playwright)
Running 35 tests using 1 worker
  ✓   1 e2e/acesso.spec.ts:5:1 › senha errada mostra o erro no campo e não entra (2.6s)
  ✓   2 e2e/acesso.spec.ts:16:1 › o contador entra, escolhe a loja, troca de loja e sai (6.5s)
  ✓   3 e2e/acesso.spec.ts:40:1 › o contador não vê o PDV no menu e o endereço responde sem permissão (3.4s)
  ✓   4 e2e/atualizacao-versao.spec.ts:32:1 › com venda pendente a versão nova espera; com a fila vazia ela entra (8.0s)
  ✓   5 e2e/cadastro.spec.ts:3:1 › o proprietário cria a loja pelo cadastro e cai no painel dela (4.0s)
  ✓   6 e2e/configuracoes.spec.ts:7:1 › o proprietário altera telefone e módulos e reaplica o modelo da loja (7.8s)
  ✓   7 e2e/configuracoes.spec.ts:52:1 › o primeiro campo com erro recebe o foco (3.4s)
  ✓   8 e2e/configuracoes.spec.ts:61:1 › quem não é proprietário não vê Configurações no menu (2.4s)
  ✓   9 e2e/interface.spec.ts:6:5 › base visual › a fonte Archivo vem do próprio servidor, sem nenhum endereço externo (818ms)
  ✓  10 e2e/interface.spec.ts:26:5 › base visual › o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem (2.9s)
  ✓  11 e2e/interface.spec.ts:49:5 › base visual › a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho (2.8s)
  ✓  12 e2e/interface.spec.ts:70:5 › base visual › o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa (8.4s)
  ✓  13 e2e/interface.spec.ts:94:5 › base visual › o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação (4.1s)
  ✓  14 e2e/interface.spec.ts:123:5 › base visual › no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas (7.1s)
  ✓  15 e2e/interface.spec.ts:151:5 › base visual › os componentes base aparecem no PDV com um só botão principal (3.3s)
  ✓  16 e2e/interface.spec.ts:185:5 › base visual › selo e aviso aparecem no Painel com o estado em texto e a cor do tom (3.8s)
  ✓  17 e2e/interface.spec.ts:202:5 › base visual › a página de erro explica em português e oferece o caminho de volta (740ms)
  ✓  18 e2e/interface.spec.ts:213:1 › quem usa teclado pula direto para o conteúdo (2.9s)
  ✓  19 e2e/painel.spec.ts:21:1 › CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado (2.2s)
  ✓  20 e2e/painel.spec.ts:40:1 › CA2: a loja sem produtos vê o nome da loja e o próximo passo (2.4s)
  ✓  21 e2e/pdv-offline.spec.ts:8:1 › o build gera manifesto, ícone e /sw.js com escopo / (1.1s)
  ✓  22 e2e/pdv-offline.spec.ts:28:1 › depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não (5.0s)
  ✓  23 e2e/projeto.spec.ts:3:1 › a aplicação abre no navegador sem erro de script (341ms)
  ✓  24 e2e/sincronizacao.spec.ts:26:1 › o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio (12.8s)
  ✓  25 e2e/sincronizacao.spec.ts:51:1 › evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão (7.8s)
  ✓  26 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no computador (4.5s)
  ✓  27 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no celular (5.0s)
  ✓  28 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no computador (4.5s)
  ✓  29 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no celular (5.1s)
  ✓  30 e2e/telas.spec.ts:107:1 › todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas (1.0s)
  ✓  31 e2e/telas.spec.ts:117:1 › o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar (12.4s)
  ✓  32 e2e/telas.spec.ts:188:1 › sem preferência de movimento, menu, gaveta e menus suspensos se deslocam (4.9s)
  ✓  33 e2e/telas.spec.ts:198:1 › com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor (5.1s)
  ✓  34 e2e/telas.spec.ts:211:1 › sair com venda a sincronizar pede confirmação, com o foco no botão seguro (8.3s)
  ✓  35 e2e/telas.spec.ts:234:1 › o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso (3.3s)
  35 passed (2.8m)
```
