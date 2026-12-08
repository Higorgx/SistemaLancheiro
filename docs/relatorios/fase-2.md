# Relatório da Fase 2 — Usuários, perfis e permissões

Data: 2026-12-08. Histórias: H19 a H25 e a pendência C-007. Tag: `fase-2`.

Primeira fase com a cadência nova: por história, só os testes dela e dos módulos que ela toca. A suíte completa, a revisão e a documentação ficam para o fim da fase.

## O que ficou pronto

- Perfis padrão e permissões (H19):
  - os quatro perfis (Proprietário, Gerente, Vendedor, Contador) seguem a matriz de `docs/requisitos.md`, definida em `src/permissoes.rs`;
  - toda rota de loja passa por um único ponto de verificação (`acesso::exigir`), que responde 403 sem dados;
  - o menu mostra só o que o perfil pode abrir.
- Convite e aceite (H20):
  - o Proprietário convida por e-mail; o Gerente só convida Vendedor;
  - o link vale 7 dias e só uma vez; o banco guarda só o hash do token;
  - quem não tem conta cria a conta no aceite; quem tem conta confirma a senha e ganha o vínculo.
- Contador em várias lojas com o mesmo login (H21).
- Perfis personalizados (H22): com o módulo ligado, o Proprietário cria perfis com permissões escolhidas e limite de desconto. As permissões exclusivas do Proprietário não podem ser dadas (D-29 [A]).
- Gestão de pessoas (H23): mudar o perfil e desativar o vínculo. A loja nunca fica sem Proprietário ativo, e o Gerente só edita Vendedor.
- Autorização sensível (H24): serviço que confere e-mail e senha de um Gerente ou Proprietário ativo e grava a auditoria com o motivo. Ainda sem tela: o painel lateral do PDV entra na Fase 4 (C-008).
- Segundo fator do Proprietário (H25): código de 6 dígitos de aplicativo autenticador (TOTP, RFC 6238), pedido depois da senha. O segredo fica cifrado e o mesmo código não vale duas vezes.
- Loja nova para quem já tem conta (C-007): "Criar outra loja" na escolha de lojas. A pessoa vira Proprietária da loja nova com a mesma conta.

## Como testar

Pré-requisitos: os mesmos das fases anteriores (container `lancheiro-pg` ligado e `.env` preparado). As senhas do banco ficam só no `.env`.

1. Na pasta `SistemaLancheiro/`:

   ```bash
   . "$HOME/.cargo/env"
   cargo run -- migrate
   cargo run -- db:seed
   npm run build
   cargo run
   ```

2. Abra http://localhost:8000.

Usuários de demonstração (senha `lancheiro123`):
- `proprietario@lancheriadoze.test` (José Almeida, Proprietário);
- `gerente@lancheriadoze.test` (Ana Souza, Gerente);
- `vendedor@lancheriadoze.test` (Bruno Lima, Vendedor);
- `contador@lancheiro.test` (Carla Mendes, Contador nas duas lojas).

Passos sugeridos:

1. Entre como José Almeida e abra "Pessoas":
   - convide um e-mail novo como Vendedor. O e-mail vai para o log do servidor (não há provedor de e-mail real, PU-015); copie o link dele;
   - numa janela anônima, abra o link, crie a senha e entre. A pessoa nova aparece em "Pessoas";
   - abra o mesmo link de novo: ele é recusado.
2. Ainda em "Pessoas", mude o perfil de Bruno Lima e clique em "Salvar". Tente desmarcar "Ativo" no próprio José: a loja não fica sem Proprietário.
3. Em "Configurações", ligue "Perfis personalizados". Em "Perfis", crie "Caixa da noite" com algumas permissões e um limite de desconto.
4. Em "Segurança", ative o segundo fator com um aplicativo autenticador (Google Authenticator, por exemplo). Saia e entre de novo: depois da senha, o sistema pede o código.
5. Entre como Bruno Lima (Vendedor): o menu não mostra Pessoas, Perfis, Segurança nem Configurações, e `/usuarios` responde "Sem permissão".
6. Entre como Carla Mendes: a escolha de lojas mostra as duas lojas.
7. Na escolha de lojas (`/lojas`), clique em "Criar outra loja", dê um nome e escolha o modelo. O Painel da loja nova abre, e a loja antiga continua na lista.

