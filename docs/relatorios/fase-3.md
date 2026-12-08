# Relatório da Fase 3 — Produtos, categorias, adicionais e combos

Data: 2026-12-08. Histórias: H26 a H30. Tag: `fase-3`.

## O que ficou pronto

- Categorias (H26): `/categorias` com criar, renomear, ordenar e excluir.
  - Proprietário e Gerente editam; Vendedor e Contador só veem.
  - Categoria com produto não é excluída (D-30).
- Produtos (H27): `/produtos` agrupado por categoria.
  - Cada produto tem nome único na loja, preço em centavos (zero vale) e "Disponível para venda".
  - Categoria de outra loja é recusada pela chave composta `(tenant_id, categoria_id)`.
  - O Painel conta os produtos de verdade.
- Grupos de opções (H28): na página do produto (`/produtos/{id}/editar`).
  - Cada grupo tem mínimo e máximo de escolhas; mínimo acima de zero torna o grupo obrigatório.
  - Opções têm preço adicional, zero para grátis.
  - Produto com grupo inválido não fica disponível (D-31). Exemplo: mínimo maior que o máximo, ou menos opções que o mínimo.
- Combos (H29): o combo é um produto marcado (D-32), com preço próprio.
  - Tem itens fixos, como lanche e batata.
  - Tem escolhas cujas opções apontam para produtos comuns da loja, como a bebida, com acréscimo.
  - Nasce indisponível e não fica vazio enquanto disponível.
- Catálogo versionado (H30): cada alteração no catálogo sobe a versão da loja.
  - A versão sobe por gatilho no banco, então nenhuma escrita esquece de avisar.
  - `GET /sync/catalogo?versao=N` devolve o catálogo inteiro da loja ativa quando há versão mais nova, e 204 quando não há.
- Regras de venda do catálogo em `src/catalogo.rs`, com teste de unidade. O PDV da Fase 4 vai usá-las (C-009):
  - preço do item com adicionais;
  - conferência das escolhas obrigatórias;
  - preço do combo.
- Cardápio de exemplo no seeder, só para a Lancheria do Zé:
  - 4 categorias e 9 produtos;
  - X-Salada com ponto da carne e adicionais;
  - "Combo X-Burger" com bebida à escolha.

  A Hamburgueria Centro continua sem produtos, para os testes de loja vazia.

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

2. Abra http://localhost:8000 e entre como `proprietario@lancheriadoze.test` (senha `lancheiro123`).

Passos sugeridos:

1. Em "Categorias", crie "Açaí":
   - suba e desça a categoria com as setas;
   - renomeie;
   - exclua. Tente também excluir "Lanches": é recusado porque tem produto.
2. Em "Produtos", crie um produto em "Açaí" com preço 0,00 e outro com preço 12,50. Desmarque "Disponível para venda" em um deles: o selo "Indisponível" aparece na lista.
3. Abra "X-Salada": veja "Ponto da carne (obrigatório, escolher 1)" e "Adicionais" com Bacon R$ 4,00 e Cebola grátis.
   - Crie um grupo com mínimo 3 e só uma opção: o aviso de problema aparece.
   - O produto não fica disponível até corrigir.
4. Crie um produto marcando "É um combo". Ele nasce indisponível.
   - Em "Itens do combo", escolha o lanche e a batata.
   - Em "Escolhas do combo", crie "Bebida" com refrigerante (acréscimo 0) e suco (acréscimo 2,00).
   - Marque "Disponível para venda" e salve.
5. Entre como `vendedor@lancheriadoze.test`: "Produtos" e "Categorias" aparecem sem formulário de edição.
6. Catálogo do PDV, com a sessão aberta no navegador:
   - `http://localhost:8000/sync/catalogo` mostra o JSON com a versão;
   - `http://localhost:8000/sync/catalogo?versao=<a versão mostrada>` responde vazio (204);
   - altere qualquer produto e abra de novo: a versão subiu.

   Num banco que já existia antes da H30, a loja está na versão 0 até a primeira alteração. Mesmo assim, o aparelho sem catálogo (sem `versao`) recebe o catálogo inteiro.

## Revisão independente

