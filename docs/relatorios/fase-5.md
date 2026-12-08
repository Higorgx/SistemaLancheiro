# Relatório da Fase 5 — Caixa e recebimento

Data: 2026-12-08. Histórias: H36 a H40 (caixa) e H100 a H102 (Pix pela chave). Tag: `fase-5`.

## O que ficou pronto

- Abrir caixa (H36):
  - cada aparelho abre o seu caixa, com o valor inicial, por rota do servidor (sem internet, não abre);
  - um aparelho tem no máximo um caixa aberto na loja (D-34);
  - o trilho mostra "caixa XXXX" de quem tem caixa aberto.
- Sangria e suprimento (H37):
  - valor e motivo obrigatórios, com quem fez e quando;
  - entram pela fila do aparelho: funcionam sem internet e não duplicam no reenvio.
- Receber venda (H38):
  - F9 abre o pagamento com o valor exato em dinheiro e F9 de novo conclui; F2 dinheiro, F3 cartão;
  - dinheiro acima do que falta vira troco; cartão manual com tipo (crédito ou débito) e bandeira, sem TEF;
  - pagamento misto em várias partes; a venda fica pendente até as partes somarem o total, e nada passa do total (D-35);
  - receber exige caixa aberto neste aparelho.
- Fechar caixa (H39):
  - para cada forma, o registrado pelo sistema, o conferido pelo operador e a diferença (sobra ou falta);
  - justificativa opcional; não fecha com venda a sincronizar no aparelho.
- Caixa atribuído (H40):
  - o vendedor só movimenta, recebe e fecha o caixa que abriu; gerente e proprietário operam qualquer caixa (D-36);
  - o contador não opera caixa.
- Chave Pix da loja (H100):
  - tela Pix no menu Configurações; todos da loja veem a chave mascarada, só o proprietário vê inteira e altera;
  - a chave é validada pelo tipo (CPF e CNPJ com dígito verificador, e-mail, telefone +55, chave aleatória);
  - salvar exige a senha de novo (D-37); a auditoria guarda o valor anterior e o novo mascarados, com quem e quando;
  - cada alteração manda e-mail pela fila a todos os proprietários ativos (provedor real: PU-015).
- QR Code do Pix (H101):
  - F4 no PDV mostra o QR Code grande, o copia e cola, o valor e o recebedor, montados no aparelho, sem internet;
  - o código segue o BR Code do Banco Central, com a chave, o valor exato e o identificador da venda;
  - sem chave, o botão Pix fica desativado com o motivo; para o proprietário, com o atalho "Cadastrar chave Pix";
  - "Imprimir QR Code" põe o Pix na fila de impressão; a impressora térmica desenha o QR.
- Confirmação do Pix (H102):
  - o painel avisa que o sistema não sabe se o Pix caiu e pede para conferir no aplicativo do banco;
  - "Confirmar recebimento" quita a venda e vai para a auditoria; "Confirmar depois" deixa a venda pendente;
  - a tela Caixa lista o Pix a confirmar em destaque e confirma pela fila do aparelho, sem duplicar;
  - no fechamento, o Pix pela chave é forma própria, com registrado (o confirmado) e conferido (o extrato), e o não confirmado aparece destacado (D-39).

## Como testar

Pré-requisitos: os mesmos das fases anteriores (container `lancheiro-pg` ligado e `.env` preparado).

1. Na pasta `SistemaLancheiro/`:

   ```bash
   . "$HOME/.cargo/env"
   cargo run -- migrate
   cargo run -- db:seed
   npm install
   npm run build
   cargo run
   ```

2. Abra http://localhost:8000.

Passos sugeridos:

1. Entre como `proprietario@lancheriadoze.test` (senha `lancheiro123`) e abra "Pix" no menu:
   - escolha "E-mail", chave `loja@ze.com.br`, recebedor e cidade;
   - tente salvar com a senha errada: nada é salvo;
   - salve com a senha certa: aparece "Pix da loja salvo.".
2. Saia e entre como `vendedor@lancheriadoze.test`. Abra "Caixa" e abra o caixa com R$ 100,00.
3. No PDV, toque em "Refrigerante lata" e pressione F9 duas vezes: "Pedido XXXX-0001 recebido.".
4. Toque em "Refrigerante lata" de novo e pressione F4:
   - o QR Code aparece com R$ 7,00 e o recebedor; leia com o aplicativo do banco no celular para conferir;
   - desligue a rede nas ferramentas de desenvolvedor e repita: o QR Code continua aparecendo;
   - toque em "Confirmar depois".
5. Abra "Caixa":
   - "Pix a confirmar" mostra o pedido em destaque, e o fechamento também;
   - toque em "Confirmar recebimento": em até 5 segundos o Pix sai da lista e entra no registrado.
6. Feche o caixa informando o dinheiro, os comprovantes de cartão e o Pix do extrato: a tela mostra a diferença de cada forma.

## Revisão independente