## Revisão independente

Feita por um agente separado sobre `git diff fase-1..HEAD`, limitada às três perguntas da cadência. Sem revisão de estilo.

| Pergunta | Resposta | Ressalvas e o que foi feito |
|---|---|---|
| Algum critério de aceite está sem teste real? | Não | Todos os CAs de H19 a H25 têm teste que falha se o comportamento quebrar (tabela abaixo). Duas ressalvas: (1) a H24 só tem o serviço testado; nenhuma tela chama esse serviço ainda. Fica como C-008 (Fase 4), já no plano. (2) "403 sem dados" só era conferido em `/configuracoes`. Corrigido: `tests/permissoes.rs` confere 403 e ausência dos dados em `/pdv`, `/configuracoes`, `/usuarios`, `/perfis` e `/seguranca` para cada perfil sem permissão |
| Algum teste foi enfraquecido, pulado ou não verifica nada? | Não | Nenhum `#[ignore]`, `test.skip` ou asserção removida. Duas asserções frouxas, corrigidas: a sincronização de quem pode vender agora exige 200 (antes "diferente de 403"), e a pessoa desativada agora é mandada para `/lojas` sem nenhuma loja (antes "diferente de 200") |
| Alguma tabela de loja está sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não | As tabelas novas (`convites`, `auditorias`) usam `lancheiro_proteger_tabela_de_loja` e estão em `tests/cruzamento_lojas.rs`. O teste `toda_tabela_com_tenant_esta_no_teste_de_cruzamento` falha se surgir outra fora da lista |

Critério de aceite e teste que o cobre:

| CA | Teste |
|---|---|
| H19 CA1 | `tests/permissoes.rs` `loja_nova_tem_os_quatro_perfis_com_a_matriz` e `cada_perfil_padrao_segue_a_matriz` |
| H19 CA2 | `tests/permissoes.rs` `cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao`; rotas novas também em `convites.rs`, `perfis.rs`, `segundo_fator.rs` e `usuarios.rs` |
| H19 CA3 | `tests/permissoes.rs` `permissoes_chegam_a_pagina_e_a_rota_confere_mesmo_assim` |
| H20 CA1 a CA4 | `tests/convites.rs`: `proprietario_convida_e_o_email_vai_pela_fila`, `aceite_cria_conta_nova_ou_vincula_a_existente`, `token_invalido_vencido_ou_usado_e_recusado`, `gerente_so_convida_vendedor_e_vendedor_e_contador_nao_convidam` |
| H21 CA1 e CA2 | `tests/contador.rs` `contador_atende_varias_lojas_com_o_mesmo_login` |
| H22 CA1 a CA3 | `tests/perfis.rs`: `proprietario_cria_perfil_com_permissoes_e_limite`, `perfil_personalizado_so_faz_o_que_permite`, `modulo_desligado_impede_criar_perfil` |
| H23 CA1 a CA3 | `tests/usuarios.rs`: `proprietario_muda_perfil_e_desativa_vinculo`, `ultimo_proprietario_nao_sai`, `gerente_so_edita_vendedor` |
| H24 CA1 a CA3 | `tests/autorizacao.rs`: `gerente_ou_proprietario_autoriza_e_fica_na_auditoria`, `autorizador_inadequado_e_recusado_sem_auditoria` |
| H25 CA1 a CA3 | `tests/segundo_fator.rs`: `proprietario_ativa_com_um_codigo_valido`, `login_pede_o_codigo_e_recusa_o_errado`, `codigo_novo_abre_a_sessao`, `outros_perfis_entram_sem_codigo` |
| C-007 | `tests/lojas_novas.rs` (2) e `e2e/cadastro.spec.ts` |

Depois da revisão entrou a C-007, planejada para esta fase. Ela não cria tabela e tem testes próprios (`tests/lojas_novas.rs` e `e2e/cadastro.spec.ts`).

## Tempo por história com a cadência nova