Feita por um agente separado sobre `git diff fase-2..HEAD`, limitada às três perguntas da cadência. Sem revisão de estilo.

| Pergunta | Resposta | Ressalvas e o que foi feito |
|---|---|---|
| Algum critério de aceite está sem teste real? | Não | Todos os CAs de H26 a H30 têm teste (tabela abaixo). Três ressalvas:<br>(1) H28 CA4, H29 CA2 e H29 CA3 têm só teste de unidade, porque as funções ainda não têm chamador. Elas entram no PDV da Fase 4, com teste de integração (C-009).<br>(2) O gatilho da tabela `opcoes` não era provado isolado, porque salvar o grupo sempre mexe no grupo também. Corrigido: o teste altera só a opção e confere a versão.<br>(3) `POST /produtos` e `PUT /categorias/ordem` não estavam no teste do H30 CA1. Corrigido: entraram |
| Algum teste foi enfraquecido, pulado ou não verifica nada? | Sim, um, corrigido | O cruzamento da ordem em `tests/categorias.rs` mandava "Lanches", que já é a primeira. Se o filtro falhasse, nada mudaria e o teste passaria. Agora manda "Sobremesas", a última: com o filtro quebrado, ela iria para o topo e o teste falharia. Nenhum `#[ignore]`, `test.skip` ou asserção removida. Os quatro testes antigos ajustados mantêm o que o CA pede: o Painel vazio agora usa a Hamburgueria Centro, e as telas esperam "1 de 4 feitos" |
| Alguma tabela de loja está sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não | As seis tabelas novas usam `lancheiro_proteger_tabela_de_loja` e estão em `tests/cruzamento_lojas.rs`: `categorias`, `produtos`, `grupos_de_opcoes`, `opcoes`, `itens_do_combo` e `versoes_do_catalogo` |

Correções encontradas no fechamento, fora das três perguntas:
- **Aparelho sem catálogo recebia 204.** Era o caso de uma loja na versão 0: uma loja de banco anterior à H30, porque a RLS forçada impede preencher a versão na migration. Corrigido: sem `versao`, o aparelho recebe o catálogo inteiro, mesmo vazio. `tests/sync_catalogo.rs` (CA3) confere a versão 0 vazia e o 204 para `?versao=0`.
- **Exclusão em cascata com erro 500.** Excluir um grupo de opções dava 500 depois da H30. O gatilho de versão também roda na cascata das opções, e a cascata roda como dono da tabela, que a RLS forçada barra. Corrigido na própria migration da H30, antes do commit: o gatilho só age no papel da aplicação, e a linha-mãe já sobe a versão no mesmo comando. `tests/sync_catalogo.rs` cobre a exclusão em cascata.
- **Lista de produtos cortada no celular.** No celular, a lista de produtos passava da borda direita: um nome longo alargava a coluna e o preço ficava cortado. A grade não tinha coluna explícita. Corrigido com `grid-cols-1` nas cinco telas com essa grade: Produtos, Categorias, Pessoas, Perfis e Painel. `e2e/telas.spec.ts` agora falha se algum elemento da tela passar da borda direita. A checagem foi conferida com o defeito de volta: falhou em "produtos" nos dois temas.

### Critério de aceite × teste