Subagente com as três perguntas da cadência, sobre `fase-4..HEAD`, só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Todos os CAs têm teste. Três lacunas parciais: H40 CA1 não mostrava o proprietário movimentando e recebendo em caixa de outra pessoa (só fechando); H101 CA2 rodava os vetores no Node e só um no navegador; H102 CA1 não conferia o trecho "Confira no aplicativo do banco". | `vendedor_so_opera_o_caixa_que_abriu` agora tem o proprietário fazendo sangria, venda e pagamento no caixa do gerente. O teste dos vetores roda também todos os vetores dentro do navegador, com o mesmo `resources/js/pix.ts` sem os tipos. O teste da H102 confere o aviso inteiro. |
| Há teste enfraquecido, pulado ou que não verifica nada? | Nada encontrado. Observação: o teste da H102 usa a chave cadastrada pelo teste da H101, no mesmo arquivo. | Mantido: os testes de navegador rodam em ordem, um de cada vez (`workers: 1`), e o comentário no teste diz isso. |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. `caixas`, `movimentos_do_caixa`, `pagamentos`, `conferencias_do_caixa` e `chaves_pix` chamam `lancheiro_proteger_tabela_de_loja` e estão no teste de cruzamento. | — |

A primeira rodada da suíte completa também parou em `tests/interface.rs`: o QR Code usava a cor `#000` direto no componente, fora de `resources/css/app.css`. Ao corrigir, apareceu um defeito real: `bg-white` não existe no projeto (a paleta padrão do Tailwind está desligada), então no tema escuro o QR ficaria sem o fundo branco. Agora o QR usa os tokens `qr-modulo` (preto) e `qr-fundo` (branco), iguais nos dois temas, e o teste de navegador lê o QR também no tema escuro.

Dois testes de navegador novos falhavam às vezes:
- o texto do aviso aparece duas vezes, no balão e no anúncio para leitor de tela: os testes passaram a procurar o texto exato, como os demais;
- a lista do fechamento muda quando a confirmação sobe pela fila, que envia a cada 5 segundos: essa espera ganhou 15 segundos de prazo. O que se verifica não mudou.

Depois das correções, o arquivo `e2e/pix.spec.ts` passou 4 vezes seguidas.

### Critério de aceite × teste

| CA | Teste |
|---|---|
| H36 CA1 a CA3 | `tests/caixas.rs` (3 testes); `e2e/caixa.spec.ts` "H36: abre o caixa deste aparelho…" |
| H37 CA1 a CA3 | `tests/movimentos_do_caixa.rs` (4 testes); `e2e/caixa.spec.ts` "H37: sangria sem internet…" |
| H38 CA1 a CA5 | `tests/pagamentos.rs` (4 testes); unidade em `src/pagamentos.rs`; `e2e/caixa.spec.ts` "H38: recebe pelo teclado…" |
| H39 CA1 a CA3 | `tests/fechamento_do_caixa.rs` (3 testes); unidade em `src/caixa.rs`; `e2e/caixa.spec.ts` H39 |
| H40 CA1 e CA2 | `tests/caixa_atribuido.rs` `vendedor_so_opera_o_caixa_que_abriu` e `contador_nao_opera_caixa` |
| H100 CA1 a CA6 | `tests/chave_pix.rs` (5 testes); unidade em `src/pix.rs`; `chaves_pix` em `tests/cruzamento_lojas.rs`; `e2e/pix.spec.ts` "o proprietário cadastra a chave Pix…"; captura `pix` nos dois temas |
| H101 CA1, CA3, CA5 | `e2e/pix.spec.ts` "H101: Pix sem chave fica desativado; com chave, o QR Code aparece sem internet e lê o código do Rust" (QR lido da tela pelo `jsqr`, nos dois temas) |
| H101 CA2 | `src/pix.rs` `vetores_compartilhados_com_o_navegador` e `crc_do_exemplo_do_banco_central`; `e2e/pix.spec.ts` "H101: os vetores do Pix dão o mesmo código no TypeScript e no Rust, também dentro do navegador" |
| H101 CA4 | `tests/pix_impresso.rs` (2 testes); unidade em `src/impressao/escpos.rs` |
| H102 CA1 | `e2e/pix.spec.ts` "H102: Pix pela chave confirmado na hora ou depois…" |
| H102 CA2 a CA4 | `tests/pix_pela_chave.rs` (3 testes); unidade em `src/caixa.rs` e `src/pagamentos.rs`; `e2e/pix.spec.ts` H102 |

## Tempo por história com a cadência nova

Medido pelos horários dos commits e, na H101, pelos horários dos arquivos:

| História | Minutos |
|---|---|
| H36 | 8 |
| H37 | 5 |
| H38 | 10 |
| H39 | 5 |
| H40 | 5 |
| H100 | 14 |
| H101 | cerca de 12, sem contar a espera pela biblioteca do QR Code (das 03:48 às 08:28) |
| H102 | 8 |