Medido pelos horários dos commits:
- H19 a H25: de 00:16 (fechamento da Fase 1) a 00:38, 7 histórias em 22 minutos, cerca de 3 minutos por história;
- fechamento (suíte completa, revisão, correções, C-007, build de release, relatório): de 00:38 a 00:55, cerca de 17 minutos;
- fase inteira: 7 histórias e a C-007 em 39 minutos (00:16 a 00:55), uns 6 minutos por história com o fechamento.

Na Fase 1, com a cadência anterior, foram 11 minutos por história, ou 17 com a revisão.

Ressalva: as histórias desta fase eram de regra e tela simples, sem tabela pesada nem fluxo offline. As fases de PDV, caixa e estoque devem ser mais lentas.

Build de release no fim da fase: 4 min 13 s, sem erro nem aviso. Ganho de compilação: nenhum disponível sem sudo. O rustc 1.100 já usa o rust-lld, e o perfil de desenvolvimento já grava só as tabelas de linha (`debug = "line-tables-only"`).

## Checklist de interface

- [x] As telas novas usam a estrutura do aplicativo (D-19):
  - Pessoas, Perfis e Segurança ficam na retaguarda, no grupo Configurações do menu;
  - aceite de convite, código de login e "Criar outra loja" são telas fora da loja, como o login.
- [x] Funcionam nos dois temas, com capturas em computador e celular em `docs/relatorios/telas/` (pessoas, perfis, segurança e loja nova).
- [x] Os formulários seguem a seção 14 do `docs/design.md`: erro embaixo do campo e foco no primeiro campo com erro.
- [x] O menu mostra cada item só para os perfis com a permissão dele.
- [x] Movimento: nada novo além dos tokens existentes.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Pessoas | ![](telas/pessoas-claro-computador.png) | ![](telas/pessoas-escuro-celular.png) |
| Perfis | ![](telas/perfis-claro-computador.png) | ![](telas/perfis-escuro-celular.png) |
| Segurança | ![](telas/seguranca-claro-computador.png) | ![](telas/seguranca-escuro-celular.png) |
| Criar outra loja | ![](telas/loja-nova-claro-computador.png) | ![](telas/loja-nova-escuro-celular.png) |

## Problemas conhecidos

- C-008: a autorização sensível existe só como serviço testado. O painel lateral no PDV entra na Fase 4, com a primeira ação sensível (desconto acima do limite).
- O e-mail de convite vai para o log: não há provedor de e-mail real (PU-015).
- O segundo fator não tem códigos de recuperação. Quem perder o celular precisa de outro Proprietário ou do suporte. Os requisitos não pedem recuperação; fica para quando houver um RF.
- O Painel conta produtos como 0 até a H26 (Fase 3).
- Pendências anteriores seguem como estavam: C-003 a C-006 e D-25.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado: 93 testes Rust e 36 de navegador passando.

Linhas da saída, sem o registro de requisições do servidor de teste (`[WebServer]`):

