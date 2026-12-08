# Relatório da Fase 4 — PDV de balcão

Data: 2026-12-08. Histórias: H31 a H35 e a pendência C-009. Tag: `fase-4`.

## O que ficou pronto

- Catálogo no aparelho e vitrine do PDV (H31):
  - o PDV guarda o catálogo da loja no aparelho e pergunta ao servidor só se há versão nova: ao abrir, a cada 30 segundos e quando a internet volta;
  - sem internet, a busca e as categorias continuam funcionando;
  - a busca ignora acento e maiúscula e procura em todas as categorias;
  - produto sem opções entra na comanda na hora; tocar de novo soma a quantidade;
  - produto indisponível aparece desativado, com o selo "Indisponível".
- Opções e combos (H32):
  - produto com grupo de opções abre o painel "Montar …" ao lado da comanda, sem janela por cima (`docs/design.md`, 6.1);
  - "Adicionar" só libera com os obrigatórios escolhidos e diz o que falta;
  - adicional pago soma; grátis aparece sem valor;
  - observação no painel ou direto na linha da comanda;
  - combo mostra o que inclui e a escolha feita.
- Confirmar a venda (H33):
  - "Receber" grava a venda primeiro no aparelho, com internet ou sem: UUID e número com o prefixo do aparelho e a sequência (ex.: `7F3A-0012`);
  - a venda sobe pela fila de sincronização. O servidor confere pela versão do catálogo que o aparelho usou (D-33): produto disponível, opções do produto, obrigatórias, preço e total;
  - venda aceita fica em `vendas` e `itens_da_venda` com nome, opções, observação e preço congelados;
  - venda que não confere fica rejeitada com o motivo;
  - reenvio não duplica.
- Cozinha (H34):
  - venda aceita gera a comanda na fila de impressão e o aviso no canal da cozinha da loja. O aviso só sai depois que a venda é gravada;
  - `/cozinha` mostra, sempre no tema escuro, os pedidos do mais antigo para o mais novo, com opções e observações;
  - "Pronto" tira o pedido da fila;
  - outra loja não vê nem mexe.
- Produto que fica indisponível e tempo de venda (H35):
  - o pedido aberto acompanha o catálogo mais novo;
  - item que ficou indisponível é marcado e trava "Receber", mas o pedido continua;
  - medido no navegador local: venda simples em menos de 0,4 s e venda típica (3 itens, um com opção e adicional) em menos de 0,7 s. Os limites são 10 s e 20 s.
- C-009: as regras de venda do catálogo agora são usadas na conferência da venda e têm teste de integração:
  - preço com adicional;
  - combo sem a escolha obrigatória;
  - combo cobrado pelo preço avulso dos itens;
  - adicional pago dentro do combo.

## Como testar

Pré-requisitos: os mesmos das fases anteriores (container `lancheiro-pg` ligado e `.env` preparado).

1. Na pasta `SistemaLancheiro/`:

   ```bash
   . "$HOME/.cargo/env"
   cargo run -- migrate
   cargo run -- db:seed
   npm run build
   cargo run
   ```

2. Abra http://localhost:8000 e entre como `vendedor@lancheriadoze.test` (senha `lancheiro123`).

Passos sugeridos:

1. Abra o PDV:
   - busque "pudim";
   - toque em "Bebidas";
   - toque em "Refrigerante lata" duas vezes: a comanda mostra 2.
2. Toque em "X-Salada":
   - o painel pede o ponto da carne;
   - marque "Bacon" e escreva "sem tomate";
   - clique em "Adicionar R$ 32,00".
3. Toque em "Combo X-Burger" e escolha "Suco natural": a comanda mostra o que o combo inclui e o suco.
4. Clique em "Receber": aparece "Pedido XXXX-0001 confirmado." e a comanda esvazia.
5. Abra "Cozinha" no menu, de preferência em outra aba ou aparelho:
   - o pedido aparece no tema escuro;
   - "Pronto" tira o pedido da fila.
6. Sem internet: desligue a rede do navegador nas ferramentas de desenvolvedor, faça uma venda e veja "1 venda a sincronizar" no trilho. Religue a rede: o número volta para 0 e o pedido aparece na cozinha.
7. Produto indisponível:
   - com um pedido aberto, entre como proprietário em outra janela e desmarque "Disponível para venda" de um produto do pedido;
   - em até 30 segundos o PDV marca o item, e "Receber" trava até tirá-lo.