São 8 histórias em cerca de 67 minutos de trabalho, perto de 8 minutos por história. O fechamento da fase está em [Fechamento](#fechamento).

Comparação: na Fase 4 foram 6 minutos por história, ou 13 com o fechamento.

## Checklist de interface

- [x] Pagamento no painel ao lado da comanda, no lugar da grade, sem janela por cima (`docs/design.md`, 6.1).
- [x] Atalhos de teclado do caixa: F2 dinheiro, F3 cartão, F4 Pix, F9 receber.
- [x] QR Code preto no branco nos dois temas, grande e centralizado, com o valor em destaque e o recebedor.
- [x] O aviso sobre o Pix não confirmado aparece no PDV, na tela Caixa e no fechamento.
- [x] Tela Pix e tela Caixa nos dois temas, com capturas em computador e celular; nada passa da borda direita no celular.
- [x] Sem internet: o QR Code, a sangria, o suprimento e a confirmação do Pix funcionam; abrir e fechar caixa e imprimir esperam a conexão e dizem isso.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Pix da loja | ![](telas/pix-claro-computador.png) | ![](telas/pix-escuro-celular.png) |
| PDV recebendo em Pix | ![](telas/pdv-pagamento-claro-computador.png) | ![](telas/pdv-pagamento-escuro-celular.png) |
| Caixa | ![](telas/caixa-claro-computador.png) | ![](telas/caixa-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **Fila vazia no fechamento.** O servidor confia no número de eventos pendentes que o aparelho informa ao fechar (H39 CA3). Outro aparelho não tem como saber a fila deste. Fica como está: é o mesmo aparelho que fecha o próprio caixa.
- **Pix automático ainda não existe.** A separação do Pix automático no fechamento (RF-10 CA10) vale pela forma `pix_chave`; o Pix automático entra na Fase 12 (RF-11).
- **E-mail real.** O aviso de alteração da chave Pix vai pela fila; o provedor real de e-mail continua na PU-015.
- **Dependências novas:** `uqr` 0.1.3 (desenho do QR Code) e `jsqr` 1.4.0 (só para o teste ler o QR), as duas sem dependências próprias e instaladas com a verificação TLS ligada (D-38).
- Pendências anteriores seguem como estavam: C-003, C-004, C-005, C-006, C-008, D-25, PU-015 e PU-016.

## Fechamento

Do commit da H102 (08:42) até a tag, cerca de 30 minutos. Inclui:
- revisão independente e as correções das três lacunas;
- três rodadas da suíte completa: a primeira parou na cor fora de `app.css`, a segunda na formatação e no lint do frontend (quatro avisos do código novo, resolvidos sem desligar regra, salvo o `new Function` proposital do teste dos vetores, marcado na linha), a terceira passou;
- a captura `pdv-pagamento` nos dois temas e o relatório.

Fase inteira: cerca de 97 minutos para 8 histórias, perto de 12 minutos por história com o fechamento (na Fase 4, 13).

Build de release no fim da fase: 47 s (incremental), sem erro nem aviso. Ganho de compilação: nenhum novo disponível sem sudo.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado: 170 testes Rust e 54 de navegador passando, com o build do Vite, em 7 min 29 s.

Linhas da saída, sem o registro de requisições do servidor de teste (`[WebServer]`):

```text
==> cargo fmt --check

==> cargo test
   Compiling sistema-lancheiro v0.1.0 (/home/higor-freitas/Downloads/SistemaLancheiro-master/SistemaLancheiro)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 6.11s
     Running unittests src/lib.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/99fa8b969c5d10a1/out/app-99fa8b969c5d10a1)

running 30 tests
test caixa::tests::diferenca_por_forma_e_conferencia_incompleta ... ok
test catalogo::tests::adicional_pago_soma_e_gratis_nao_muda ... ok
test catalogo::tests::escolha_obrigatoria_faltando_impede_confirmar ... ok
test caixa::tests::pix_pela_chave_so_e_exigido_de_caixa_que_teve_pix ... ok
test caixa::tests::sangria_e_suprimento_exigem_valor_positivo_e_motivo ... ok
test caixa::tests::registrado_em_dinheiro_soma_inicial_suprimento_e_recebido_e_tira_sangria ... ok
test catalogo::tests::grupo_valido_nao_impede_publicar ... ok
test catalogo::tests::menos_opcoes_que_o_minimo_impede_publicar ... ok
test catalogo::tests::minimo_maior_que_o_maximo_impede_publicar ... ok
test catalogo::tests::preco_do_combo_vale_para_o_conjunto_e_soma_adicionais ... ok
test pagamentos::tests::cartao_exige_tipo_e_bandeira ... ok
test impressao::escpos::tests::linha_qr_vira_qr_code_da_impressora ... ok
test pagamentos::tests::menos_que_o_total_deixa_pendente_e_mais_nao_fecha ... ok
test pagamentos::tests::parte_sem_valor_ou_forma_desconhecida_nao_vale ... ok
test pagamentos::tests::pix_pela_chave_entra_no_total_sem_troco ... ok
test pagamentos::tests::misto_que_soma_o_total_quita ... ok
test pix::tests::crc_do_exemplo_do_banco_central ... ok
test pix::tests::email_telefone_e_aleatoria ... ok
test pix::tests::cpf_e_cnpj_conferem_o_digito_verificador ... ok
test pix::tests::mascara_deixa_so_as_pontas ... ok
test segundo_fator::tests::segue_a_rfc_6238 ... ok
test vendas::tests::comanda_mostra_quantidade_inclui_opcoes_e_observacao ... ok
test pix::tests::decodificador_recusa_crc_errado_ou_codigo_cortado ... ok
test impressao::escpos::tests::inicia_escreve_sem_acento_e_corta ... ok
test vendas::tests::venda_que_confere_volta_com_opcoes_e_preco_congelados ... ok
test vendas::tests::indisponivel_opcao_de_outro_produto_ou_produto_fora_da_versao_rejeitam ... ok
test vendas::tests::obrigatoria_faltando_rejeita ... ok
test pix::tests::vetores_compartilhados_com_o_navegador ... ok
test pagamentos::tests::dinheiro_acima_da_parte_vira_troco ... ok
test vendas::tests::preco_ou_total_diferente_do_catalogo_rejeita ... ok

test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running unittests src/main.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c9483e2687e062b3/out/sistema_lancheiro-c9483e2687e062b3)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/acesso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0836e649b489cfa9/out/acesso-0836e649b489cfa9)

running 8 tests
test senha_fica_com_hash_e_senha_errada_nao_entra ... ok
test atras_do_balanceador_o_bloqueio_vale_so_para_quem_errou ... ok
test cinco_falhas_bloqueiam_a_proxima_tentativa ... ok
test logout_encerra_a_sessao_no_servidor ... ok
test loja_sem_vinculo_responde_404_e_rota_sem_login_vai_para_o_login ... ok
test sessao_expira_por_inatividade_e_uso_renova ... ok
test usuario_com_duas_lojas_troca_a_loja_ativa ... ok
test pdv_abre_para_quem_vende_e_nao_para_o_contador ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s

     Running tests/adaptadores.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cab0f4b2187a616e/out/adaptadores-cab0f4b2187a616e)

running 7 tests
test assinatura_do_falso_cobre_os_bytes_do_corpo ... ok
test provedores_falsos_sao_deterministicos ... ok
test provedor_de_pagamento_falso_cumpre_o_contrato ... ok
test provedor_fiscal_falso_cumpre_o_contrato ... ok
test adaptadores_nao_usam_rede_nem_leem_credencial ... ok
test provedor_real_ainda_nao_e_aceito ... ok
test provedor_padrao_e_o_falso ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running tests/agente_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7792f432f4b13d04/out/agente_impressao-7792f432f4b13d04)

running 3 tests
test origem_invalida_impede_a_partida_do_caminho_local ... ok
test caminho_local_exige_o_segredo_e_imprime ... ok
test sincronizar_imprime_a_fila_do_servidor_e_informa_os_resultados ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s

     Running tests/autorizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cdc062db6f1a447a/out/autorizacao-cdc062db6f1a447a)

running 3 tests
test gerente_ou_proprietario_autoriza_e_fica_na_auditoria ... ok
test tentativas_de_senha_tem_limite ... ok
test autorizador_inadequado_e_recusado_sem_auditoria ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s

     Running tests/cadastro.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/0eab7b7284eec7fc/out/cadastro-0eab7b7284eec7fc)

running 6 tests
test plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando ... ok
test loja_nova_nao_enxerga_dados_de_outra_loja ... ok
test erro_no_cadastro_nao_deixa_nada_pela_metade ... ok
test cadastro_cria_usuario_loja_perfis_e_vinculo_de_proprietario ... ok
test cada_modelo_aplica_a_configuracao_inicial ... ok
test cadastro_tem_limite_por_ip ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s

     Running tests/caixa_atribuido.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/ae0940a5cb9d7f9b/out/caixa_atribuido-ae0940a5cb9d7f9b)

running 2 tests
test contador_nao_opera_caixa ... ok
test vendedor_so_opera_o_caixa_que_abriu ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.90s

     Running tests/caixas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a7cd17a220b2e962/out/caixas-a7cd17a220b2e962)

running 3 tests
test abertura_so_pela_rota_do_servidor ... ok
test abrir_caixa_registra_usuario_aparelho_hora_e_valor ... ok
test caixa_aberto_no_aparelho_recusa_segunda_abertura ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.19s

     Running tests/categorias.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c7f93e8584d97845/out/categorias-c7f93e8584d97845)

running 3 tests
test categoria_de_outra_loja_nao_e_tocada ... ok
test vendedor_e_contador_so_veem ... ok
test proprietario_e_gerente_criam_editam_e_ordenam ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.63s

     Running tests/chave_pix.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/744af7ca01da2e27/out/chave_pix-744af7ca01da2e27)

running 5 tests
test senha_errada_nao_salva_nada ... ok
test modo_escolhido_na_mesma_tela ... ok
test alteracao_vai_mascarada_para_a_auditoria_e_avisa_os_proprietarios ... ok
test chave_invalida_para_o_tipo_volta_com_erro_no_campo ... ok
test outros_perfis_veem_mascarada_e_nao_alteram ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.36s

     Running tests/combos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/43547e0a253f7627/out/combos-43547e0a253f7627)

running 3 tests
test combo_de_exemplo_confere_escolha_e_preco ... ok
test combo_tem_itens_fixos_escolhas_e_preco_proprio ... ok
test combo_so_aceita_produtos_comuns_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.11s

     Running tests/configuracoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a36c32fc002f347b/out/configuracoes-a36c32fc002f347b)

running 4 tests
test reaplicar_modelo_nao_duplica_nada ... ok
test proprietario_altera_nome_telefone_e_modulos ... ok
test loja_sem_configuracao_responde_404 ... ok
test so_o_proprietario_mexe_na_configuracao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s

     Running tests/contador.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2365530fb8c886c5/out/contador-2365530fb8c886c5)

running 1 test
test contador_atende_varias_lojas_com_o_mesmo_login ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s

     Running tests/convites.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/f0b8c75b8565c386/out/convites-f0b8c75b8565c386)

running 4 tests
test proprietario_convida_e_o_email_vai_pela_fila ... ok
test aceite_cria_conta_nova_ou_vincula_a_existente ... ok
test token_invalido_vencido_ou_usado_e_recusado ... ok
test gerente_so_convida_vendedor_e_vendedor_e_contador_nao_convidam ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.29s

     Running tests/cozinha.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/8daca7c63389e1e1/out/cozinha-8daca7c63389e1e1)

running 3 tests
test venda_aceita_gera_comanda_e_aviso_no_canal_da_loja ... ok
test outra_loja_nao_ve_nem_mexe_na_cozinha ... ok
test fila_da_cozinha_do_mais_antigo_e_pronto_tira_da_fila ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s

     Running tests/cruzamento_lojas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b3aedb34c4c0598f/out/cruzamento_lojas-b3aedb34c4c0598f)

running 3 tests
test toda_tabela_com_tenant_esta_no_teste_de_cruzamento ... ok
test model_e_query_builder_da_loja_a_nao_alcancam_a_loja_b ... ok
test sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.88s

     Running tests/demonstracao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d315fd235e670389/out/demonstracao-d315fd235e670389)

running 3 tests
test seeder_de_demonstracao_recusa_producao ... ok
test seeder_roda_duas_vezes_sem_duplicar ... ok
test seeder_cria_duas_lojas_com_um_usuario_por_perfil ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s

     Running tests/fechamento_do_caixa.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/87185ef43e5e4780/out/fechamento_do_caixa-87185ef43e5e4780)

running 3 tests
test fechamento_mostra_o_valor_registrado_por_forma ... ok
test diferenca_fica_registrada_por_forma ... ok
test conferencia_incompleta_ou_fila_cheia_impedem_fechar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.26s

     Running tests/grupos_de_opcoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/cabf03ec0f19c06f/out/grupos_de_opcoes-cabf03ec0f19c06f)

running 3 tests
test grupo_obrigatorio_e_opcional_com_opcoes_pagas_e_gratis ... ok
test so_quem_edita_produtos_e_so_na_propria_loja ... ok
test grupo_invalido_impede_publicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.55s

     Running tests/impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/591d3509dec79cde/out/impressao-591d3509dec79cde)

running 11 tests
test falha_no_caminho_local_fica_na_fila_do_agente ... ok
test arquivo_corrompido_nao_trava_a_fila_local ... ok
test falha_ao_registrar_o_impresso_nao_imprime_de_novo ... ok
test mesmo_documento_nao_imprime_duas_vezes ... ok
test mesmo_uuid_de_documento_em_outra_loja_nao_colide ... ok
test agente_busca_so_a_fila_da_propria_loja ... ok
test documento_nasce_pendente_na_fila_da_loja ... ok
test falha_mantem_na_fila_e_conta_tentativas ... ok
test agente_nao_informa_resultado_de_documento_de_outra_loja ... ok
test impressao_simulada_grava_escpos_e_marca_impresso ... ok
test token_invalido_nao_acessa_a_fila ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

     Running tests/interface.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/305a6a7055c906a5/out/interface-305a6a7055c906a5)

running 3 tests
test a_deteccao_de_cor_reconhece_os_formatos ... ok
test o_app_css_tem_as_cores_do_design_e_desliga_a_paleta_padrao ... ok
test so_o_app_css_define_cor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

     Running tests/isolamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d0a16e217a013f4a/out/isolamento-d0a16e217a013f4a)

running 5 tests
test consulta_de_loja_sem_loja_ativa_falha ... ok
test o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios ... ok
test os_papeis_da_aplicacao_sao_separados_do_dono_das_tabelas ... ok
test toda_tabela_com_tenant_tem_rls_forcada ... ok
test a_plataforma_le_vinculos_e_nao_le_outras_tabelas_de_loja ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s

     Running tests/lojas_novas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/aca6efa7a22b65ed/out/lojas_novas-aca6efa7a22b65ed)

running 2 tests
test loja_nova_exige_nome_modelo_e_conta ... ok
test quem_tem_conta_cria_outra_loja_e_vira_proprietario ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s

     Running tests/movimentos_do_caixa.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/eb2243bf62856157/out/movimentos_do_caixa-eb2243bf62856157)

running 4 tests
test perfil_que_so_vende_nao_movimenta_caixa ... ok
test movimento_pela_fila_nao_duplica ... ok
test caixa_fechado_recusa_movimento ... ok
test sangria_e_suprimento_exigem_valor_e_motivo_e_registram_usuario ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.92s

     Running tests/pagamentos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/23c14769d0c30388/out/pagamentos-23c14769d0c30388)

running 4 tests
test caixa_fechado_rejeita_recebimento ... ok
test cartao_manual_e_troco_ficam_registrados ... ok
test pagamento_parcial_deixa_a_venda_pendente_ate_completar ... ok
test misto_que_soma_o_total_fecha_e_diferente_nao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.25s

     Running tests/painel.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/35f97122581110eb/out/painel-35f97122581110eb)

running 1 test
test painel_traz_o_nome_da_loja_e_a_loja_vazia ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s

     Running tests/perfis.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/88e753ca3e38f032/out/perfis-88e753ca3e38f032)

running 3 tests
test modulo_desligado_impede_criar_perfil ... ok
test proprietario_cria_perfil_com_permissoes_e_limite ... ok
test perfil_personalizado_so_faz_o_que_permite ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.49s

     Running tests/permissoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b24f518fc97ca404/out/permissoes-b24f518fc97ca404)

running 4 tests
test cada_perfil_padrao_segue_a_matriz ... ok
test loja_nova_tem_os_quatro_perfis_com_a_matriz ... ok
test permissoes_chegam_a_pagina_e_a_rota_confere_mesmo_assim ... ok
test cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.16s

     Running tests/pix_impresso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/72558a220e71c427/out/pix_impresso-72558a220e71c427)

running 2 tests
test quem_nao_vende_nao_imprime_pix ... ok
test pix_vai_para_a_fila_de_impressao_com_qr_code ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s

     Running tests/pix_pela_chave.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/99790888b84e960a/out/pix_pela_chave-99790888b84e960a)

running 3 tests
test pix_confirmado_na_hora_vai_para_a_auditoria_e_quita ... ok
test fechamento_confere_o_pix_pela_chave_como_forma_propria ... ok
test pix_nao_confirmado_fica_pendente_e_confirma_pela_fila_sem_duplicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s

     Running tests/produtos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2a7fc0035efd1488/out/produtos-2a7fc0035efd1488)

running 4 tests
test categoria_com_produto_nao_e_excluida ... ok
test produto_fica_indisponivel_e_volta ... ok
test categoria_ou_produto_de_outra_loja_e_recusado ... ok
test produto_exige_categoria_nome_e_preco ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.16s

     Running tests/projeto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d1bcef796b152b42/out/projeto-d1bcef796b152b42)

running 5 tests
test a_suite_roda_todas_as_etapas_e_para_no_primeiro_erro ... ok
test a_versao_do_framework_fica_fixada ... ok
test o_lockfile_registra_a_versao_fixada ... ok
test o_env_fica_fora_do_git_e_o_exemplo_nao_tem_segredo ... ok
test a_rota_de_saude_responde ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/segundo_fator.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d87fddc6c6d25d54/out/segundo_fator-d87fddc6c6d25d54)

running 4 tests
test proprietario_ativa_com_um_codigo_valido ... ok
test login_pede_o_codigo_e_recusa_o_errado ... ok
test outros_perfis_entram_sem_codigo ... ok
test codigo_novo_abre_a_sessao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s

     Running tests/sincronizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7b129f89987251db/out/sincronizacao-7b129f89987251db)

running 5 tests
test lote_invalido_e_recusado_com_o_campo ... ok
test lote_responde_o_estado_de_cada_evento_e_guarda_os_rejeitados ... ok
test lote_sem_sessao_ou_de_outra_loja_e_recusado ... ok
test evento_repetido_devolve_o_resultado_anterior_sem_novo_efeito ... ok
test mesmo_uuid_em_outra_loja_nao_colide ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s

     Running tests/sync_catalogo.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a595b717c7140c86/out/sync_catalogo-a595b717c7140c86)

running 3 tests
test catalogo_nao_traz_itens_de_outra_loja ... ok
test catalogo_completo_so_quando_ha_versao_mais_nova ... ok
test toda_alteracao_de_catalogo_aumenta_a_versao ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.23s

     Running tests/tempo_real.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/e8b03a52285a40ef/out/tempo_real-e8b03a52285a40ef)

running 3 tests
test o_frontend_usa_uma_camada_unica_de_tempo_real ... ok
test pedido_confirmado_vai_so_para_a_cozinha_da_loja ... ok
test so_quem_tem_vinculo_assina_a_cozinha_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

     Running tests/usuarios.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b4f820245e757e9d/out/usuarios-b4f820245e757e9d)

running 3 tests
test proprietario_muda_perfil_e_desativa_vinculo ... ok
test ultimo_proprietario_nao_sai ... ok
test gerente_so_edita_vendedor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s

     Running tests/vendas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b492b71f4ba21c3f/out/vendas-b492b71f4ba21c3f)

running 4 tests
test adicional_pago_dentro_do_combo_soma_ao_preco_do_conjunto ... ok
test venda_nao_usa_catalogo_de_outra_loja ... ok
test venda_aceita_e_gravada_com_preco_congelado_e_reenvio_nao_duplica ... ok
test venda_invalida_fica_rejeitada_e_a_conferencia_usa_a_versao_informada ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s

   Doc-tests app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


==> verificação de tipos do frontend

> types:check
> tsc --noEmit


==> lint e formatação do frontend

> check
> vp check

pass: All 63 files are correctly formatted (1064ms, 12 threads)
pass: Found no warnings, lint errors, or type errors in 56 files (1.7s, 12 threads)

==> build do Vite

> build
> vp build

transforming...
✓ 3326 modules transformed.
rendering chunks...
computing gzip size...
public/build/manifest.webmanifest                                    0.37 kB
public/build/manifest.json                                          11.72 kB │ gzip:   1.42 kB
public/build/assets/archivo-vietnamese-wdth-normal-rJmnGBSt.woff2   34.46 kB
public/build/assets/archivo-latin-ext-wdth-normal-7khWdh9v.woff2    86.24 kB
public/build/assets/archivo-latin-wdth-normal-DY7AcnAa.woff2        90.10 kB
public/build/assets/app-Dvs4TW-4.css                                35.61 kB │ gzip:   8.06 kB
public/build/assets/css-variables-conversion-C0fFPhqH.js             0.50 kB │ gzip:   0.36 kB
public/build/assets/rolldown-runtime-XKyaHtl9.js                     0.72 kB │ gzip:   0.42 kB
public/build/assets/Create-Bc8I20Od.js                               1.25 kB │ gzip:   0.67 kB
public/build/assets/Codigo-CRX2vdsQ.js                               1.31 kB │ gzip:   0.73 kB
public/build/assets/Error-DjtQhUlf.js                                1.63 kB │ gzip:   0.92 kB
public/build/assets/Escolher-BOHde2AG.js                             1.75 kB │ gzip:   0.86 kB
public/build/assets/Login-BqPg0sIe.js                                1.86 kB │ gzip:   0.95 kB
public/build/assets/Aceitar-zQ6I2esy.js                              1.93 kB │ gzip:   0.91 kB
public/build/assets/Edit-CmipH7PR.js                                 1.97 kB │ gzip:   0.93 kB
public/build/assets/Operacao-CDJ96-r3.js                             2.32 kB │ gzip:   1.12 kB
public/build/assets/Index-B1ZGRa2e.js                                2.49 kB │ gzip:   1.16 kB
public/build/assets/Retaguarda-D8Qp45dy.js                           2.70 kB │ gzip:   1.24 kB
public/build/assets/measure-Doqrs3Kc.js                              2.85 kB │ gzip:   1.28 kB
public/build/assets/Create-B4sMVCBw.js                               2.98 kB │ gzip:   1.33 kB
public/build/assets/Index-JuQWWadf.js                                3.58 kB │ gzip:   1.53 kB
public/build/assets/Index-CqRkYooV.js                                3.86 kB │ gzip:   1.62 kB
public/build/assets/Edit-DneodY6p.js                                 4.30 kB │ gzip:   1.96 kB
public/build/assets/Index-Cxo1jKsM.js                                4.60 kB │ gzip:   1.62 kB
public/build/assets/Edit-Bp_6ztN7.js                                 4.65 kB │ gzip:   1.77 kB
public/build/assets/Index-CO1ggywb.js                                5.01 kB │ gzip:   1.92 kB
public/build/assets/Index-BhzMmnVa.js                                6.67 kB │ gzip:   2.45 kB
public/build/assets/Index-BvpkIsOv.js                                9.34 kB │ gzip:   3.21 kB
public/build/assets/Edit-CPJaSfuK.js                                10.01 kB │ gzip:   3.25 kB
public/build/assets/is-svg-element-CErWHKA0.js                      11.54 kB │ gzip:   4.15 kB
public/build/assets/drag-measure-CvhxOY07.js                        14.76 kB │ gzip:   5.18 kB
public/build/assets/Index-M3Dkn0fU.js                               34.05 kB │ gzip:  11.62 kB
public/build/assets/layout-fetched-X453t486.js                      36.67 kB │ gzip:  11.68 kB
public/build/assets/measure-viewport-box-DXXwrcIl.js                47.45 kB │ gzip:  18.97 kB
public/build/assets/moldura-SDG7ZwbH.js                            104.39 kB │ gzip:  35.93 kB
public/build/assets/app-ncdzLsYW.js                                171.23 kB │ gzip:  52.01 kB
public/build/assets/ui-CnBahUHz.js                                 372.68 kB │ gzip: 118.03 kB

✓ built in 1.69s

PWA v2.0.0
mode      generateSW
precache  38 entries (1106.38 KiB)
files generated
  public/sw.js

==> testes de navegador (Playwright)

Running 54 tests using 1 worker

  ✓   1 e2e/acesso.spec.ts:5:1 › senha errada mostra o erro no campo e não entra (3.0s)
  ✓   2 e2e/acesso.spec.ts:16:1 › o contador entra, escolhe a loja, troca de loja e sai (7.5s)
  ✓   3 e2e/acesso.spec.ts:40:1 › o contador não vê o PDV no menu e o endereço responde sem permissão (2.1s)
  ✓   4 e2e/atualizacao-versao.spec.ts:32:1 › com venda pendente a versão nova espera; com a fila vazia ela entra (9.9s)
  ✓   5 e2e/cadastro.spec.ts:3:1 › o proprietário cria a loja pelo cadastro e cai no painel dela (4.9s)
  ✓   6 e2e/cadastro.spec.ts:35:1 › quem já tem conta cria outra loja pela escolha de lojas (C-007) (4.7s)
  ✓   7 e2e/caixa.spec.ts:7:1 › H36: abre o caixa deste aparelho com o valor inicial; sem internet não abre (4.6s)
  ✓   8 e2e/caixa.spec.ts:30:1 › H37: sangria sem internet fica no aparelho e sobe quando a conexão volta; suprimento exige motivo (5.0s)
  ✓   9 e2e/caixa.spec.ts:62:1 › H38: recebe pelo teclado em cartão e dinheiro, mostra o troco; sem caixa aberto não recebe (9.5s)
  ✓  10 e2e/caixa.spec.ts:130:1 › H39: fecha o caixa com o conferido por forma e a diferença; com fila no aparelho não fecha (6.2s)
  ✓  11 e2e/catalogo.spec.ts:7:1 › H27: o dono cadastra produto com preço em reais e o deixa indisponível (5.7s)
  ✓  12 e2e/catalogo.spec.ts:40:1 › H26: o vendedor vê as categorias e os produtos sem formulário de edição (2.6s)
  ✓  13 e2e/catalogo.spec.ts:55:1 › H28: o dono monta grupos com opção obrigatória e adicional pago (7.9s)
  ✓  14 e2e/catalogo.spec.ts:89:1 › H29: o dono monta um combo com item fixo e escolha de bebida e o deixa disponível (11.2s)
  ✓  15 e2e/configuracoes.spec.ts:7:1 › o proprietário altera telefone e módulos e reaplica o modelo da loja (8.1s)
  ✓  16 e2e/configuracoes.spec.ts:52:1 › o primeiro campo com erro recebe o foco (3.2s)
  ✓  17 e2e/configuracoes.spec.ts:61:1 › quem não é proprietário não vê Configurações no menu (1.7s)
  ✓  18 e2e/interface.spec.ts:6:5 › base visual › a fonte Archivo vem do próprio servidor, sem nenhum endereço externo (655ms)
  ✓  19 e2e/interface.spec.ts:26:5 › base visual › o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem (3.2s)
  ✓  20 e2e/interface.spec.ts:49:5 › base visual › a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho (3.7s)
  ✓  21 e2e/interface.spec.ts:70:5 › base visual › o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa (10.0s)
  ✓  22 e2e/interface.spec.ts:94:5 › base visual › o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação (4.8s)
  ✓  23 e2e/interface.spec.ts:123:5 › base visual › no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas (7.4s)
  ✓  24 e2e/interface.spec.ts:151:5 › base visual › os componentes base aparecem no PDV com um só botão principal (2.4s)
  ✓  25 e2e/interface.spec.ts:185:5 › base visual › selo e aviso aparecem no Painel com o estado em texto e a cor do tom (2.5s)
  ✓  26 e2e/interface.spec.ts:203:5 › base visual › a página de erro explica em português e oferece o caminho de volta (815ms)
  ✓  27 e2e/interface.spec.ts:214:1 › quem usa teclado pula direto para o conteúdo (3.0s)
  ✓  28 e2e/painel.spec.ts:21:1 › CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado (2.2s)
  ✓  29 e2e/painel.spec.ts:40:1 › CA2: a loja sem produtos vê o nome da loja e o próximo passo (2.5s)
  ✓  30 e2e/pdv-offline.spec.ts:8:1 › o build gera manifesto, ícone e /sw.js com escopo / (1.4s)
  ✓  31 e2e/pdv-offline.spec.ts:28:1 › depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não (7.2s)
  ✓  32 e2e/pdv.spec.ts:7:1 › H31: busca e categorias filtram o catálogo guardado no aparelho; produto simples entra na comanda e indisponível fica desativado (4.4s)
  ✓  33 e2e/pdv.spec.ts:56:1 › H32: opções obrigatórias travam o Adicionar; adicionais, observação e combo aparecem na comanda (4.9s)
  ✓  34 e2e/pdv.spec.ts:135:1 › H33: confirmar grava a venda no aparelho com UUID e número do aparelho, e ela sobe quando há internet (5.9s)
  ✓  35 e2e/pdv.spec.ts:177:1 › H34: a cozinha, no tema escuro, mostra os pedidos do mais antigo para o mais novo e "Pronto" tira da fila (10.5s)
  ✓  36 e2e/pdv.spec.ts:239:1 › H35 CA1: produto que fica indisponível depois de carregado não entra, e o pedido aberto continua (9.3s)
H35 CA2: venda simples 446 ms, venda típica 660 ms
  ✓  37 e2e/pdv.spec.ts:283:1 › H35 CA2: venda simples em menos de 10 s e venda típica em menos de 20 s (5.5s)
  ✓  38 e2e/pix.spec.ts:20:1 › o proprietário cadastra a chave Pix com a senha de novo (7.7s)
  ✓  39 e2e/pix.spec.ts:57:1 › H101: os vetores do Pix dão o mesmo código no TypeScript e no Rust, também dentro do navegador (550ms)
  ✓  40 e2e/pix.spec.ts:110:1 › H101: Pix sem chave fica desativado; com chave, o QR Code aparece sem internet e lê o código do Rust (10.6s)
  ✓  41 e2e/pix.spec.ts:173:1 › H102: Pix pela chave confirmado na hora ou depois no Caixa, destacado e conferido no fechamento (5.4s)
  ✓  42 e2e/projeto.spec.ts:3:1 › a aplicação abre no navegador sem erro de script (846ms)
  ✓  43 e2e/sincronizacao.spec.ts:26:1 › o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio (13.5s)
  ✓  44 e2e/sincronizacao.spec.ts:51:1 › evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão (7.8s)
  ✓  45 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no computador (21.5s)
  ✓  46 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no celular (25.7s)
  ✓  47 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no computador (15.0s)
  ✓  48 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no celular (23.1s)
  ✓  49 e2e/telas.spec.ts:175:1 › todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas (1.3s)
  ✓  50 e2e/telas.spec.ts:185:1 › o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar (12.4s)
  ✓  51 e2e/telas.spec.ts:256:1 › sem preferência de movimento, menu, gaveta e menus suspensos se deslocam (5.9s)
  ✓  52 e2e/telas.spec.ts:266:1 › com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor (5.4s)
  ✓  53 e2e/telas.spec.ts:279:1 › sair com venda a sincronizar pede confirmação, com o foco no botão seguro (8.7s)
  ✓  54 e2e/telas.spec.ts:302:1 › o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso (2.9s)

  54 passed (6.2m)

Suíte completa passou.

real	7m28,937s
user	5m13,008s
sys	1m15,804s
```