```text

==> cargo fmt --check

==> cargo test
   Compiling sistema-lancheiro v0.1.0 (/home/higor-freitas/Downloads/SistemaLancheiro-master/SistemaLancheiro)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 14.20s
     Running unittests src/lib.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/99fa8b969c5d10a1/out/app-99fa8b969c5d10a1)

running 2 tests
test impressao::escpos::tests::inicia_escreve_sem_acento_e_corta ... ok
test segundo_fator::tests::segue_a_rfc_6238 ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c9483e2687e062b3/out/sistema_lancheiro-c9483e2687e062b3)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/acesso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0836e649b489cfa9/out/acesso-0836e649b489cfa9)

running 8 tests
test senha_fica_com_hash_e_senha_errada_nao_entra ... ok
test logout_encerra_a_sessao_no_servidor ... ok
test atras_do_balanceador_o_bloqueio_vale_so_para_quem_errou ... ok
test cinco_falhas_bloqueiam_a_proxima_tentativa ... ok
test usuario_com_duas_lojas_troca_a_loja_ativa ... ok
test pdv_abre_para_quem_vende_e_nao_para_o_contador ... ok
test loja_sem_vinculo_responde_404_e_rota_sem_login_vai_para_o_login ... ok
test sessao_expira_por_inatividade_e_uso_renova ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s

     Running tests/adaptadores.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cab0f4b2187a616e/out/adaptadores-cab0f4b2187a616e)

running 7 tests
test assinatura_do_falso_cobre_os_bytes_do_corpo ... ok
test provedor_fiscal_falso_cumpre_o_contrato ... ok
test provedor_de_pagamento_falso_cumpre_o_contrato ... ok
test adaptadores_nao_usam_rede_nem_leem_credencial ... ok
test provedores_falsos_sao_deterministicos ... ok
test provedor_padrao_e_o_falso ... ok
test provedor_real_ainda_nao_e_aceito ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

     Running tests/agente_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7792f432f4b13d04/out/agente_impressao-7792f432f4b13d04)

running 3 tests
test origem_invalida_impede_a_partida_do_caminho_local ... ok
test caminho_local_exige_o_segredo_e_imprime ... ok
test sincronizar_imprime_a_fila_do_servidor_e_informa_os_resultados ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests/autorizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cdc062db6f1a447a/out/autorizacao-cdc062db6f1a447a)

running 3 tests
test gerente_ou_proprietario_autoriza_e_fica_na_auditoria ... ok
test tentativas_de_senha_tem_limite ... ok
test autorizador_inadequado_e_recusado_sem_auditoria ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

     Running tests/cadastro.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0eab7b7284eec7fc/out/cadastro-0eab7b7284eec7fc)

running 6 tests
test plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando ... ok
test loja_nova_nao_enxerga_dados_de_outra_loja ... ok
test cada_modelo_aplica_a_configuracao_inicial ... ok
test cadastro_cria_usuario_loja_perfis_e_vinculo_de_proprietario ... ok
test erro_no_cadastro_nao_deixa_nada_pela_metade ... ok
test cadastro_tem_limite_por_ip ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

     Running tests/configuracoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a36c32fc002f347b/out/configuracoes-a36c32fc002f347b)

running 4 tests
test reaplicar_modelo_nao_duplica_nada ... ok
test loja_sem_configuracao_responde_404 ... ok
test proprietario_altera_nome_telefone_e_modulos ... ok
test so_o_proprietario_mexe_na_configuracao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s

     Running tests/contador.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2365530fb8c886c5/out/contador-2365530fb8c886c5)

running 1 test
test contador_atende_varias_lojas_com_o_mesmo_login ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s

     Running tests/convites.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/f0b8c75b8565c386/out/convites-f0b8c75b8565c386)

running 4 tests
test proprietario_convida_e_o_email_vai_pela_fila ... ok
test token_invalido_vencido_ou_usado_e_recusado ... ok
test aceite_cria_conta_nova_ou_vincula_a_existente ... ok
test gerente_so_convida_vendedor_e_vendedor_e_contador_nao_convidam ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s

     Running tests/cruzamento_lojas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b3aedb34c4c0598f/out/cruzamento_lojas-b3aedb34c4c0598f)

running 3 tests
test toda_tabela_com_tenant_esta_no_teste_de_cruzamento ... ok
test model_e_query_builder_da_loja_a_nao_alcancam_a_loja_b ... ok
test sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/demonstracao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d315fd235e670389/out/demonstracao-d315fd235e670389)

running 3 tests
test seeder_de_demonstracao_recusa_producao ... ok
test seeder_cria_duas_lojas_com_um_usuario_por_perfil ... ok
test seeder_roda_duas_vezes_sem_duplicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s

     Running tests/impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/591d3509dec79cde/out/impressao-591d3509dec79cde)

running 11 tests
test falha_ao_registrar_o_impresso_nao_imprime_de_novo ... ok
test falha_no_caminho_local_fica_na_fila_do_agente ... ok
test arquivo_corrompido_nao_trava_a_fila_local ... ok
test mesmo_documento_nao_imprime_duas_vezes ... ok
test mesmo_uuid_de_documento_em_outra_loja_nao_colide ... ok
test documento_nasce_pendente_na_fila_da_loja ... ok
test agente_busca_so_a_fila_da_propria_loja ... ok
test token_invalido_nao_acessa_a_fila ... ok
test falha_mantem_na_fila_e_conta_tentativas ... ok
test impressao_simulada_grava_escpos_e_marca_impresso ... ok
test agente_nao_informa_resultado_de_documento_de_outra_loja ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

     Running tests/interface.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/305a6a7055c906a5/out/interface-305a6a7055c906a5)

running 3 tests
test a_deteccao_de_cor_reconhece_os_formatos ... ok
test o_app_css_tem_as_cores_do_design_e_desliga_a_paleta_padrao ... ok
test so_o_app_css_define_cor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests/isolamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d0a16e217a013f4a/out/isolamento-d0a16e217a013f4a)

running 5 tests
test o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios ... ok
test toda_tabela_com_tenant_tem_rls_forcada ... ok
test os_papeis_da_aplicacao_sao_separados_do_dono_das_tabelas ... ok
test consulta_de_loja_sem_loja_ativa_falha ... ok
test a_plataforma_le_vinculos_e_nao_le_outras_tabelas_de_loja ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running tests/lojas_novas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/aca6efa7a22b65ed/out/lojas_novas-aca6efa7a22b65ed)

running 2 tests
test loja_nova_exige_nome_modelo_e_conta ... ok
test quem_tem_conta_cria_outra_loja_e_vira_proprietario ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/painel.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/35f97122581110eb/out/painel-35f97122581110eb)

running 1 test
test painel_traz_o_nome_da_loja_e_a_loja_vazia ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

     Running tests/perfis.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/88e753ca3e38f032/out/perfis-88e753ca3e38f032)

running 3 tests
test modulo_desligado_impede_criar_perfil ... ok
test proprietario_cria_perfil_com_permissoes_e_limite ... ok
test perfil_personalizado_so_faz_o_que_permite ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.17s

     Running tests/permissoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b24f518fc97ca404/out/permissoes-b24f518fc97ca404)

running 4 tests
test cada_perfil_padrao_segue_a_matriz ... ok
test loja_nova_tem_os_quatro_perfis_com_a_matriz ... ok
test permissoes_chegam_a_pagina_e_a_rota_confere_mesmo_assim ... ok
test cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.13s

     Running tests/projeto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d1bcef796b152b42/out/projeto-d1bcef796b152b42)

running 5 tests
test a_suite_roda_todas_as_etapas_e_para_no_primeiro_erro ... ok
test a_versao_do_framework_fica_fixada ... ok
test o_lockfile_registra_a_versao_fixada ... ok
test o_env_fica_fora_do_git_e_o_exemplo_nao_tem_segredo ... ok
test a_rota_de_saude_responde ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s

     Running tests/segundo_fator.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d87fddc6c6d25d54/out/segundo_fator-d87fddc6c6d25d54)

running 4 tests
test codigo_novo_abre_a_sessao ... ok
test proprietario_ativa_com_um_codigo_valido ... ok
test login_pede_o_codigo_e_recusa_o_errado ... ok
test outros_perfis_entram_sem_codigo ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s

     Running tests/sincronizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7b129f89987251db/out/sincronizacao-7b129f89987251db)

running 5 tests
test lote_responde_o_estado_de_cada_evento_e_guarda_os_rejeitados ... ok
test lote_invalido_e_recusado_com_o_campo ... ok
test evento_repetido_devolve_o_resultado_anterior_sem_novo_efeito ... ok
test lote_sem_sessao_ou_de_outra_loja_e_recusado ... ok
test mesmo_uuid_em_outra_loja_nao_colide ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

     Running tests/tempo_real.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/e8b03a52285a40ef/out/tempo_real-e8b03a52285a40ef)

running 3 tests
test o_frontend_usa_uma_camada_unica_de_tempo_real ... ok
test pedido_confirmado_vai_so_para_a_cozinha_da_loja ... ok
test so_quem_tem_vinculo_assina_a_cozinha_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s

     Running tests/usuarios.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b4f820245e757e9d/out/usuarios-b4f820245e757e9d)

running 3 tests
test proprietario_muda_perfil_e_desativa_vinculo ... ok
test ultimo_proprietario_nao_sai ... ok
test gerente_so_edita_vendedor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.29s

   Doc-tests app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


==> verificação de tipos do frontend

> types:check
> tsc --noEmit


==> lint e formatação do frontend

> check
> vp check

pass: All 48 files are correctly formatted (920ms, 12 threads)
pass: Found no warnings, lint errors, or type errors in 42 files (1.4s, 12 threads)

==> build do Vite

> build
> vp build

transforming...
✓ 3315 modules transformed.
rendering chunks...
computing gzip size...
public/build/manifest.webmanifest                                    0.37 kB
public/build/manifest.json                                           8.87 kB │ gzip:   1.20 kB
public/build/assets/archivo-vietnamese-wdth-normal-rJmnGBSt.woff2   34.46 kB
public/build/assets/archivo-latin-ext-wdth-normal-7khWdh9v.woff2    86.24 kB
public/build/assets/archivo-latin-wdth-normal-DY7AcnAa.woff2        90.10 kB
public/build/assets/app-BRpMBpF5.css                                33.68 kB │ gzip:   7.70 kB
public/build/assets/css-variables-conversion-C0fFPhqH.js             0.50 kB │ gzip:   0.36 kB
public/build/assets/rolldown-runtime-XKyaHtl9.js                     0.72 kB │ gzip:   0.42 kB
public/build/assets/Create-CJFuejmx.js                               1.25 kB │ gzip:   0.67 kB
public/build/assets/Codigo-BJhlCCmf.js                               1.31 kB │ gzip:   0.73 kB
public/build/assets/Error-D6SH59hx.js                                1.63 kB │ gzip:   0.92 kB
public/build/assets/Escolher-B4Bfaupt.js                             1.75 kB │ gzip:   0.86 kB
public/build/assets/Login-DU1u23th.js                                1.86 kB │ gzip:   0.95 kB
public/build/assets/Aceitar-DiMCslIK.js                              1.93 kB │ gzip:   0.91 kB
public/build/assets/Edit-DxGSO3sP.js                                 1.97 kB │ gzip:   0.93 kB
public/build/assets/Retaguarda-DmkrCB6R.js                           2.71 kB │ gzip:   1.25 kB
public/build/assets/measure-Doqrs3Kc.js                              2.85 kB │ gzip:   1.28 kB
public/build/assets/Create-X-tWZdmK.js                               2.98 kB │ gzip:   1.32 kB
public/build/assets/Index-BK2TYHaE.js                                3.57 kB │ gzip:   1.52 kB
public/build/assets/Edit-CDn-9Cmw.js                                 4.29 kB │ gzip:   1.96 kB
public/build/assets/Index-PvkqeXyB.js                                4.59 kB │ gzip:   1.62 kB
public/build/assets/Index-CJJFqSHi.js                                4.74 kB │ gzip:   2.02 kB
public/build/assets/Index-CgeXcNvj.js                                6.66 kB │ gzip:   2.45 kB
public/build/assets/is-svg-element-CErWHKA0.js                      11.54 kB │ gzip:   4.15 kB
public/build/assets/drag-measure-DCcq8dwy.js                        14.76 kB │ gzip:   5.18 kB
public/build/assets/layout-fetched-BPTeu864.js                      36.67 kB │ gzip:  11.68 kB
public/build/assets/measure-viewport-box-DXXwrcIl.js                47.45 kB │ gzip:  18.97 kB
public/build/assets/moldura-C0UjKzwS.js                            101.85 kB │ gzip:  35.06 kB
public/build/assets/app-Dl4ZBqSr.js                                138.10 kB │ gzip:  43.85 kB
public/build/assets/ui-6eS2YgTl.js                                 372.48 kB │ gzip: 117.97 kB

✓ built in 1.70s

PWA v2.0.0
mode      generateSW
precache  31 entries (1003.99 KiB)
files generated
  public/sw.js

==> testes de navegador (Playwright)

Running 36 tests using 1 worker

  ✓   1 e2e/acesso.spec.ts:5:1 › senha errada mostra o erro no campo e não entra (2.0s)
  ✓   2 e2e/acesso.spec.ts:16:1 › o contador entra, escolhe a loja, troca de loja e sai (6.7s)
  ✓   3 e2e/acesso.spec.ts:40:1 › o contador não vê o PDV no menu e o endereço responde sem permissão (3.4s)
  ✓   4 e2e/atualizacao-versao.spec.ts:32:1 › com venda pendente a versão nova espera; com a fila vazia ela entra (10.3s)
  ✓   5 e2e/cadastro.spec.ts:3:1 › o proprietário cria a loja pelo cadastro e cai no painel dela (3.7s)
  ✓   6 e2e/cadastro.spec.ts:35:1 › quem já tem conta cria outra loja pela escolha de lojas (C-007) (4.0s)
  ✓   7 e2e/configuracoes.spec.ts:7:1 › o proprietário altera telefone e módulos e reaplica o modelo da loja (7.0s)
  ✓   8 e2e/configuracoes.spec.ts:52:1 › o primeiro campo com erro recebe o foco (3.4s)
  ✓   9 e2e/configuracoes.spec.ts:61:1 › quem não é proprietário não vê Configurações no menu (2.3s)
  ✓  10 e2e/interface.spec.ts:6:5 › base visual › a fonte Archivo vem do próprio servidor, sem nenhum endereço externo (833ms)
  ✓  11 e2e/interface.spec.ts:26:5 › base visual › o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem (2.9s)
  ✓  12 e2e/interface.spec.ts:49:5 › base visual › a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho (3.6s)
  ✓  13 e2e/interface.spec.ts:70:5 › base visual › o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa (9.0s)
  ✓  14 e2e/interface.spec.ts:94:5 › base visual › o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação (4.7s)
  ✓  15 e2e/interface.spec.ts:123:5 › base visual › no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas (6.7s)
  ✓  16 e2e/interface.spec.ts:151:5 › base visual › os componentes base aparecem no PDV com um só botão principal (3.5s)
  ✓  17 e2e/interface.spec.ts:185:5 › base visual › selo e aviso aparecem no Painel com o estado em texto e a cor do tom (3.8s)
  ✓  18 e2e/interface.spec.ts:202:5 › base visual › a página de erro explica em português e oferece o caminho de volta (978ms)
  ✓  19 e2e/interface.spec.ts:213:1 › quem usa teclado pula direto para o conteúdo (3.0s)
  ✓  20 e2e/painel.spec.ts:21:1 › CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado (2.7s)
  ✓  21 e2e/painel.spec.ts:40:1 › CA2: a loja sem produtos vê o nome da loja e o próximo passo (2.4s)
  ✓  22 e2e/pdv-offline.spec.ts:8:1 › o build gera manifesto, ícone e /sw.js com escopo / (1.1s)
  ✓  23 e2e/pdv-offline.spec.ts:28:1 › depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não (6.9s)
  ✓  24 e2e/projeto.spec.ts:3:1 › a aplicação abre no navegador sem erro de script (649ms)
  ✓  25 e2e/sincronizacao.spec.ts:26:1 › o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio (13.6s)
  ✓  26 e2e/sincronizacao.spec.ts:51:1 › evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão (7.8s)
  ✓  27 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no computador (8.1s)
  ✓  28 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no celular (8.8s)
  ✓  29 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no computador (6.5s)
  ✓  30 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no celular (5.6s)
  ✓  31 e2e/telas.spec.ts:119:1 › todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas (1.1s)
  ✓  32 e2e/telas.spec.ts:129:1 › o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar (11.5s)
  ✓  33 e2e/telas.spec.ts:200:1 › sem preferência de movimento, menu, gaveta e menus suspensos se deslocam (5.5s)
  ✓  34 e2e/telas.spec.ts:210:1 › com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor (5.3s)
  ✓  35 e2e/telas.spec.ts:223:1 › sair com venda a sincronizar pede confirmação, com o foco no botão seguro (8.3s)
  ✓  36 e2e/telas.spec.ts:246:1 › o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso (3.7s)

  36 passed (3.2m)

Suíte completa passou.
```