## Revisão independente

Subagente com as três perguntas da cadência, sobre H31 a H35 e C-009, só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Sim, em parte de C-009. `catalogo::preco_do_combo` não era chamada fora do teste de unidade, e "adicionais pagos dentro do combo somam" (H29 CA3) não tinha teste de integração. Todos os CAs de H31 a H35 têm teste que falha se o comportamento quebrar. | A conferência da venda usa `preco_do_combo` para combo. Novo teste `adicional_pago_dentro_do_combo_soma_ao_preco_do_conjunto`: com um grupo de adicionais pago no combo (D-32), cobrar sem o adicional é rejeitado e 39,00 + 2,00 + 4,00 confirma. |
| Há teste enfraquecido, pulado ou que não verifica nada? | Nenhum pulado nem apagado. Duas asserções fracas: o "preço congelado" de `tests/vendas.rs` relê uma coluna própria (sempre verdadeiro pelo esquema), e H35 CA2 mede o clique do Playwright, não uma pessoa. | Mantidas, nenhuma enfraquecida. O congelamento que importa (conferir pela versão usada) tem teste próprio. H35 CA2 cumpre o texto do CA; a medida fica registrada como indicativa. |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. `catalogos_servidos`, `vendas` e `itens_da_venda` chamam `lancheiro_proteger_tabela_de_loja` e estão no teste de cruzamento; `toda_tabela_com_tenant_esta_no_teste_de_cruzamento` passa. | — |

A primeira rodada da suíte completa também achou um teste quebrado: `tests/interface.rs` procurava o seletor antigo do tema escuro (`:root[data-tema='escuro'] {`), trocado em H34 para valer também numa seção da tela (a cozinha). O teste passou a localizar o bloco pelo seletor novo e confere os mesmos seis valores.

A segunda rodada parou nas capturas da cozinha:
- **Conferência de borda:** com vários pedidos, a fila da cozinha passa da borda direita. Isso é proposital, porque a fila rola de lado. A conferência de `e2e/telas.spec.ts` passou a ignorar só o que está dentro de uma faixa com rolagem horizontal. A faixa em si continua conferida. Dentro de `main`, a fila da cozinha é a única faixa assim.
- **Largura da comanda:** a captura mostrou comandas mais estreitas que a coluna da fila, com vãos irregulares. A comanda agora ocupa a coluna inteira.

### Critério de aceite × teste

| CA | Teste |
|---|---|
| H31 CA1 a CA3 | `e2e/pdv.spec.ts` "H31: busca e categorias filtram o catálogo guardado no aparelho…" (busca e categoria com a rede desligada) |
| H32 CA1 a CA4 | `e2e/pdv.spec.ts` "H32: opções obrigatórias travam o Adicionar…" |
| H33 CA1 | `e2e/pdv.spec.ts` "H33: confirmar grava a venda no aparelho com UUID e número do aparelho…" (sem internet e depois com) |
| H33 CA2 | `tests/vendas.rs` `venda_invalida_fica_rejeitada_e_a_conferencia_usa_a_versao_informada` e `venda_nao_usa_catalogo_de_outra_loja`; unidade em `src/vendas.rs` |
| H33 CA3 | `tests/vendas.rs` `venda_aceita_e_gravada_com_preco_congelado_e_reenvio_nao_duplica` |
| H34 CA1 | `tests/cozinha.rs` `venda_aceita_gera_comanda_e_aviso_no_canal_da_loja`; texto da comanda em `src/vendas.rs` |
| H34 CA2 | `e2e/pdv.spec.ts` "H34: a cozinha, no tema escuro…"; `tests/cozinha.rs` `fila_da_cozinha_do_mais_antigo_e_pronto_tira_da_fila` |
| H34 CA3 | `tests/cozinha.rs` `outra_loja_nao_ve_nem_mexe_na_cozinha`; canal em `tests/tempo_real.rs` |
| H35 CA1 | `e2e/pdv.spec.ts` "H35 CA1: produto que fica indisponível depois de carregado não entra…" |
| H35 CA2 | `e2e/pdv.spec.ts` "H35 CA2: venda simples em menos de 10 s e venda típica em menos de 20 s" |
| C-009 | `tests/vendas.rs` `venda_invalida_fica_rejeitada_e_a_conferencia_usa_a_versao_informada` (combo incompleto e preço avulso), `adicional_pago_dentro_do_combo_soma_ao_preco_do_conjunto` e `venda_aceita_e_gravada_com_preco_congelado_e_reenvio_nao_duplica` (adicional pago e grátis) |