| CA | Teste |
|---|---|
| H26 CA1 | `tests/categorias.rs` `proprietario_e_gerente_criam_editam_e_ordenam` e `vendedor_e_contador_so_veem`; `e2e/catalogo.spec.ts` (H26) |
| H26 CA2 | `tests/produtos.rs` `categoria_com_produto_nao_e_excluida` (D-30) |
| H26 cruzamento | `tests/categorias.rs` `categoria_de_outra_loja_nao_e_tocada` |
| H27 CA1 | `tests/produtos.rs` `produto_exige_categoria_nome_e_preco` |
| H27 CA2 | `tests/produtos.rs` `produto_fica_indisponivel_e_volta`; `e2e/catalogo.spec.ts` (H27) |
| H27 CA3 | `tests/produtos.rs` `categoria_ou_produto_de_outra_loja_e_recusado` |
| H28 CA1 e CA2 | `tests/grupos_de_opcoes.rs` `grupo_obrigatorio_e_opcional_com_opcoes_pagas_e_gratis`; `src/catalogo.rs` `escolha_obrigatoria_faltando_impede_confirmar`; `e2e/catalogo.spec.ts` (H28) |
| H28 CA3 | `tests/grupos_de_opcoes.rs` `grupo_invalido_impede_publicar`; `src/catalogo.rs` `minimo_maior_que_o_maximo_impede_publicar` e `menos_opcoes_que_o_minimo_impede_publicar` |
| H28 CA4 | `src/catalogo.rs` `adicional_pago_soma_e_gratis_nao_muda` (integração com a venda: C-009) |
| H29 CA1 | `tests/combos.rs` `combo_tem_itens_fixos_escolhas_e_preco_proprio` e `combo_so_aceita_produtos_comuns_da_loja`; `e2e/catalogo.spec.ts` (H29) |
| H29 CA2 e CA3 | `tests/combos.rs` `combo_de_exemplo_confere_escolha_e_preco`; `src/catalogo.rs` `preco_do_combo_vale_para_o_conjunto_e_soma_adicionais` (integração com a venda: C-009) |
| H30 CA1 | `tests/sync_catalogo.rs` `toda_alteracao_de_catalogo_aumenta_a_versao` |
| H30 CA2 | `tests/sync_catalogo.rs` `catalogo_completo_so_quando_ha_versao_mais_nova` |
| H30 CA3 | `tests/sync_catalogo.rs` `catalogo_nao_traz_itens_de_outra_loja` |

## Tempo por história com a cadência nova

Medido pelos horários dos commits:
- **Histórias:** H26 a H30, de 00:55 (fechamento da Fase 2) a 01:30. São 5 histórias em 35 minutos, cerca de 7 minutos por história.
- **Fechamento:** de 01:30 a 01:52. Inclui a suíte completa (quatro rodadas: uma parou na formatação do frontend, as outras validaram as correções), a revisão, as correções, o build de release e o relatório.
- **Fase inteira:** 5 histórias de 00:55 a 01:52, cerca de 11 minutos por história com o fechamento.

Comparação:
- Na Fase 2 foram 3 minutos por história, ou 6 com o fechamento.
- Esta fase teve mais tabela, gatilho e tela por história, e por isso foi mais lenta.

Build de release no fim da fase: 35 s (incremental sobre o build da Fase 2), sem erro nem aviso. Ganho de compilação: nenhum novo disponível sem sudo.

## Checklist de interface

- [x] As telas novas ficam na retaguarda (D-19), no grupo Catálogo do menu:
  - Categorias e Produtos, para quem tem `produtos_ver`;
  - a edição do produto, aberta pela lista.
- [x] Funcionam nos dois temas, com capturas em computador e celular em `docs/relatorios/telas/` (categorias, produtos, produto).
- [x] Nada passa da borda direita no celular, conferido por teste em todas as telas capturadas.
- [x] Os formulários seguem a seção 14 do `docs/design.md`: erro embaixo do campo e foco no primeiro campo com erro.
- [x] Preços em reais com vírgula; a digitação aceita "25,90".
- [x] Exclusões pedem confirmação (`Confirmacao`), sem janela para ações comuns.
- [x] Movimento: nada novo além dos tokens existentes.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Categorias | ![](telas/categorias-claro-computador.png) | ![](telas/categorias-escuro-celular.png) |
| Produtos | ![](telas/produtos-claro-computador.png) | ![](telas/produtos-escuro-celular.png) |
| Produto (X-Salada) | ![](telas/produto-claro-computador.png) | ![](telas/produto-escuro-celular.png) |

As capturas saem do banco dos testes de navegador. Por isso a lista pode mostrar produtos criados por outros testes, com número no nome.

## Problemas conhecidos

- C-009: as regras de venda do catálogo só são usadas pelo PDV da Fase 4, que trará o teste de integração delas.
- Pendências anteriores seguem como estavam: C-003 a C-006, C-008, D-25 e PU-015.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado: 115 testes Rust e 40 de navegador passando, com o build do Vite.

Linhas da saída, sem o registro de requisições do servidor de teste (`[WebServer]`):