## Tempo por história com a cadência nova

Medido pelos horários dos commits:
- **Histórias:** H31 a H35, de 01:52 (fechamento da Fase 3) a 02:23. São 5 histórias em 31 minutos, cerca de 6 minutos por história.
- **Fechamento:** de 02:23 a cerca de 02:57, 34 minutos. Inclui três rodadas da suíte completa: a primeira parou no teste de cores e a segunda nas capturas da cozinha.
- **Fase inteira:** 65 minutos, cerca de 13 minutos por história.

Comparação:
- Na Fase 3 foram 7 minutos por história, ou 11 com o fechamento.
- Na Fase 2, 3 minutos por história, ou 6 com o fechamento.

Build de release no fim da fase: 42 s (incremental sobre o build da Fase 3), sem erro nem aviso. Ganho de compilação: nenhum novo disponível sem sudo.

## Checklist de interface

- [x] PDV no desenho da seção 6.1:
  - busca no topo e categorias em abas;
  - produtos em botões grandes;
  - a comanda sempre visível à direita;
  - "Receber" como único botão mostarda (as abas de categoria usam o tom escuro quando marcadas).
- [x] Opções em painel ao lado da comanda, sem janela por cima da tela.
- [x] Cozinha no desenho da seção 6.2: tema escuro, mais antigo à esquerda, quantidade e nome em letra grande, observação logo abaixo.
- [x] Funcionam nos dois temas, com capturas em computador e celular (`pdv`, `pdv-pedido`, `cozinha`); nada passa da borda direita no celular.
- [x] Cada toque responde na hora: nada no PDV espera o servidor (RNF-07).

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| PDV | ![](telas/pdv-claro-computador.png) | ![](telas/pdv-escuro-celular.png) |
| PDV com pedido e opções | ![](telas/pdv-pedido-claro-computador.png) | ![](telas/pdv-pedido-escuro-celular.png) |
| Cozinha | ![](telas/cozinha-claro-computador.png) | ![](telas/cozinha-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **C-008 vai para a F7.** A autorização na hora entra com cancelamento, estorno e reabertura (H47 a H51), as primeiras ações sensíveis que têm história. Nenhuma história da F4 tem ação sensível.
- **PU-016: desconto sem história.** O desconto aparece na matriz de permissões e no limite dos perfis, mas nenhuma história o aplica na venda. O agente não cria a funcionalidade sem história; pergunta ao usuário se ela entra e em qual fase.
- **C-005 vai para a F9.** Na cópia offline, o PDV mostra o último operador. A correção depende da regra de sessão sem internet, que é da F9 (H59 a H63).
- **Prefixo do aparelho.** O prefixo tem 4 caracteres. Dois aparelhos da mesma loja podem, raramente, sortear o mesmo prefixo. A venda não se perde nem duplica, porque o UUID é o que identifica a venda; só o número de exibição pode se repetir.
- **Duas abas do PDV.** Duas abas no mesmo aparelho podem repetir o número de exibição. A venda continua única pelo UUID.
- **Sem pagamento ainda.** "Receber" confirma o pedido sem registrar pagamento (D-33). O pagamento entra na F5.
- Pendências anteriores seguem como estavam: C-003, C-004, C-006, D-25 e PU-015.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado: 127 testes Rust e 46 de navegador passando, com o build do Vite.

Linhas da saída, sem o registro de requisições do servidor de teste (`[WebServer]`):

```text

==> cargo fmt --check

==> cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.07s
     Running unittests src/lib.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/99fa8b969c5d10a1/out/app-99fa8b969c5d10a1)

running 13 tests
test catalogo::tests::adicional_pago_soma_e_gratis_nao_muda ... ok
test catalogo::tests::grupo_valido_nao_impede_publicar ... ok
test catalogo::tests::escolha_obrigatoria_faltando_impede_confirmar ... ok
test catalogo::tests::menos_opcoes_que_o_minimo_impede_publicar ... ok
test catalogo::tests::minimo_maior_que_o_maximo_impede_publicar ... ok
test catalogo::tests::preco_do_combo_vale_para_o_conjunto_e_soma_adicionais ... ok
test impressao::escpos::tests::inicia_escreve_sem_acento_e_corta ... ok
test vendas::tests::obrigatoria_faltando_rejeita ... ok
test segundo_fator::tests::segue_a_rfc_6238 ... ok
test vendas::tests::indisponivel_opcao_de_outro_produto_ou_produto_fora_da_versao_rejeitam ... ok
test vendas::tests::venda_que_confere_volta_com_opcoes_e_preco_congelados ... ok
test vendas::tests::comanda_mostra_quantidade_inclui_opcoes_e_observacao ... ok
test vendas::tests::preco_ou_total_diferente_do_catalogo_rejeita ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c9483e2687e062b3/out/sistema_lancheiro-c9483e2687e062b3)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/acesso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0836e649b489cfa9/out/acesso-0836e649b489cfa9)

running 8 tests
test senha_fica_com_hash_e_senha_errada_nao_entra ... ok
test logout_encerra_a_sessao_no_servidor ... ok
test sessao_expira_por_inatividade_e_uso_renova ... ok
test atras_do_balanceador_o_bloqueio_vale_so_para_quem_errou ... ok
test loja_sem_vinculo_responde_404_e_rota_sem_login_vai_para_o_login ... ok
test cinco_falhas_bloqueiam_a_proxima_tentativa ... ok
test usuario_com_duas_lojas_troca_a_loja_ativa ... ok
test pdv_abre_para_quem_vende_e_nao_para_o_contador ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.61s

     Running tests/adaptadores.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cab0f4b2187a616e/out/adaptadores-cab0f4b2187a616e)

running 7 tests
test assinatura_do_falso_cobre_os_bytes_do_corpo ... ok
test provedor_de_pagamento_falso_cumpre_o_contrato ... ok
test provedor_fiscal_falso_cumpre_o_contrato ... ok
test provedores_falsos_sao_deterministicos ... ok
test adaptadores_nao_usam_rede_nem_leem_credencial ... ok
test provedor_real_ainda_nao_e_aceito ... ok
test provedor_padrao_e_o_falso ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s

     Running tests/agente_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7792f432f4b13d04/out/agente_impressao-7792f432f4b13d04)

running 3 tests
test origem_invalida_impede_a_partida_do_caminho_local ... ok
test caminho_local_exige_o_segredo_e_imprime ... ok
test sincronizar_imprime_a_fila_do_servidor_e_informa_os_resultados ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/autorizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cdc062db6f1a447a/out/autorizacao-cdc062db6f1a447a)

running 3 tests
test tentativas_de_senha_tem_limite ... ok
test gerente_ou_proprietario_autoriza_e_fica_na_auditoria ... ok
test autorizador_inadequado_e_recusado_sem_auditoria ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s

     Running tests/cadastro.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0eab7b7284eec7fc/out/cadastro-0eab7b7284eec7fc)

running 6 tests
test plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando ... ok
test loja_nova_nao_enxerga_dados_de_outra_loja ... ok
test cadastro_cria_usuario_loja_perfis_e_vinculo_de_proprietario ... ok
test cadastro_tem_limite_por_ip ... ok
test erro_no_cadastro_nao_deixa_nada_pela_metade ... ok
test cada_modelo_aplica_a_configuracao_inicial ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s

     Running tests/categorias.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c7f93e8584d97845/out/categorias-c7f93e8584d97845)

running 3 tests
test categoria_de_outra_loja_nao_e_tocada ... ok
test proprietario_e_gerente_criam_editam_e_ordenam ... ok
test vendedor_e_contador_so_veem ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.10s

     Running tests/combos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/43547e0a253f7627/out/combos-43547e0a253f7627)

running 3 tests
test combo_de_exemplo_confere_escolha_e_preco ... ok
test combo_tem_itens_fixos_escolhas_e_preco_proprio ... ok
test combo_so_aceita_produtos_comuns_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.19s

     Running tests/configuracoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a36c32fc002f347b/out/configuracoes-a36c32fc002f347b)

running 4 tests
test reaplicar_modelo_nao_duplica_nada ... ok
test loja_sem_configuracao_responde_404 ... ok
test proprietario_altera_nome_telefone_e_modulos ... ok
test so_o_proprietario_mexe_na_configuracao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s

     Running tests/contador.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2365530fb8c886c5/out/contador-2365530fb8c886c5)

running 1 test
test contador_atende_varias_lojas_com_o_mesmo_login ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s

     Running tests/convites.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/f0b8c75b8565c386/out/convites-f0b8c75b8565c386)

running 4 tests
test proprietario_convida_e_o_email_vai_pela_fila ... ok
test token_invalido_vencido_ou_usado_e_recusado ... ok
test aceite_cria_conta_nova_ou_vincula_a_existente ... ok
test gerente_so_convida_vendedor_e_vendedor_e_contador_nao_convidam ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.05s

     Running tests/cozinha.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/8daca7c63389e1e1/out/cozinha-8daca7c63389e1e1)

running 3 tests
test venda_aceita_gera_comanda_e_aviso_no_canal_da_loja ... ok
test fila_da_cozinha_do_mais_antigo_e_pronto_tira_da_fila ... ok
test outra_loja_nao_ve_nem_mexe_na_cozinha ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.12s

     Running tests/cruzamento_lojas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b3aedb34c4c0598f/out/cruzamento_lojas-b3aedb34c4c0598f)

running 3 tests
test toda_tabela_com_tenant_esta_no_teste_de_cruzamento ... ok
test model_e_query_builder_da_loja_a_nao_alcancam_a_loja_b ... ok
test sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.10s

     Running tests/demonstracao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d315fd235e670389/out/demonstracao-d315fd235e670389)

running 3 tests
test seeder_de_demonstracao_recusa_producao ... ok
test seeder_cria_duas_lojas_com_um_usuario_por_perfil ... ok
test seeder_roda_duas_vezes_sem_duplicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s

     Running tests/grupos_de_opcoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cabf03ec0f19c06f/out/grupos_de_opcoes-cabf03ec0f19c06f)

running 3 tests
test grupo_obrigatorio_e_opcional_com_opcoes_pagas_e_gratis ... ok
test so_quem_edita_produtos_e_so_na_propria_loja ... ok
test grupo_invalido_impede_publicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s

     Running tests/impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/591d3509dec79cde/out/impressao-591d3509dec79cde)

running 11 tests
test falha_ao_registrar_o_impresso_nao_imprime_de_novo ... ok
test mesmo_documento_nao_imprime_duas_vezes ... ok
test falha_no_caminho_local_fica_na_fila_do_agente ... ok
test arquivo_corrompido_nao_trava_a_fila_local ... ok
test documento_nasce_pendente_na_fila_da_loja ... ok
test mesmo_uuid_de_documento_em_outra_loja_nao_colide ... ok
test agente_nao_informa_resultado_de_documento_de_outra_loja ... ok
test agente_busca_so_a_fila_da_propria_loja ... ok
test token_invalido_nao_acessa_a_fila ... ok
test impressao_simulada_grava_escpos_e_marca_impresso ... ok
test falha_mantem_na_fila_e_conta_tentativas ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running tests/interface.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/305a6a7055c906a5/out/interface-305a6a7055c906a5)

running 3 tests
test a_deteccao_de_cor_reconhece_os_formatos ... ok
test o_app_css_tem_as_cores_do_design_e_desliga_a_paleta_padrao ... ok
test so_o_app_css_define_cor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests/isolamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d0a16e217a013f4a/out/isolamento-d0a16e217a013f4a)

running 5 tests
test o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios ... ok
test consulta_de_loja_sem_loja_ativa_falha ... ok
test os_papeis_da_aplicacao_sao_separados_do_dono_das_tabelas ... ok
test toda_tabela_com_tenant_tem_rls_forcada ... ok
test a_plataforma_le_vinculos_e_nao_le_outras_tabelas_de_loja ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

     Running tests/lojas_novas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/aca6efa7a22b65ed/out/lojas_novas-aca6efa7a22b65ed)

running 2 tests
test loja_nova_exige_nome_modelo_e_conta ... ok
test quem_tem_conta_cria_outra_loja_e_vira_proprietario ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

     Running tests/painel.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/35f97122581110eb/out/painel-35f97122581110eb)

running 1 test
test painel_traz_o_nome_da_loja_e_a_loja_vazia ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running tests/perfis.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/88e753ca3e38f032/out/perfis-88e753ca3e38f032)

running 3 tests
test modulo_desligado_impede_criar_perfil ... ok
test proprietario_cria_perfil_com_permissoes_e_limite ... ok
test perfil_personalizado_so_faz_o_que_permite ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s

     Running tests/permissoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b24f518fc97ca404/out/permissoes-b24f518fc97ca404)

running 4 tests
test cada_perfil_padrao_segue_a_matriz ... ok
test loja_nova_tem_os_quatro_perfis_com_a_matriz ... ok
test permissoes_chegam_a_pagina_e_a_rota_confere_mesmo_assim ... ok
test cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s

     Running tests/produtos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2a7fc0035efd1488/out/produtos-2a7fc0035efd1488)

running 4 tests
test categoria_com_produto_nao_e_excluida ... ok
test produto_fica_indisponivel_e_volta ... ok
test categoria_ou_produto_de_outra_loja_e_recusado ... ok
test produto_exige_categoria_nome_e_preco ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s

     Running tests/projeto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d1bcef796b152b42/out/projeto-d1bcef796b152b42)

running 5 tests
test a_suite_roda_todas_as_etapas_e_para_no_primeiro_erro ... ok
test a_versao_do_framework_fica_fixada ... ok
test o_lockfile_registra_a_versao_fixada ... ok
test o_env_fica_fora_do_git_e_o_exemplo_nao_tem_segredo ... ok
test a_rota_de_saude_responde ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests/segundo_fator.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d87fddc6c6d25d54/out/segundo_fator-d87fddc6c6d25d54)

running 4 tests
test proprietario_ativa_com_um_codigo_valido ... ok
test login_pede_o_codigo_e_recusa_o_errado ... ok
test outros_perfis_entram_sem_codigo ... ok
test codigo_novo_abre_a_sessao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/sincronizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7b129f89987251db/out/sincronizacao-7b129f89987251db)

running 5 tests
test lote_invalido_e_recusado_com_o_campo ... ok
test evento_repetido_devolve_o_resultado_anterior_sem_novo_efeito ... ok
test lote_responde_o_estado_de_cada_evento_e_guarda_os_rejeitados ... ok
test lote_sem_sessao_ou_de_outra_loja_e_recusado ... ok
test mesmo_uuid_em_outra_loja_nao_colide ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/sync_catalogo.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a595b717c7140c86/out/sync_catalogo-a595b717c7140c86)

running 3 tests
test catalogo_completo_so_quando_ha_versao_mais_nova ... ok
test catalogo_nao_traz_itens_de_outra_loja ... ok
test toda_alteracao_de_catalogo_aumenta_a_versao ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.16s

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

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.95s

     Running tests/vendas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b492b71f4ba21c3f/out/vendas-b492b71f4ba21c3f)

running 4 tests
test adicional_pago_dentro_do_combo_soma_ao_preco_do_conjunto ... ok
test venda_nao_usa_catalogo_de_outra_loja ... ok
test venda_aceita_e_gravada_com_preco_congelado_e_reenvio_nao_duplica ... ok
test venda_invalida_fica_rejeitada_e_a_conferencia_usa_a_versao_informada ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s

   Doc-tests app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


==> verificação de tipos do frontend

> types:check
> tsc --noEmit


==> lint e formatação do frontend

> check
> vp check

pass: All 56 files are correctly formatted (692ms, 12 threads)
pass: Found no warnings, lint errors, or type errors in 50 files (1.2s, 12 threads)

==> build do Vite

> build
> vp build

transforming...
✓ 3321 modules transformed.
rendering chunks...
computing gzip size...
public/build/manifest.webmanifest                                    0.37 kB
public/build/manifest.json                                          10.85 kB │ gzip:   1.36 kB
public/build/assets/archivo-vietnamese-wdth-normal-rJmnGBSt.woff2   34.46 kB
public/build/assets/archivo-latin-ext-wdth-normal-7khWdh9v.woff2    86.24 kB
public/build/assets/archivo-latin-wdth-normal-DY7AcnAa.woff2        90.10 kB
public/build/assets/app-ACtd3KAK.css                                35.29 kB │ gzip:   7.96 kB
public/build/assets/css-variables-conversion-C0fFPhqH.js             0.50 kB │ gzip:   0.36 kB
public/build/assets/rolldown-runtime-XKyaHtl9.js                     0.72 kB │ gzip:   0.42 kB
public/build/assets/Create-D7E-c6av.js                               1.25 kB │ gzip:   0.67 kB
public/build/assets/Codigo-GP9mwC5n.js                               1.30 kB │ gzip:   0.73 kB
public/build/assets/Error-DnFCnmBD.js                                1.63 kB │ gzip:   0.92 kB
public/build/assets/Escolher-BodzVPY8.js                             1.75 kB │ gzip:   0.86 kB
public/build/assets/Login-CEXPFtnw.js                                1.86 kB │ gzip:   0.95 kB
public/build/assets/Aceitar-CIINTDkl.js                              1.92 kB │ gzip:   0.90 kB
public/build/assets/Edit-Cxht6eFd.js                                 1.97 kB │ gzip:   0.93 kB
public/build/assets/Operacao-Ch-NFhMp.js                             2.32 kB │ gzip:   1.12 kB
public/build/assets/Index-BKSw9sFt.js                                2.49 kB │ gzip:   1.16 kB
public/build/assets/Retaguarda-7R2NF3VJ.js                           2.71 kB │ gzip:   1.25 kB
public/build/assets/measure-Doqrs3Kc.js                              2.85 kB │ gzip:   1.28 kB
public/build/assets/Create-DKwVhO2w.js                               2.98 kB │ gzip:   1.32 kB
public/build/assets/Index-VSb6kJVo.js                                3.59 kB │ gzip:   1.53 kB
public/build/assets/Index-CKu5DtAP.js                                3.86 kB │ gzip:   1.62 kB
public/build/assets/Edit-NNEtnnJa.js                                 4.30 kB │ gzip:   1.96 kB
public/build/assets/Index-DKyZMSAI.js                                4.60 kB │ gzip:   1.64 kB
public/build/assets/Index-CpyZBWJH.js                                5.01 kB │ gzip:   1.93 kB
public/build/assets/Index-DuoHMwqV.js                                6.67 kB │ gzip:   2.45 kB
public/build/assets/Edit-B6td8mCm.js                                10.01 kB │ gzip:   3.24 kB
public/build/assets/is-svg-element-CErWHKA0.js                      11.54 kB │ gzip:   4.15 kB
public/build/assets/Index-Dbp2egZl.js                               13.54 kB │ gzip:   4.69 kB
public/build/assets/drag-measure-CmMYRhRy.js                        14.76 kB │ gzip:   5.18 kB
public/build/assets/layout-fetched-Bcp6nhQI.js                      36.67 kB │ gzip:  11.68 kB
public/build/assets/measure-viewport-box-DXXwrcIl.js                47.45 kB │ gzip:  18.97 kB
public/build/assets/moldura-DlYKkVpp.js                            103.27 kB │ gzip:  35.58 kB
public/build/assets/app-CRyzVSY5.js                                170.80 kB │ gzip:  51.87 kB
public/build/assets/ui-BwE27utj.js                                 372.64 kB │ gzip: 118.02 kB

✓ built in 1.41s

PWA v2.0.0
mode      generateSW
precache  36 entries (1070.81 KiB)
files generated
  public/sw.js

==> testes de navegador (Playwright)

Running 46 tests using 1 worker

  ✓   1 e2e/acesso.spec.ts:5:1 › senha errada mostra o erro no campo e não entra (1.9s)
  ✓   2 e2e/acesso.spec.ts:16:1 › o contador entra, escolhe a loja, troca de loja e sai (7.0s)
  ✓   3 e2e/acesso.spec.ts:40:1 › o contador não vê o PDV no menu e o endereço responde sem permissão (3.3s)
  ✓   4 e2e/atualizacao-versao.spec.ts:32:1 › com venda pendente a versão nova espera; com a fila vazia ela entra (10.2s)
  ✓   5 e2e/cadastro.spec.ts:3:1 › o proprietário cria a loja pelo cadastro e cai no painel dela (3.9s)
  ✓   6 e2e/cadastro.spec.ts:35:1 › quem já tem conta cria outra loja pela escolha de lojas (C-007) (4.7s)
  ✓   7 e2e/catalogo.spec.ts:7:1 › H27: o dono cadastra produto com preço em reais e o deixa indisponível (7.2s)
  ✓   8 e2e/catalogo.spec.ts:40:1 › H26: o vendedor vê as categorias e os produtos sem formulário de edição (3.4s)
  ✓   9 e2e/catalogo.spec.ts:55:1 › H28: o dono monta grupos com opção obrigatória e adicional pago (7.8s)
  ✓  10 e2e/catalogo.spec.ts:89:1 › H29: o dono monta um combo com item fixo e escolha de bebida e o deixa disponível (9.3s)
  ✓  11 e2e/configuracoes.spec.ts:7:1 › o proprietário altera telefone e módulos e reaplica o modelo da loja (7.5s)
  ✓  12 e2e/configuracoes.spec.ts:52:1 › o primeiro campo com erro recebe o foco (3.4s)
  ✓  13 e2e/configuracoes.spec.ts:61:1 › quem não é proprietário não vê Configurações no menu (2.4s)
  ✓  14 e2e/interface.spec.ts:6:5 › base visual › a fonte Archivo vem do próprio servidor, sem nenhum endereço externo (850ms)
  ✓  15 e2e/interface.spec.ts:26:5 › base visual › o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem (2.9s)
  ✓  16 e2e/interface.spec.ts:49:5 › base visual › a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho (3.4s)
  ✓  17 e2e/interface.spec.ts:70:5 › base visual › o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa (8.5s)
  ✓  18 e2e/interface.spec.ts:94:5 › base visual › o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação (3.9s)
  ✓  19 e2e/interface.spec.ts:123:5 › base visual › no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas (6.0s)
  ✓  20 e2e/interface.spec.ts:151:5 › base visual › os componentes base aparecem no PDV com um só botão principal (3.7s)
  ✓  21 e2e/interface.spec.ts:185:5 › base visual › selo e aviso aparecem no Painel com o estado em texto e a cor do tom (3.6s)
  ✓  22 e2e/interface.spec.ts:203:5 › base visual › a página de erro explica em português e oferece o caminho de volta (851ms)
  ✓  23 e2e/interface.spec.ts:214:1 › quem usa teclado pula direto para o conteúdo (3.0s)
  ✓  24 e2e/painel.spec.ts:21:1 › CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado (2.7s)
  ✓  25 e2e/painel.spec.ts:40:1 › CA2: a loja sem produtos vê o nome da loja e o próximo passo (2.5s)
  ✓  26 e2e/pdv-offline.spec.ts:8:1 › o build gera manifesto, ícone e /sw.js com escopo / (1.4s)
  ✓  27 e2e/pdv-offline.spec.ts:28:1 › depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não (6.6s)
  ✓  28 e2e/pdv.spec.ts:7:1 › H31: busca e categorias filtram o catálogo guardado no aparelho; produto simples entra na comanda e indisponível fica desativado (4.7s)
  ✓  29 e2e/pdv.spec.ts:56:1 › H32: opções obrigatórias travam o Adicionar; adicionais, observação e combo aparecem na comanda (4.9s)
  ✓  30 e2e/pdv.spec.ts:135:1 › H33: confirmar grava a venda no aparelho com UUID e número do aparelho, e ela sobe quando há internet (4.7s)
  ✓  31 e2e/pdv.spec.ts:176:1 › H34: a cozinha, no tema escuro, mostra os pedidos do mais antigo para o mais novo e "Pronto" tira da fila (5.8s)
  ✓  32 e2e/pdv.spec.ts:237:1 › H35 CA1: produto que fica indisponível depois de carregado não entra, e o pedido aberto continua (9.0s)
H35 CA2: venda simples 145 ms, venda típica 434 ms
  ✓  33 e2e/pdv.spec.ts:280:1 › H35 CA2: venda simples em menos de 10 s e venda típica em menos de 20 s (2.8s)
  ✓  34 e2e/projeto.spec.ts:3:1 › a aplicação abre no navegador sem erro de script (598ms)
  ✓  35 e2e/sincronizacao.spec.ts:26:1 › o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio (13.2s)
  ✓  36 e2e/sincronizacao.spec.ts:51:1 › evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão (8.5s)
  ✓  37 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no computador (14.1s)
  ✓  38 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no celular (16.9s)
  ✓  39 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no computador (13.5s)
  ✓  40 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no celular (16.5s)
  ✓  41 e2e/telas.spec.ts:159:1 › todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas (1.2s)
  ✓  42 e2e/telas.spec.ts:169:1 › o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar (12.0s)
  ✓  43 e2e/telas.spec.ts:240:1 › sem preferência de movimento, menu, gaveta e menus suspensos se deslocam (4.7s)
  ✓  44 e2e/telas.spec.ts:250:1 › com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor (5.0s)
  ✓  45 e2e/telas.spec.ts:263:1 › sair com venda a sincronizar pede confirmação, com o foco no botão seguro (8.5s)
  ✓  46 e2e/telas.spec.ts:286:1 › o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso (3.3s)

  46 passed (4.7m)

Suíte completa passou.
```