```text

==> cargo fmt --check

==> cargo test
   Compiling sistema-lancheiro v0.1.0 (/home/higor-freitas/Downloads/SistemaLancheiro-master/SistemaLancheiro)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 13.45s
     Running unittests src/lib.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/99fa8b969c5d10a1/out/app-99fa8b969c5d10a1)

running 8 tests
test catalogo::tests::adicional_pago_soma_e_gratis_nao_muda ... ok
test catalogo::tests::escolha_obrigatoria_faltando_impede_confirmar ... ok
test catalogo::tests::grupo_valido_nao_impede_publicar ... ok
test catalogo::tests::menos_opcoes_que_o_minimo_impede_publicar ... ok
test catalogo::tests::minimo_maior_que_o_maximo_impede_publicar ... ok
test catalogo::tests::preco_do_combo_vale_para_o_conjunto_e_soma_adicionais ... ok
test impressao::escpos::tests::inicia_escreve_sem_acento_e_corta ... ok
test segundo_fator::tests::segue_a_rfc_6238 ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c9483e2687e062b3/out/sistema_lancheiro-c9483e2687e062b3)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/acesso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0836e649b489cfa9/out/acesso-0836e649b489cfa9)

running 8 tests
test senha_fica_com_hash_e_senha_errada_nao_entra ... ok
test loja_sem_vinculo_responde_404_e_rota_sem_login_vai_para_o_login ... ok
test atras_do_balanceador_o_bloqueio_vale_so_para_quem_errou ... ok
test logout_encerra_a_sessao_no_servidor ... ok
test sessao_expira_por_inatividade_e_uso_renova ... ok
test cinco_falhas_bloqueiam_a_proxima_tentativa ... ok
test usuario_com_duas_lojas_troca_a_loja_ativa ... ok
test pdv_abre_para_quem_vende_e_nao_para_o_contador ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.37s

     Running tests/adaptadores.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cab0f4b2187a616e/out/adaptadores-cab0f4b2187a616e)

running 7 tests
test assinatura_do_falso_cobre_os_bytes_do_corpo ... ok
test provedor_de_pagamento_falso_cumpre_o_contrato ... ok
test provedores_falsos_sao_deterministicos ... ok
test provedor_fiscal_falso_cumpre_o_contrato ... ok
test adaptadores_nao_usam_rede_nem_leem_credencial ... ok
test provedor_real_ainda_nao_e_aceito ... ok
test provedor_padrao_e_o_falso ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s

     Running tests/agente_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7792f432f4b13d04/out/agente_impressao-7792f432f4b13d04)

running 3 tests
test origem_invalida_impede_a_partida_do_caminho_local ... ok
test caminho_local_exige_o_segredo_e_imprime ... ok
test sincronizar_imprime_a_fila_do_servidor_e_informa_os_resultados ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

     Running tests/autorizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cdc062db6f1a447a/out/autorizacao-cdc062db6f1a447a)

running 3 tests
test tentativas_de_senha_tem_limite ... ok
test gerente_ou_proprietario_autoriza_e_fica_na_auditoria ... ok
test autorizador_inadequado_e_recusado_sem_auditoria ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s

     Running tests/cadastro.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0eab7b7284eec7fc/out/cadastro-0eab7b7284eec7fc)

running 6 tests
test plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando ... ok
test loja_nova_nao_enxerga_dados_de_outra_loja ... ok
test cadastro_cria_usuario_loja_perfis_e_vinculo_de_proprietario ... ok
test erro_no_cadastro_nao_deixa_nada_pela_metade ... ok
test cada_modelo_aplica_a_configuracao_inicial ... ok
test cadastro_tem_limite_por_ip ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests/categorias.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c7f93e8584d97845/out/categorias-c7f93e8584d97845)

running 3 tests
test categoria_de_outra_loja_nao_e_tocada ... ok
test vendedor_e_contador_so_veem ... ok
test proprietario_e_gerente_criam_editam_e_ordenam ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.44s

     Running tests/combos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/43547e0a253f7627/out/combos-43547e0a253f7627)

running 3 tests
test combo_de_exemplo_confere_escolha_e_preco ... ok
test combo_tem_itens_fixos_escolhas_e_preco_proprio ... ok
test combo_so_aceita_produtos_comuns_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.46s

     Running tests/configuracoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a36c32fc002f347b/out/configuracoes-a36c32fc002f347b)

running 4 tests
test reaplicar_modelo_nao_duplica_nada ... ok
test loja_sem_configuracao_responde_404 ... ok
test proprietario_altera_nome_telefone_e_modulos ... ok
test so_o_proprietario_mexe_na_configuracao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.26s

     Running tests/contador.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2365530fb8c886c5/out/contador-2365530fb8c886c5)

running 1 test
test contador_atende_varias_lojas_com_o_mesmo_login ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.29s

     Running tests/convites.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/f0b8c75b8565c386/out/convites-f0b8c75b8565c386)

running 4 tests
test proprietario_convida_e_o_email_vai_pela_fila ... ok
test token_invalido_vencido_ou_usado_e_recusado ... ok
test aceite_cria_conta_nova_ou_vincula_a_existente ... ok
test gerente_so_convida_vendedor_e_vendedor_e_contador_nao_convidam ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.36s

     Running tests/cruzamento_lojas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b3aedb34c4c0598f/out/cruzamento_lojas-b3aedb34c4c0598f)

running 3 tests
test toda_tabela_com_tenant_esta_no_teste_de_cruzamento ... ok
test model_e_query_builder_da_loja_a_nao_alcancam_a_loja_b ... ok
test sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.06s

     Running tests/demonstracao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d315fd235e670389/out/demonstracao-d315fd235e670389)

running 3 tests
test seeder_de_demonstracao_recusa_producao ... ok
test seeder_roda_duas_vezes_sem_duplicar ... ok
test seeder_cria_duas_lojas_com_um_usuario_por_perfil ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.66s

     Running tests/grupos_de_opcoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cabf03ec0f19c06f/out/grupos_de_opcoes-cabf03ec0f19c06f)

running 3 tests
test so_quem_edita_produtos_e_so_na_propria_loja ... ok
test grupo_obrigatorio_e_opcional_com_opcoes_pagas_e_gratis ... ok
test grupo_invalido_impede_publicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.66s

     Running tests/impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/591d3509dec79cde/out/impressao-591d3509dec79cde)

running 11 tests
test falha_ao_registrar_o_impresso_nao_imprime_de_novo ... ok
test falha_no_caminho_local_fica_na_fila_do_agente ... ok
test mesmo_documento_nao_imprime_duas_vezes ... ok
test arquivo_corrompido_nao_trava_a_fila_local ... ok
test documento_nasce_pendente_na_fila_da_loja ... ok
test mesmo_uuid_de_documento_em_outra_loja_nao_colide ... ok
test agente_busca_so_a_fila_da_propria_loja ... ok
test agente_nao_informa_resultado_de_documento_de_outra_loja ... ok
test impressao_simulada_grava_escpos_e_marca_impresso ... ok
test token_invalido_nao_acessa_a_fila ... ok
test falha_mantem_na_fila_e_conta_tentativas ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s

     Running tests/interface.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/305a6a7055c906a5/out/interface-305a6a7055c906a5)

running 3 tests
test a_deteccao_de_cor_reconhece_os_formatos ... ok
test o_app_css_tem_as_cores_do_design_e_desliga_a_paleta_padrao ... ok
test so_o_app_css_define_cor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/isolamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d0a16e217a013f4a/out/isolamento-d0a16e217a013f4a)

running 5 tests
test o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios ... ok
test os_papeis_da_aplicacao_sao_separados_do_dono_das_tabelas ... ok
test consulta_de_loja_sem_loja_ativa_falha ... ok
test toda_tabela_com_tenant_tem_rls_forcada ... ok
test a_plataforma_le_vinculos_e_nao_le_outras_tabelas_de_loja ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

     Running tests/lojas_novas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/aca6efa7a22b65ed/out/lojas_novas-aca6efa7a22b65ed)

running 2 tests
test loja_nova_exige_nome_modelo_e_conta ... ok
test quem_tem_conta_cria_outra_loja_e_vira_proprietario ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.45s

     Running tests/painel.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/35f97122581110eb/out/painel-35f97122581110eb)

running 1 test
test painel_traz_o_nome_da_loja_e_a_loja_vazia ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s

     Running tests/perfis.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/88e753ca3e38f032/out/perfis-88e753ca3e38f032)

running 3 tests
test modulo_desligado_impede_criar_perfil ... ok
test proprietario_cria_perfil_com_permissoes_e_limite ... ok
test perfil_personalizado_so_faz_o_que_permite ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s

     Running tests/permissoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b24f518fc97ca404/out/permissoes-b24f518fc97ca404)

running 4 tests
test cada_perfil_padrao_segue_a_matriz ... ok
test loja_nova_tem_os_quatro_perfis_com_a_matriz ... ok
test permissoes_chegam_a_pagina_e_a_rota_confere_mesmo_assim ... ok
test cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.19s

     Running tests/produtos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2a7fc0035efd1488/out/produtos-2a7fc0035efd1488)

running 4 tests
test categoria_com_produto_nao_e_excluida ... ok
test categoria_ou_produto_de_outra_loja_e_recusado ... ok
test produto_fica_indisponivel_e_volta ... ok
test produto_exige_categoria_nome_e_preco ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.66s

     Running tests/projeto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d1bcef796b152b42/out/projeto-d1bcef796b152b42)

running 5 tests
test a_suite_roda_todas_as_etapas_e_para_no_primeiro_erro ... ok
test a_versao_do_framework_fica_fixada ... ok
test o_lockfile_registra_a_versao_fixada ... ok
test o_env_fica_fora_do_git_e_o_exemplo_nao_tem_segredo ... ok
test a_rota_de_saude_responde ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s

     Running tests/segundo_fator.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d87fddc6c6d25d54/out/segundo_fator-d87fddc6c6d25d54)

running 4 tests
test proprietario_ativa_com_um_codigo_valido ... ok
test login_pede_o_codigo_e_recusa_o_errado ... ok
test outros_perfis_entram_sem_codigo ... ok
test codigo_novo_abre_a_sessao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

     Running tests/sincronizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7b129f89987251db/out/sincronizacao-7b129f89987251db)

running 5 tests
test lote_invalido_e_recusado_com_o_campo ... ok
test lote_responde_o_estado_de_cada_evento_e_guarda_os_rejeitados ... ok
test mesmo_uuid_em_outra_loja_nao_colide ... ok
test lote_sem_sessao_ou_de_outra_loja_e_recusado ... ok
test evento_repetido_devolve_o_resultado_anterior_sem_novo_efeito ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s

     Running tests/sync_catalogo.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a595b717c7140c86/out/sync_catalogo-a595b717c7140c86)

running 3 tests
test catalogo_nao_traz_itens_de_outra_loja ... ok
test catalogo_completo_so_quando_ha_versao_mais_nova ... ok
test toda_alteracao_de_catalogo_aumenta_a_versao ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s

     Running tests/tempo_real.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/e8b03a52285a40ef/out/tempo_real-e8b03a52285a40ef)

running 3 tests
test o_frontend_usa_uma_camada_unica_de_tempo_real ... ok
test pedido_confirmado_vai_so_para_a_cozinha_da_loja ... ok
test so_quem_tem_vinculo_assina_a_cozinha_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s

     Running tests/usuarios.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b4f820245e757e9d/out/usuarios-b4f820245e757e9d)

running 3 tests
test proprietario_muda_perfil_e_desativa_vinculo ... ok
test ultimo_proprietario_nao_sai ... ok
test gerente_so_edita_vendedor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.01s

   Doc-tests app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


==> verificação de tipos do frontend

> types:check
> tsc --noEmit


==> lint e formatação do frontend

> check
> vp check

pass: All 52 files are correctly formatted (912ms, 12 threads)
pass: Found no warnings, lint errors, or type errors in 46 files (1.4s, 12 threads)

==> build do Vite

> build
> vp build

transforming...
✓ 3318 modules transformed.
rendering chunks...
computing gzip size...
public/build/manifest.webmanifest                                    0.37 kB
public/build/manifest.json                                          10.12 kB │ gzip:   1.29 kB
public/build/assets/archivo-vietnamese-wdth-normal-rJmnGBSt.woff2   34.46 kB
public/build/assets/archivo-latin-ext-wdth-normal-7khWdh9v.woff2    86.24 kB
public/build/assets/archivo-latin-wdth-normal-DY7AcnAa.woff2        90.10 kB
public/build/assets/app-BK4mtlBw.css                                34.29 kB │ gzip:   7.79 kB
public/build/assets/css-variables-conversion-C0fFPhqH.js             0.50 kB │ gzip:   0.36 kB
public/build/assets/rolldown-runtime-XKyaHtl9.js                     0.72 kB │ gzip:   0.42 kB
public/build/assets/Create-CU2evq9F.js                               1.25 kB │ gzip:   0.67 kB
public/build/assets/Codigo-C5TeKI0J.js                               1.31 kB │ gzip:   0.73 kB
public/build/assets/Error-B9LUeG-c.js                                1.63 kB │ gzip:   0.92 kB
public/build/assets/Escolher-DcJ24rQf.js                             1.75 kB │ gzip:   0.86 kB
public/build/assets/Login-keXp2e2P.js                                1.86 kB │ gzip:   0.95 kB
public/build/assets/Aceitar-EINMQ5uJ.js                              1.93 kB │ gzip:   0.91 kB
public/build/assets/Edit-DWA4avos.js                                 1.97 kB │ gzip:   0.93 kB
public/build/assets/Retaguarda-CR8Zbe6n.js                           2.71 kB │ gzip:   1.25 kB
public/build/assets/measure-Doqrs3Kc.js                              2.85 kB │ gzip:   1.28 kB
public/build/assets/Create-CXFwpjBH.js                               2.98 kB │ gzip:   1.32 kB
public/build/assets/Index-B_iXt_V-.js                                3.59 kB │ gzip:   1.52 kB
public/build/assets/Index-gydv0h5k.js                                3.85 kB │ gzip:   1.62 kB
public/build/assets/Edit-CoNDO3qm.js                                 4.30 kB │ gzip:   1.96 kB
public/build/assets/Index-C38eHnLY.js                                4.59 kB │ gzip:   1.62 kB
public/build/assets/Index-Dcm3SIiM.js                                4.74 kB │ gzip:   2.03 kB
public/build/assets/Index-CrnyNIJe.js                                5.01 kB │ gzip:   1.92 kB
public/build/assets/Index-DVQ0rzfV.js                                6.67 kB │ gzip:   2.44 kB
public/build/assets/Edit-Dwbrte3A.js                                10.01 kB │ gzip:   3.25 kB
public/build/assets/is-svg-element-CErWHKA0.js                      11.54 kB │ gzip:   4.15 kB
public/build/assets/drag-measure-PTIA6dgd.js                        14.76 kB │ gzip:   5.18 kB
public/build/assets/layout-fetched-hrKizje-.js                      36.67 kB │ gzip:  11.68 kB
public/build/assets/measure-viewport-box-DXXwrcIl.js                47.45 kB │ gzip:  18.97 kB
public/build/assets/moldura-XEu1ffj4.js                            102.77 kB │ gzip:  35.40 kB
public/build/assets/app-B4hfGs3A.js                                138.50 kB │ gzip:  43.94 kB
public/build/assets/ui-VW0cpI1h.js                                 372.49 kB │ gzip: 117.97 kB

✓ built in 1.13s

PWA v2.0.0
mode      generateSW
precache  34 entries (1024.37 KiB)
files generated
  public/sw.js

==> testes de navegador (Playwright)

Running 40 tests using 1 worker

  ✓   1 e2e/acesso.spec.ts:5:1 › senha errada mostra o erro no campo e não entra (2.7s)
  ✓   2 e2e/acesso.spec.ts:16:1 › o contador entra, escolhe a loja, troca de loja e sai (5.9s)
  ✓   3 e2e/acesso.spec.ts:40:1 › o contador não vê o PDV no menu e o endereço responde sem permissão (1.9s)
  ✓   4 e2e/atualizacao-versao.spec.ts:32:1 › com venda pendente a versão nova espera; com a fila vazia ela entra (9.8s)
  ✓   5 e2e/cadastro.spec.ts:3:1 › o proprietário cria a loja pelo cadastro e cai no painel dela (4.9s)
  ✓   6 e2e/cadastro.spec.ts:35:1 › quem já tem conta cria outra loja pela escolha de lojas (C-007) (4.3s)
  ✓   7 e2e/catalogo.spec.ts:7:1 › H27: o dono cadastra produto com preço em reais e o deixa indisponível (7.5s)
  ✓   8 e2e/catalogo.spec.ts:40:1 › H26: o vendedor vê as categorias e os produtos sem formulário de edição (3.3s)
  ✓   9 e2e/catalogo.spec.ts:55:1 › H28: o dono monta grupos com opção obrigatória e adicional pago (7.6s)
  ✓  10 e2e/catalogo.spec.ts:89:1 › H29: o dono monta um combo com item fixo e escolha de bebida e o deixa disponível (5.8s)
  ✓  11 e2e/configuracoes.spec.ts:7:1 › o proprietário altera telefone e módulos e reaplica o modelo da loja (7.4s)
  ✓  12 e2e/configuracoes.spec.ts:52:1 › o primeiro campo com erro recebe o foco (3.8s)
  ✓  13 e2e/configuracoes.spec.ts:61:1 › quem não é proprietário não vê Configurações no menu (2.3s)
  ✓  14 e2e/interface.spec.ts:6:5 › base visual › a fonte Archivo vem do próprio servidor, sem nenhum endereço externo (828ms)
  ✓  15 e2e/interface.spec.ts:26:5 › base visual › o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem (3.0s)
  ✓  16 e2e/interface.spec.ts:49:5 › base visual › a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho (3.5s)
  ✓  17 e2e/interface.spec.ts:70:5 › base visual › o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa (8.9s)
  ✓  18 e2e/interface.spec.ts:94:5 › base visual › o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação (4.1s)
  ✓  19 e2e/interface.spec.ts:123:5 › base visual › no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas (7.8s)
  ✓  20 e2e/interface.spec.ts:151:5 › base visual › os componentes base aparecem no PDV com um só botão principal (3.6s)
  ✓  21 e2e/interface.spec.ts:185:5 › base visual › selo e aviso aparecem no Painel com o estado em texto e a cor do tom (4.0s)
  ✓  22 e2e/interface.spec.ts:203:5 › base visual › a página de erro explica em português e oferece o caminho de volta (789ms)
  ✓  23 e2e/interface.spec.ts:214:1 › quem usa teclado pula direto para o conteúdo (3.0s)
  ✓  24 e2e/painel.spec.ts:21:1 › CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado (2.7s)
  ✓  25 e2e/painel.spec.ts:40:1 › CA2: a loja sem produtos vê o nome da loja e o próximo passo (2.1s)
  ✓  26 e2e/pdv-offline.spec.ts:8:1 › o build gera manifesto, ícone e /sw.js com escopo / (1.0s)
  ✓  27 e2e/pdv-offline.spec.ts:28:1 › depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não (4.0s)
  ✓  28 e2e/projeto.spec.ts:3:1 › a aplicação abre no navegador sem erro de script (654ms)
  ✓  29 e2e/sincronizacao.spec.ts:26:1 › o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio (13.6s)
  ✓  30 e2e/sincronizacao.spec.ts:51:1 › evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão (8.8s)
  ✓  31 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no computador (11.7s)
  ✓  32 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no celular (14.2s)
  ✓  33 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no computador (11.7s)
  ✓  34 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no celular (14.1s)
  ✓  35 e2e/telas.spec.ts:139:1 › todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas (1.1s)
  ✓  36 e2e/telas.spec.ts:149:1 › o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar (10.3s)
  ✓  37 e2e/telas.spec.ts:220:1 › sem preferência de movimento, menu, gaveta e menus suspensos se deslocam (5.6s)
  ✓  38 e2e/telas.spec.ts:230:1 › com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor (5.6s)
  ✓  39 e2e/telas.spec.ts:243:1 › sair com venda a sincronizar pede confirmação, com o foco no botão seguro (8.3s)
  ✓  40 e2e/telas.spec.ts:266:1 › o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso (3.1s)

  40 passed (4.0m)

Suíte completa passou.
```
