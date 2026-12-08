# Relatório da Fase 6 — Impressão de comanda, pontos e estações

Data: 2026-12-08. Histórias: H41 a H46, com a H42 parcial (C-010). Tag: `fase-6`.

## O que ficou pronto

- Impressoras e pontos (H41):
  - tela Impressoras no menu Configurações, só para Proprietário e Gerente;
  - impressora com nome, conexão (USB ou rede), endereço e largura (58 ou 80 mm);
  - cada ponto (caixa, balcão, cozinha) usa uma impressora; o cupom fiscal vai para a do caixa.
- Documentos por ponto (H42, parcial):
  - caixa: cupom fiscal, pagamento, fechamento, sangria e suprimento, cada um ligado ou desligado;
  - balcão: ficha, retirada e pré-conta, cada um ligado ou desligado;
  - pagamento, fechamento, sangria, suprimento e ficha só vão para a fila quando estão ligados;
  - cupom fiscal, retirada e pré-conta ainda não são gerados: aparecem desativados, com a etapa em que chegam (Fase 13, Fase 10 e Fase 11), e o servidor recusa ligá-los (C-010). A H42 fica parcial até os três saírem.
- Estações da cozinha (H43):
  - estações com nome, impressora opcional e uma estação padrão (D-40);
  - a separação começa desligada: sai uma comanda única;
  - ligada, cada estação recebe só os itens das suas categorias; categoria sem estação vai para a padrão;
  - duas estações podem usar a mesma impressora;
  - a comanda traz a estação, o número do pedido, a mesa ou comanda e as observações;
  - estação sem impressora segura a comanda na fila.
- Pareamento do agente (H44):
  - o gerente gera um código de uso único, válido por 15 minutos, mostrado uma vez;
  - o programa de impressão troca o código pelo token; o servidor guarda só o hash;
  - o agente pode ser desligado na tela; o token dele deixa de valer;
  - documento recebido pelo caminho local e pelo servidor imprime uma vez.
- Falha de impressão (H45):
  - documento que falha fica em `falha` e aparece no PDV com "Tentar de novo";
  - só sai da fila impresso ou descartado com autorização de Gerente ou Proprietário e motivo (D-41).
- Reimpressão (H46):
  - tela Impressões no menu Operação, com os últimos documentos e o estado de cada um;
  - reimprimir cria documento novo, ligado ao original, marcado como reimpressão, com quem pediu e quando;
  - documento que falhou volta pela opção "Tentar de novo", não pela reimpressão;
  - o vendedor só reimprime o que é dele; o contador não reimprime.

## Como testar

Pré-requisitos: os mesmos das fases anteriores (container `lancheiro-pg` ligado e `.env` preparado).

1. Na pasta `SistemaLancheiro/`:

   ```bash
   . "$HOME/.cargo/env"
   set -a && . ./.env && set +a
   DATABASE_URL="$MIGRATION_DATABASE_URL" cargo run -- migrate --force
   npm run build
   cargo run
   ```

   Em outros dois terminais: `cargo run -- queue:work` (e-mails e avisos) e `cargo run -- reverb:start` (tempo real).

2. Abra http://localhost:8000.

Passos sugeridos:

1. Entre como `proprietario@lancheriadoze.test` (senha `lancheiro123`) e abra "Impressoras":
   - cadastre "Térmica do caixa" (rede, `192.168.0.30`, 80 mm) e escolha-a para o caixa e a cozinha;
   - em "Documentos", ligue "Ficha" e "Sangria" e salve.
2. Em "Estações da cozinha", crie "Chapa" e "Bebidas" com a impressora; ligue a separação e ponha a categoria de bebidas em "Bebidas".
3. Em "Programa de impressão", gere um código. Num terminal, rode o agente com o código:

   ```bash
   LANCHEIRO_SERVIDOR=http://localhost:8000 LANCHEIRO_CODIGO=<código> LANCHEIRO_SAIDA=/tmp/impressora.bin \
   LANCHEIRO_SEGREDO_LOCAL=teste LANCHEIRO_ORIGEM=http://localhost:8000 \
   cargo run --release --example agente_impressao
   ```

   O agente aparece na lista; o arquivo `/tmp/impressora.bin` recebe o ESC/POS.
4. Saia e entre como `vendedor@lancheriadoze.test`. Abra o caixa, venda um lanche e um refrigerante:
   - saem a comanda da Chapa, a das Bebidas e a ficha.
5. Para ver a falha, pare o agente e rode de novo com `LANCHEIRO_SAIDA=/pasta-que-nao-existe/impressora.bin`; venda outro lanche: o PDV mostra a comanda com "Tentar de novo".
6. Abra "Impressões": reimprima uma comanda impressa; a cópia aparece marcada como reimpressão.

## Revisão independente

Subagente com as três perguntas da cadência, sobre `fase-5..HEAD`, só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | H42 CA3 parcial: cupom fiscal, ficha, retirada e pré-conta ligavam e desligavam, mas nenhum era gerado. H41 CA3 não testava 403 e 404 na edição da impressora. | A venda passou a gerar a ficha quando ligada (RF-18 CA2), com teste ligado e desligado. Retirada, pré-conta e cupom fiscal viraram C-010 no plano, para as fases que criam o canal de retirada (F10), a mesa (F11) e a NFC-e (F13). O teste da H41 CA3 ganhou o PUT com vendedor (403) e com impressora de outra loja (404), sem mudar nada. |
| Há teste enfraquecido, pulado ou que não verifica nada? | H46 CA1 conferia só `created_at IS NOT NULL`, que a coluna `NOT NULL` já garante. | O teste lê a hora do banco antes de reimprimir e exige a hora da cópia entre esse instante e 60 segundos depois. |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Todas as tabelas novas (`documentos_ativos`, `estacoes`, `codigos_de_pareamento`) têm `tenant_id`, RLS forçada e estão no cruzamento. Mas `codigos_de_pareamento.agente_id` tinha chave estrangeira simples. | Migration `000027`: `agentes_impressao` ganhou `UNIQUE (tenant_id, id)` e a chave virou composta. O teste da H44 tenta ligar o código a um agente de outra loja e recebe a violação de chave estrangeira. |

A suíte completa achou mais três problemas:
- **E-mail real nos testes de navegador.** O servidor do e2e lia o `.env` de desenvolvimento, que usava o Resend: o teste da chave Pix tentou mandar dois e-mails de verdade, recusados pelo Resend (ver [E-mail](#e-mail)). Corrigido na causa: e-mail só no log por padrão e travas nos testes.
- **Testes do Painel dependiam da ordem.** Dois testes contavam os passos da Lancheria do Zé, e "Configurar a impressora" virava feito quando o teste da falha de impressão pareava um agente na mesma loja. A causa é estado compartilhado entre testes de navegador (C-011): o teste da falha passou a rodar em loja própria, criada pelo cadastro, e o teste do selo procura o passo pelo nome.
- **Tela Impressoras estourava a largura no celular.** A grade sem coluna definida crescia com o conteúdo mais largo das seções novas (estações e programa de impressão). Agora a coluna única ocupa a largura da tela (`grid-cols-1`).

### Critério de aceite × teste

| CA | Teste |
|---|---|
| H41 CA1 | `tests/impressoras.rs` `impressora_tem_nome_conexao_endereco_e_largura` |
| H41 CA2 | `tests/impressoras.rs` `ponto_usa_uma_impressora_e_o_cupom_fiscal_vai_para_o_caixa` |
| H41 CA3 | `tests/impressoras.rs` `so_proprietario_e_gerente_editam_impressoras`; `impressoras` e `pontos_de_impressao` em `tests/cruzamento_lojas.rs`; captura `impressoras` nos dois temas |
| H42 CA1 e CA2 (parcial) | `tests/documentos_por_ponto.rs` `cada_documento_liga_e_desliga_sozinho` (cinco ligam e desligam; cupom fiscal, retirada e pré-conta recusados com a etapa); `e2e/impressoras.spec.ts` (desativados na tela, com a etapa como descrição) |
| H42 CA3 | `tests/documentos_por_ponto.rs` `so_o_documento_ativo_vai_para_a_fila`, `pagamento_ativo_gera_o_comprovante` e `ficha_ativa_sai_com_a_venda` (retirada, pré-conta e cupom fiscal: C-010) |
| H43 CA1 a CA5 | `tests/estacoes.rs` (4 testes); unidade em `src/vendas.rs` (separação e texto da comanda); `estacoes` no cruzamento |
| H44 CA1 | `tests/pareamento.rs` `codigo_de_uso_unico_vira_token`; `tests/agente_impressao.rs` `agente_troca_o_codigo_pelo_token`; `codigos_de_pareamento` no cruzamento |
| H44 CA2 | `tests/pareamento.rs` `token_revogado_deixa_de_funcionar` |
| H44 CA3 | `tests/agente_impressao.rs` `documento_pelos_dois_caminhos_imprime_uma_vez` |
| H45 CA1 | `tests/falha_de_impressao.rs` `falha_aparece_no_pdv_e_tenta_de_novo`; `e2e/falha-impressao.spec.ts` |
| H45 CA2 | `tests/falha_de_impressao.rs` `documento_falho_so_sai_impresso_ou_descartado_com_autorizacao` |
| H46 CA1 | `tests/reimpressao.rs` `reimpressao_cria_documento_novo_ligado_ao_original`; captura `impressoes` nos dois temas |
| H46 CA2 | `tests/reimpressao.rs` `documento_falho_volta_para_a_fila` |
| H46 CA3 | `tests/reimpressao.rs` `vendedor_so_reimprime_o_proprio_e_contador_e_recusado` |

## E-mail

**De onde veio a chave do Resend.** Você enviou nesta conversa, em 2026-12-08, uma captura da página "Send your first email" do Resend com a chave da sua conta, para testar e-mail em desenvolvimento. A chave está só no `.env`, que não vai para o repositório. Ela é restrita a envio (uma consulta de leitura recebeu 401 `restricted_api_key`) e a conta está em modo de teste: o Resend só entrega ao endereço do dono da conta.

**O que saiu desta máquina para serviço real de e-mail** (contado nos logs guardados e na transcrição da sessão; o leitor da fila não registra envio bem-sucedido, então a contagem do servidor de desenvolvimento vem da tabela de jobs com falha):

| Quando (horário de Brasília) | Origem | Destino | Domínio do destinatário | Resultado |
|---|---|---|---|---|
| 10:03 | comando `email:teste`, SMTP do Hotmail | smtp-mail.outlook.com | hotmail.com | recusado no login (535 5.7.139); nada enviado |
| 10:04 | comando `email:teste`, SMTP do Gmail | smtp.gmail.com | gmail.com | recusado no login (535 5.7.8); nada enviado |
| 10:29 | comando `email:teste`, Resend | api.resend.com | gmail.com | **entregue**: 1 e-mail de teste, assunto "Lancheiro: teste de e-mail" |
| 10:29 | consulta da chave (leitura de domínios) | api.resend.com | — | 401, nenhum e-mail |
| 10:58 | teste de navegador da chave Pix (aviso aos proprietários) | api.resend.com | lancheriadoze.test | 2 envios recusados pelo Resend (403, modo de teste); nada entregue |
| 10:29 até agora | servidor e leitor da fila de desenvolvimento | — | — | nenhum envio: fila e jobs com falha vazios, e todos os usuários do banco de desenvolvimento são de domínio `.test` |

Total: **1 e-mail real entregue**, ao domínio gmail.com, pelo comando de teste. Os testes Rust nunca enviaram: leem o `.env.testing`, com e-mail no log. Os dois envios recusados vieram dos testes de navegador, antes da correção. Nas tentativas SMTP, usuário e senha foram até os servidores da Microsoft e do Google; você já foi avisado para trocar essas senhas.

**O que mudou:**
- Em desenvolvimento, todo e-mail vai para o log. O envio real só liga com `LANCHEIRO_EMAIL_REAL=sim` no `.env`; a linha está lá, comentada. O padrão vale para qualquer mailer (`resend`, `smtp`, `ses`): sem a variável, todos viram log (`src/email.rs`).
- Mesmo com o envio real ligado, destinatário de domínio reservado (`.test`, `.example`, `.invalid`, `.localhost`, `example.com`, `example.net`, `example.org`) não recebe: os usuários de exemplo nunca recebem e-mail real. Para isso, os transportes de Resend e SMTP agora são do projeto.
- O ambiente de testes nunca envia, mesmo com a variável ligada, e exige o `.env.testing`: sem ele, os testes param em vez de ler o `.env`. As credenciais externas são zeradas por cima do arquivo (`src/testing.rs`).
- `tests/servicos_externos.rs` falha se:
  - algum mailer dos testes não for log, mesmo com o `.env` de desenvolvimento pedindo Resend e envio real;
  - houver credencial de e-mail, Pix, fiscal ou WhatsApp no `.env.testing`;
  - os provedores de pagamento e fiscal não forem os falsos;
  - o servidor dos testes de navegador perder as travas: depois de ler o `.env`, ele apaga as credenciais e força o log e os provedores falsos.

## Tempo por história

Medido pelos horários dos commits. Entre a H42 e a H43 houve a correção da tela preta no login e o e-mail real (das 09:20 às 10:31), fora da conta.

| História | Minutos |
|---|---|
| H41 | 7 |
| H42 | 6 |
| H43 | 6 |
| H44 | 5 |
| H45 | 6 |
| H46 | 4 |

São 6 histórias em 34 minutos, perto de 6 minutos por história. Na Fase 5 foram 8.

## Checklist de interface

- [x] Impressoras, estações, documentos e programa de impressão numa tela só, em seções, na retaguarda.
- [x] O código de pareamento aparece uma vez, em destaque, com a validade de 15 minutos; não volta ao recarregar.
- [x] Falha de impressão no topo do PDV, com "Tentar de novo".
- [ ] O descarte autorizado abre uma janela por cima do PDV. O painel lateral de autorização, sem janela, é a C-008 (F7); o descarte passa para ele lá.
- [x] Impressões com o estado em texto (não só cor) e a marca de reimpressão.
- [x] Telas Impressoras e Impressões nos dois temas, em computador e celular; nada passa da borda direita (a tela Impressoras estourava no celular; corrigido).
- [x] Documento que ainda não é gerado aparece desativado, com a etapa em que chega como descrição do campo.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Impressoras | ![](telas/impressoras-claro-computador.png) | ![](telas/impressoras-escuro-celular.png) |
| Impressões | ![](telas/impressoes-claro-computador.png) | ![](telas/impressoes-escuro-celular.png) |

Documentos impressos, com os três ainda não gerados desativados: ![](telas/documentos-impressos-claro-computador.png)

## Problemas conhecidos e replanejamento

- **H42 parcial (C-010).** Cupom fiscal, retirada e pré-conta aparecem desativados até as fases que criam o pedido para retirada (F10), a mesa (F11) e a NFC-e (F13). Regra nova: história com critério de aceite pela metade fica parcial no status, no plano e no painel.
- **Estado compartilhado nos testes de navegador (C-011, melhoria).** Testes antigos dividem a Lancheria do Zé: o Painel conta agente pareado por outro teste, e a captura do PDV depende da chave Pix cadastrada pelo `pix.spec.ts`. Teste novo roda em loja própria (`lojaPropria`); os antigos passam quando o arquivo deles for alterado, e o que restar, na F9.
- **Mesa ou comanda.** O servidor aceita e imprime a mesa ou comanda da venda (H43 CA4), mas o PDV ainda não pede esse campo; ele entra com a mesa, na Fase 11 (D-40).
- **E-mail real (PU-015, parcial).** Desligado por padrão; ver [E-mail](#e-mail). Produção precisa de domínio verificado no Resend.
- **Dependência nova:** `lettre` 0.11.25 (transporte SMTP opcional), instalada com a verificação TLS ligada.
- **Ambiente de desenvolvimento.** O sistema precisa de três processos: `cargo run`, `cargo run -- queue:work` e `cargo run -- reverb:start`. Depois de atualizar, rodar a migration com `MIGRATION_DATABASE_URL`; sem isso a tela fica preta no login.
- **Descarte em janela.** O descarte autorizado abre uma janela por cima do PDV; passa para o painel lateral da C-008 na F7.
- Pendências anteriores seguem como estavam: C-003, C-004, C-005, C-006, C-008 (F7), D-25, PU-016.

## Fechamento

Do commit da H46 (10:52) até a tag, cerca de 60 minutos. Inclui:
- revisão independente e as quatro correções;
- os três ajustes que você pediu antes do fechamento: e-mail só no log com as travas dos testes, H42 parcial com os documentos desativados e testes de navegador novos em loja própria;
- cinco rodadas da suíte completa:
  - a primeira parou na formatação do `Cargo.toml`;
  - a segunda foi interrompida ao achar o e-mail real;
  - a terceira falhou em três testes: a tela Impressoras estourava no celular e dois testes do Painel dependiam da ordem;
  - a quarta falhou no teste da falha de impressão, que conferia a revogação antes de o servidor responder;
  - a quinta passou.

Fase inteira: cerca de 94 minutos de trabalho para 6 histórias, sem contar a correção da tela preta e o e-mail (das 09:20 às 10:31). São perto de 16 minutos por história com o fechamento; na Fase 5 foram 12. O fechamento pesou mais pelos ajustes pedidos e pelas falhas de estado compartilhado nos testes de navegador.

Build de release no fim da fase: 273 s, sem erro nem aviso (recompilou as dependências novas: `lettre` e o transporte do Resend). Ganho de compilação: nenhum novo disponível sem sudo.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado: 199 testes Rust e 56 de navegador passando, com o build do Vite, em 7 min 35 s. Nenhum e-mail saiu: o servidor dos testes de navegador registrou os dois e-mails do teste da chave Pix como "Mail logged".

Linhas da saída, sem o registro de requisições do servidor de teste (`[WebServer]`):

```text

==> cargo fmt --check

==> cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.93s
     Running unittests src/lib.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/a2800f26d9bc562b/out/app-a2800f26d9bc562b)

running 35 tests
test caixa::tests::pix_pela_chave_so_e_exigido_de_caixa_que_teve_pix ... ok
test caixa::tests::registrado_em_dinheiro_soma_inicial_suprimento_e_recebido_e_tira_sangria ... ok
test caixa::tests::diferenca_por_forma_e_conferencia_incompleta ... ok
test catalogo::tests::adicional_pago_soma_e_gratis_nao_muda ... ok
test caixa::tests::sangria_e_suprimento_exigem_valor_positivo_e_motivo ... ok
test catalogo::tests::escolha_obrigatoria_faltando_impede_confirmar ... ok
test catalogo::tests::grupo_valido_nao_impede_publicar ... ok
test catalogo::tests::menos_opcoes_que_o_minimo_impede_publicar ... ok
test catalogo::tests::minimo_maior_que_o_maximo_impede_publicar ... ok
test catalogo::tests::preco_do_combo_vale_para_o_conjunto_e_soma_adicionais ... ok
test email::tests::usuarios_de_exemplo_nunca_recebem ... ok
test impressao::tests::cupom_fiscal_e_documentos_do_caixa_vao_para_o_caixa ... ok
test pagamentos::tests::cartao_exige_tipo_e_bandeira ... ok
test impressao::escpos::tests::inicia_escreve_sem_acento_e_corta ... ok
test impressao::escpos::tests::linha_qr_vira_qr_code_da_impressora ... ok
test email::tests::sem_a_variavel_tudo_vai_para_o_log ... ok
test pagamentos::tests::misto_que_soma_o_total_quita ... ok
test pagamentos::tests::dinheiro_acima_da_parte_vira_troco ... ok
test pagamentos::tests::menos_que_o_total_deixa_pendente_e_mais_nao_fecha ... ok
test pix::tests::crc_do_exemplo_do_banco_central ... ok
test pix::tests::cpf_e_cnpj_conferem_o_digito_verificador ... ok
test pagamentos::tests::pix_pela_chave_entra_no_total_sem_troco ... ok
test pagamentos::tests::parte_sem_valor_ou_forma_desconhecida_nao_vale ... ok
test pix::tests::email_telefone_e_aleatoria ... ok
test pix::tests::decodificador_recusa_crc_errado_ou_codigo_cortado ... ok
test segundo_fator::tests::segue_a_rfc_6238 ... ok
test pix::tests::mascara_deixa_so_as_pontas ... ok
test vendas::tests::comanda_da_estacao_traz_estacao_pedido_mesa_e_observacao ... ok
test vendas::tests::comanda_mostra_quantidade_inclui_opcoes_e_observacao ... ok
test vendas::tests::obrigatoria_faltando_rejeita ... ok
test vendas::tests::preco_ou_total_diferente_do_catalogo_rejeita ... ok
test vendas::tests::indisponivel_opcao_de_outro_produto_ou_produto_fora_da_versao_rejeitam ... ok
test vendas::tests::separa_os_itens_pela_estacao_da_categoria ... ok
test vendas::tests::venda_que_confere_volta_com_opcoes_e_preco_congelados ... ok
test pix::tests::vetores_compartilhados_com_o_navegador ... ok

test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/3c0f6b381516929e/out/sistema_lancheiro-3c0f6b381516929e)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/acesso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/bf8ec931e7923980/out/acesso-bf8ec931e7923980)

running 8 tests
test senha_fica_com_hash_e_senha_errada_nao_entra ... ok
test atras_do_balanceador_o_bloqueio_vale_so_para_quem_errou ... ok
test cinco_falhas_bloqueiam_a_proxima_tentativa ... ok
test sessao_expira_por_inatividade_e_uso_renova ... ok
test loja_sem_vinculo_responde_404_e_rota_sem_login_vai_para_o_login ... ok
test logout_encerra_a_sessao_no_servidor ... ok
test usuario_com_duas_lojas_troca_a_loja_ativa ... ok
test pdv_abre_para_quem_vende_e_nao_para_o_contador ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s

     Running tests/adaptadores.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/dd1e9d8b4331b0bd/out/adaptadores-dd1e9d8b4331b0bd)

running 7 tests
test assinatura_do_falso_cobre_os_bytes_do_corpo ... ok
test provedor_de_pagamento_falso_cumpre_o_contrato ... ok
test provedor_fiscal_falso_cumpre_o_contrato ... ok
test adaptadores_nao_usam_rede_nem_leem_credencial ... ok
test provedores_falsos_sao_deterministicos ... ok
test provedor_real_ainda_nao_e_aceito ... ok
test provedor_padrao_e_o_falso ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s

     Running tests/agente_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/5c3249e2f7eeb14c/out/agente_impressao-5c3249e2f7eeb14c)

running 5 tests
test origem_invalida_impede_a_partida_do_caminho_local ... ok
test caminho_local_exige_o_segredo_e_imprime ... ok
test agente_troca_o_codigo_pelo_token ... ok
test documento_pelos_dois_caminhos_imprime_uma_vez ... ok
test sincronizar_imprime_a_fila_do_servidor_e_informa_os_resultados ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

     Running tests/autorizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b2dee4def14597fb/out/autorizacao-b2dee4def14597fb)

running 3 tests
test gerente_ou_proprietario_autoriza_e_fica_na_auditoria ... ok
test autorizador_inadequado_e_recusado_sem_auditoria ... ok
test tentativas_de_senha_tem_limite ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s

     Running tests/cadastro.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/f6d5f486e4ec6a4c/out/cadastro-f6d5f486e4ec6a4c)

running 6 tests
test plataforma_nao_insere_perfil_em_loja_que_nao_esta_criando ... ok
test loja_nova_nao_enxerga_dados_de_outra_loja ... ok
test cadastro_cria_usuario_loja_perfis_e_vinculo_de_proprietario ... ok
test erro_no_cadastro_nao_deixa_nada_pela_metade ... ok
test cada_modelo_aplica_a_configuracao_inicial ... ok
test cadastro_tem_limite_por_ip ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s

     Running tests/caixa_atribuido.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/ec8ed3ef529dfec5/out/caixa_atribuido-ec8ed3ef529dfec5)

running 2 tests
test contador_nao_opera_caixa ... ok
test vendedor_so_opera_o_caixa_que_abriu ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.44s

     Running tests/caixas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/e4dc5f013eb2a1fa/out/caixas-e4dc5f013eb2a1fa)

running 3 tests
test abertura_so_pela_rota_do_servidor ... ok
test abrir_caixa_registra_usuario_aparelho_hora_e_valor ... ok
test caixa_aberto_no_aparelho_recusa_segunda_abertura ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s

     Running tests/categorias.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/9ee3636aae32b8e2/out/categorias-9ee3636aae32b8e2)

running 3 tests
test categoria_de_outra_loja_nao_e_tocada ... ok
test vendedor_e_contador_so_veem ... ok
test proprietario_e_gerente_criam_editam_e_ordenam ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.92s

     Running tests/chave_pix.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/1c288d1638aa00e2/out/chave_pix-1c288d1638aa00e2)

running 5 tests
test senha_errada_nao_salva_nada ... ok
test modo_escolhido_na_mesma_tela ... ok
test alteracao_vai_mascarada_para_a_auditoria_e_avisa_os_proprietarios ... ok
test chave_invalida_para_o_tipo_volta_com_erro_no_campo ... ok
test outros_perfis_veem_mascarada_e_nao_alteram ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.89s

     Running tests/combos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/60cb291e79008cc3/out/combos-60cb291e79008cc3)

running 3 tests
test combo_de_exemplo_confere_escolha_e_preco ... ok
test combo_tem_itens_fixos_escolhas_e_preco_proprio ... ok
test combo_so_aceita_produtos_comuns_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s

     Running tests/configuracoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/96fe8ebf774a9fdf/out/configuracoes-96fe8ebf774a9fdf)

running 4 tests
test loja_sem_configuracao_responde_404 ... ok
test reaplicar_modelo_nao_duplica_nada ... ok
test proprietario_altera_nome_telefone_e_modulos ... ok
test so_o_proprietario_mexe_na_configuracao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s

     Running tests/contador.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/1788bae6d1ea329f/out/contador-1788bae6d1ea329f)

running 1 test
test contador_atende_varias_lojas_com_o_mesmo_login ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s

     Running tests/convites.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/15e6748223d0976c/out/convites-15e6748223d0976c)

running 4 tests
test proprietario_convida_e_o_email_vai_pela_fila ... ok
test aceite_cria_conta_nova_ou_vincula_a_existente ... ok
test token_invalido_vencido_ou_usado_e_recusado ... ok
test gerente_so_convida_vendedor_e_vendedor_e_contador_nao_convidam ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s

     Running tests/cozinha.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/c2f1285d22b67211/out/cozinha-c2f1285d22b67211)

running 3 tests
test venda_aceita_gera_comanda_e_aviso_no_canal_da_loja ... ok
test outra_loja_nao_ve_nem_mexe_na_cozinha ... ok
test fila_da_cozinha_do_mais_antigo_e_pronto_tira_da_fila ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s

     Running tests/cruzamento_lojas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/e294f7c86bc6d838/out/cruzamento_lojas-e294f7c86bc6d838)

running 3 tests
test toda_tabela_com_tenant_esta_no_teste_de_cruzamento ... ok
test model_e_query_builder_da_loja_a_nao_alcancam_a_loja_b ... ok
test sql_direto_da_loja_a_nao_le_nem_altera_nem_apaga_a_loja_b ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.21s

     Running tests/demonstracao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/059a3dd5d287f7d9/out/demonstracao-059a3dd5d287f7d9)

running 3 tests
test seeder_de_demonstracao_recusa_producao ... ok
test seeder_roda_duas_vezes_sem_duplicar ... ok
test seeder_cria_duas_lojas_com_um_usuario_por_perfil ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.62s

     Running tests/documentos_por_ponto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/b1eb705d360a945a/out/documentos_por_ponto-b1eb705d360a945a)

running 4 tests
test ficha_ativa_sai_com_a_venda ... ok
test pagamento_ativo_gera_o_comprovante ... ok
test so_o_documento_ativo_vai_para_a_fila ... ok
test cada_documento_liga_e_desliga_sozinho ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s

     Running tests/estacoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d50eeef0f7bf0657/out/estacoes-d50eeef0f7bf0657)

running 4 tests
test regras_das_estacoes ... ok
test separacao_desligada_sai_comanda_unica ... ok
test estacao_sem_impressora_segura_a_comanda ... ok
test cada_estacao_recebe_so_os_seus_itens ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s

     Running tests/falha_de_impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d058abde7ebb186a/out/falha_de_impressao-d058abde7ebb186a)

running 2 tests
test falha_aparece_no_pdv_e_tenta_de_novo ... ok
test documento_falho_so_sai_impresso_ou_descartado_com_autorizacao ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s

     Running tests/fechamento_do_caixa.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/28050da6bfd3d3f0/out/fechamento_do_caixa-28050da6bfd3d3f0)

running 3 tests
test fechamento_mostra_o_valor_registrado_por_forma ... ok
test diferenca_fica_registrada_por_forma ... ok
test conferencia_incompleta_ou_fila_cheia_impedem_fechar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s

     Running tests/grupos_de_opcoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/3344ab8c30e7613e/out/grupos_de_opcoes-3344ab8c30e7613e)

running 3 tests
test so_quem_edita_produtos_e_so_na_propria_loja ... ok
test grupo_obrigatorio_e_opcional_com_opcoes_pagas_e_gratis ... ok
test grupo_invalido_impede_publicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s

     Running tests/impressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2eb555cd66ea9684/out/impressao-2eb555cd66ea9684)

running 11 tests
test falha_ao_registrar_o_impresso_nao_imprime_de_novo ... ok
test falha_no_caminho_local_fica_na_fila_do_agente ... ok
test arquivo_corrompido_nao_trava_a_fila_local ... ok
test mesmo_documento_nao_imprime_duas_vezes ... ok
test documento_nasce_pendente_na_fila_da_loja ... ok
test token_invalido_nao_acessa_a_fila ... ok
test mesmo_uuid_de_documento_em_outra_loja_nao_colide ... ok
test agente_nao_informa_resultado_de_documento_de_outra_loja ... ok
test agente_busca_so_a_fila_da_propria_loja ... ok
test impressao_simulada_grava_escpos_e_marca_impresso ... ok
test falha_mantem_na_fila_e_conta_tentativas ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/impressoras.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/e90d58e2c84cfa6b/out/impressoras-e90d58e2c84cfa6b)

running 3 tests
test impressora_tem_nome_conexao_endereco_e_largura ... ok
test ponto_usa_uma_impressora_e_o_cupom_fiscal_vai_para_o_caixa ... ok
test so_proprietario_e_gerente_editam_impressoras ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s

     Running tests/interface.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/84e7e062e9a35cb2/out/interface-84e7e062e9a35cb2)

running 3 tests
test o_app_css_tem_as_cores_do_design_e_desliga_a_paleta_padrao ... ok
test a_deteccao_de_cor_reconhece_os_formatos ... ok
test so_o_app_css_define_cor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/isolamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/fba9e59960a1966a/out/isolamento-fba9e59960a1966a)

running 5 tests
test o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios ... ok
test consulta_de_loja_sem_loja_ativa_falha ... ok
test os_papeis_da_aplicacao_sao_separados_do_dono_das_tabelas ... ok
test toda_tabela_com_tenant_tem_rls_forcada ... ok
test a_plataforma_le_vinculos_e_nao_le_outras_tabelas_de_loja ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s

     Running tests/lojas_novas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d27d65567db2faae/out/lojas_novas-d27d65567db2faae)

running 2 tests
test loja_nova_exige_nome_modelo_e_conta ... ok
test quem_tem_conta_cria_outra_loja_e_vira_proprietario ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.45s

     Running tests/movimentos_do_caixa.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/de97a0e9ae000ea0/out/movimentos_do_caixa-de97a0e9ae000ea0)

running 4 tests
test perfil_que_so_vende_nao_movimenta_caixa ... ok
test movimento_pela_fila_nao_duplica ... ok
test caixa_fechado_recusa_movimento ... ok
test sangria_e_suprimento_exigem_valor_e_motivo_e_registram_usuario ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s

     Running tests/pagamentos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/92ddc408b68922f6/out/pagamentos-92ddc408b68922f6)

running 4 tests
test cartao_manual_e_troco_ficam_registrados ... ok
test caixa_fechado_rejeita_recebimento ... ok
test misto_que_soma_o_total_fecha_e_diferente_nao ... ok
test pagamento_parcial_deixa_a_venda_pendente_ate_completar ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s

     Running tests/painel.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/094f20c896018aac/out/painel-094f20c896018aac)

running 1 test
test painel_traz_o_nome_da_loja_e_a_loja_vazia ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.69s

     Running tests/pareamento.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/228ad9f5e671ce05/out/pareamento-228ad9f5e671ce05)

running 2 tests
test codigo_de_uso_unico_vira_token ... ok
test token_revogado_deixa_de_funcionar ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s

     Running tests/perfis.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/81b6de1591d8a616/out/perfis-81b6de1591d8a616)

running 3 tests
test modulo_desligado_impede_criar_perfil ... ok
test proprietario_cria_perfil_com_permissoes_e_limite ... ok
test perfil_personalizado_so_faz_o_que_permite ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s

     Running tests/permissoes.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/bc6dfa4e69673a10/out/permissoes-bc6dfa4e69673a10)

running 4 tests
test cada_perfil_padrao_segue_a_matriz ... ok
test loja_nova_tem_os_quatro_perfis_com_a_matriz ... ok
test permissoes_chegam_a_pagina_e_a_rota_confere_mesmo_assim ... ok
test cada_rota_de_loja_responde_403_a_quem_nao_tem_permissao ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.67s

     Running tests/pix_impresso.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/d6f89741791f0e40/out/pix_impresso-d6f89741791f0e40)

running 2 tests
test quem_nao_vende_nao_imprime_pix ... ok
test pix_vai_para_a_fila_de_impressao_com_qr_code ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s

     Running tests/pix_pela_chave.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/3c21ea4ad51abd7b/out/pix_pela_chave-3c21ea4ad51abd7b)

running 3 tests
test pix_confirmado_na_hora_vai_para_a_auditoria_e_quita ... ok
test fechamento_confere_o_pix_pela_chave_como_forma_propria ... ok
test pix_nao_confirmado_fica_pendente_e_confirma_pela_fila_sem_duplicar ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.22s

     Running tests/produtos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/47ba19c2dae526e6/out/produtos-47ba19c2dae526e6)

running 4 tests
test categoria_com_produto_nao_e_excluida ... ok
test produto_fica_indisponivel_e_volta ... ok
test categoria_ou_produto_de_outra_loja_e_recusado ... ok
test produto_exige_categoria_nome_e_preco ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s

     Running tests/projeto.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/99902398ebe13316/out/projeto-99902398ebe13316)

running 5 tests
test a_versao_do_framework_fica_fixada ... ok
test a_suite_roda_todas_as_etapas_e_para_no_primeiro_erro ... ok
test o_lockfile_registra_a_versao_fixada ... ok
test o_env_fica_fora_do_git_e_o_exemplo_nao_tem_segredo ... ok
test a_rota_de_saude_responde ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests/reimpressao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/8bc681579f3e5ee3/out/reimpressao-8bc681579f3e5ee3)

running 3 tests
test reimpressao_cria_documento_novo_ligado_ao_original ... ok
test documento_falho_volta_para_a_fila ... ok
test vendedor_so_reimprime_o_proprio_e_contador_e_recusado ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s

     Running tests/segundo_fator.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/70d5097608bac58f/out/segundo_fator-70d5097608bac58f)

running 4 tests
test proprietario_ativa_com_um_codigo_valido ... ok
test login_pede_o_codigo_e_recusa_o_errado ... ok
test codigo_novo_abre_a_sessao ... ok
test outros_perfis_entram_sem_codigo ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s

     Running tests/servicos_externos.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/23dcaf234a9a2d4f/out/servicos_externos-23dcaf234a9a2d4f)

running 4 tests
test servidor_dos_testes_de_navegador_sem_servico_externo ... ok
test env_de_testes_sem_credencial_externa ... ok
test testes_nao_usam_servico_externo_real ... ok
test envio_real_pedido_continua_no_log ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

     Running tests/sincronizacao.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/9959e37114f1ca47/out/sincronizacao-9959e37114f1ca47)

running 5 tests
test lote_sem_sessao_ou_de_outra_loja_e_recusado ... ok
test lote_responde_o_estado_de_cada_evento_e_guarda_os_rejeitados ... ok
test lote_invalido_e_recusado_com_o_campo ... ok
test evento_repetido_devolve_o_resultado_anterior_sem_novo_efeito ... ok
test mesmo_uuid_em_outra_loja_nao_colide ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s

     Running tests/sync_catalogo.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/1bd6180181131dac/out/sync_catalogo-1bd6180181131dac)

running 3 tests
test catalogo_nao_traz_itens_de_outra_loja ... ok
test catalogo_completo_so_quando_ha_versao_mais_nova ... ok
test toda_alteracao_de_catalogo_aumenta_a_versao ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s

     Running tests/tempo_real.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/2cc16793c885a7d2/out/tempo_real-2cc16793c885a7d2)

running 3 tests
test o_frontend_usa_uma_camada_unica_de_tempo_real ... ok
test pedido_confirmado_vai_so_para_a_cozinha_da_loja ... ok
test so_quem_tem_vinculo_assina_a_cozinha_da_loja ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s

     Running tests/usuarios.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/7400ea2b13c3553b/out/usuarios-7400ea2b13c3553b)

running 3 tests
test proprietario_muda_perfil_e_desativa_vinculo ... ok
test ultimo_proprietario_nao_sai ... ok
test gerente_so_edita_vendedor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.13s

     Running tests/vendas.rs (/home/higor-freitas/.cargo/build/laravel-rust/debug/build/sistema-lancheiro/31bad21a45e1a875/out/vendas-31bad21a45e1a875)

running 4 tests
test venda_nao_usa_catalogo_de_outra_loja ... ok
test adicional_pago_dentro_do_combo_soma_ao_preco_do_conjunto ... ok
test venda_aceita_e_gravada_com_preco_congelado_e_reenvio_nao_duplica ... ok
test venda_invalida_fica_rejeitada_e_a_conferencia_usa_a_versao_informada ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s

   Doc-tests app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


==> verificação de tipos do frontend

> types:check
> tsc --noEmit


==> lint e formatação do frontend

> check
> vp check

pass: All 68 files are correctly formatted (718ms, 12 threads)
pass: Found no warnings, lint errors, or type errors in 61 files (847ms, 12 threads)

==> build do Vite

> build
> vp build

transforming...
✓ 3329 modules transformed.
rendering chunks...
computing gzip size...
public/build/manifest.webmanifest                                    0.37 kB
public/build/manifest.json                                          12.52 kB │ gzip:   1.48 kB
public/build/assets/archivo-vietnamese-wdth-normal-rJmnGBSt.woff2   34.46 kB
public/build/assets/archivo-latin-ext-wdth-normal-7khWdh9v.woff2    86.24 kB
public/build/assets/archivo-latin-wdth-normal-DY7AcnAa.woff2        90.10 kB
public/build/assets/app-BORsmvVz.css                                36.05 kB │ gzip:   8.09 kB
public/build/assets/css-variables-conversion-C0fFPhqH.js             0.50 kB │ gzip:   0.36 kB
public/build/assets/rolldown-runtime-XKyaHtl9.js                     0.72 kB │ gzip:   0.42 kB
public/build/assets/Create-CT_IgJHT.js                               1.25 kB │ gzip:   0.67 kB
public/build/assets/Codigo-Bt4QkgSs.js                               1.31 kB │ gzip:   0.73 kB
public/build/assets/Error-B2HlEPZu.js                                1.63 kB │ gzip:   0.92 kB
public/build/assets/Index-CBhHSjQL.js                                1.75 kB │ gzip:   0.84 kB
public/build/assets/Escolher-Vqk2xCai.js                             1.75 kB │ gzip:   0.86 kB
public/build/assets/Login-D1eFPhlT.js                                1.86 kB │ gzip:   0.95 kB
public/build/assets/Aceitar-DfPaFhJj.js                              1.93 kB │ gzip:   0.91 kB
public/build/assets/Edit-DhbG9Gxl.js                                 1.97 kB │ gzip:   0.93 kB
public/build/assets/Operacao-BUTlWLeJ.js                             2.32 kB │ gzip:   1.11 kB
public/build/assets/Index-DdzTnFl1.js                                2.49 kB │ gzip:   1.16 kB
public/build/assets/Retaguarda-1cutCb2b.js                           2.70 kB │ gzip:   1.24 kB
public/build/assets/measure-Doqrs3Kc.js                              2.85 kB │ gzip:   1.28 kB
public/build/assets/Create-BJ1RK1UM.js                               2.98 kB │ gzip:   1.33 kB
public/build/assets/Index-6KCQTn56.js                                3.58 kB │ gzip:   1.52 kB
public/build/assets/Index-BMKyxTYj.js                                3.86 kB │ gzip:   1.62 kB
public/build/assets/Edit-Nd6aW3fE.js                                 4.30 kB │ gzip:   1.96 kB
public/build/assets/Index-C4FeAGu_.js                                4.60 kB │ gzip:   1.62 kB
public/build/assets/Edit-WSaAhPn3.js                                 4.65 kB │ gzip:   1.77 kB
public/build/assets/Index-BW7OEEDf.js                                5.01 kB │ gzip:   1.92 kB
public/build/assets/Index-B5vj4MQZ.js                                6.39 kB │ gzip:   2.33 kB
public/build/assets/Index--RJ1Ult5.js                                9.34 kB │ gzip:   3.21 kB
public/build/assets/Edit-B5nQgvRR.js                                10.01 kB │ gzip:   3.24 kB
public/build/assets/is-svg-element-CErWHKA0.js                      11.54 kB │ gzip:   4.15 kB
public/build/assets/Index-DYk6C7hD.js                               13.89 kB │ gzip:   3.67 kB
public/build/assets/drag-measure-D9EoaECY.js                        14.76 kB │ gzip:   5.18 kB
public/build/assets/layout-fetched-CKCzwR88.js                      36.67 kB │ gzip:  11.68 kB
public/build/assets/Index-Dpj0fRaw.js                               37.30 kB │ gzip:  12.55 kB
public/build/assets/measure-viewport-box-DXXwrcIl.js                47.45 kB │ gzip:  18.97 kB
public/build/assets/moldura-CqDP2ytu.js                            105.52 kB │ gzip:  36.22 kB
public/build/assets/app-CCTZ2H5v.js                                171.52 kB │ gzip:  52.08 kB
public/build/assets/ui-CnBahUHz.js                                 372.68 kB │ gzip: 118.03 kB

✓ built in 1.35s

PWA v2.0.0
mode      generateSW
precache  40 entries (1126.38 KiB)
files generated
  public/sw.js

==> testes de navegador (Playwright)

Running 56 tests using 1 worker

  ✓   1 e2e/acesso.spec.ts:5:1 › senha errada mostra o erro no campo e não entra (2.5s)
  ✓   2 e2e/acesso.spec.ts:16:1 › o contador entra, escolhe a loja, troca de loja e sai (6.8s)
  ✓   3 e2e/acesso.spec.ts:40:1 › o contador não vê o PDV no menu e o endereço responde sem permissão (3.4s)
  ✓   4 e2e/atualizacao-versao.spec.ts:32:1 › com venda pendente a versão nova espera; com a fila vazia ela entra (8.4s)
  ✓   5 e2e/cadastro.spec.ts:3:1 › o proprietário cria a loja pelo cadastro e cai no painel dela (4.7s)
  ✓   6 e2e/cadastro.spec.ts:35:1 › quem já tem conta cria outra loja pela escolha de lojas (C-007) (3.8s)
  ✓   7 e2e/caixa.spec.ts:7:1 › H36: abre o caixa deste aparelho com o valor inicial; sem internet não abre (3.6s)
  ✓   8 e2e/caixa.spec.ts:30:1 › H37: sangria sem internet fica no aparelho e sobe quando a conexão volta; suprimento exige motivo (4.7s)
  ✓   9 e2e/caixa.spec.ts:62:1 › H38: recebe pelo teclado em cartão e dinheiro, mostra o troco; sem caixa aberto não recebe (8.6s)
  ✓  10 e2e/caixa.spec.ts:130:1 › H39: fecha o caixa com o conferido por forma e a diferença; com fila no aparelho não fecha (5.3s)
  ✓  11 e2e/catalogo.spec.ts:7:1 › H27: o dono cadastra produto com preço em reais e o deixa indisponível (7.3s)
  ✓  12 e2e/catalogo.spec.ts:40:1 › H26: o vendedor vê as categorias e os produtos sem formulário de edição (3.0s)
  ✓  13 e2e/catalogo.spec.ts:55:1 › H28: o dono monta grupos com opção obrigatória e adicional pago (7.2s)
  ✓  14 e2e/catalogo.spec.ts:89:1 › H29: o dono monta um combo com item fixo e escolha de bebida e o deixa disponível (6.4s)
  ✓  15 e2e/configuracoes.spec.ts:7:1 › o proprietário altera telefone e módulos e reaplica o modelo da loja (7.2s)
  ✓  16 e2e/configuracoes.spec.ts:52:1 › o primeiro campo com erro recebe o foco (3.4s)
  ✓  17 e2e/configuracoes.spec.ts:61:1 › quem não é proprietário não vê Configurações no menu (2.3s)
  ✓  18 e2e/falha-impressao.spec.ts:14:1 › a falha de impressão avisa no PDV e volta para a fila com "Tentar de novo" (15.1s)
  ✓  19 e2e/impressoras.spec.ts:8:1 › documentos ainda não gerados aparecem desativados com a etapa em que chegam (8.6s)
  ✓  20 e2e/interface.spec.ts:6:5 › base visual › a fonte Archivo vem do próprio servidor, sem nenhum endereço externo (718ms)
  ✓  21 e2e/interface.spec.ts:26:5 › base visual › o PDV mostra o trilho com o menu, loja, conexão, vendas a sincronizar e operador, nesta ordem (2.4s)
  ✓  22 e2e/interface.spec.ts:49:5 › base visual › a retaguarda tem barra superior, menu lateral com a página atual marcada e cabeçalho (3.5s)
  ✓  23 e2e/interface.spec.ts:70:5 › base visual › o menu lateral recolhe até os ícones e a escolha fica guardada para a pessoa (9.0s)
  ✓  24 e2e/interface.spec.ts:94:5 › base visual › o PDV é modo de operação: sem barra e sem menu lateral; o trilho abre a mesma navegação (4.0s)
  ✓  25 e2e/interface.spec.ts:123:5 › base visual › no celular o menu vira gaveta: abre por cima, fecha com Esc e leva às páginas (5.8s)
  ✓  26 e2e/interface.spec.ts:151:5 › base visual › os componentes base aparecem no PDV com um só botão principal (2.2s)
  ✓  27 e2e/interface.spec.ts:185:5 › base visual › selo e aviso aparecem no Painel com o estado em texto e a cor do tom (3.9s)
  ✓  28 e2e/interface.spec.ts:207:5 › base visual › a página de erro explica em português e oferece o caminho de volta (533ms)
  ✓  29 e2e/interface.spec.ts:218:1 › quem usa teclado pula direto para o conteúdo (3.4s)
  ✓  30 e2e/painel.spec.ts:21:1 › CA1: o painel mostra "Instalar o Lancheiro" quando o navegador oferece e esconde depois de instalado (2.4s)
  ✓  31 e2e/painel.spec.ts:40:1 › CA2: a loja sem produtos vê o nome da loja e o próximo passo (2.5s)
  ✓  32 e2e/pdv-offline.spec.ts:8:1 › o build gera manifesto, ícone e /sw.js com escopo / (1.3s)
  ✓  33 e2e/pdv-offline.spec.ts:28:1 › depois do primeiro acesso, o PDV recarrega com o servidor desligado e o resto não (6.1s)
  ✓  34 e2e/pdv.spec.ts:7:1 › H31: busca e categorias filtram o catálogo guardado no aparelho; produto simples entra na comanda e indisponível fica desativado (4.4s)
  ✓  35 e2e/pdv.spec.ts:56:1 › H32: opções obrigatórias travam o Adicionar; adicionais, observação e combo aparecem na comanda (4.5s)
  ✓  36 e2e/pdv.spec.ts:135:1 › H33: confirmar grava a venda no aparelho com UUID e número do aparelho, e ela sobe quando há internet (6.0s)
  ✓  37 e2e/pdv.spec.ts:177:1 › H34: a cozinha, no tema escuro, mostra os pedidos do mais antigo para o mais novo e "Pronto" tira da fila (9.9s)
  ✓  38 e2e/pdv.spec.ts:239:1 › H35 CA1: produto que fica indisponível depois de carregado não entra, e o pedido aberto continua (8.3s)
H35 CA2: venda simples 308 ms, venda típica 521 ms
  ✓  39 e2e/pdv.spec.ts:283:1 › H35 CA2: venda simples em menos de 10 s e venda típica em menos de 20 s (5.7s)
  ✓  40 e2e/pix.spec.ts:20:1 › o proprietário cadastra a chave Pix com a senha de novo (9.7s)
  ✓  41 e2e/pix.spec.ts:57:1 › H101: os vetores do Pix dão o mesmo código no TypeScript e no Rust, também dentro do navegador (638ms)
  ✓  42 e2e/pix.spec.ts:110:1 › H101: Pix sem chave fica desativado; com chave, o QR Code aparece sem internet e lê o código do Rust (9.8s)
  ✓  43 e2e/pix.spec.ts:173:1 › H102: Pix pela chave confirmado na hora ou depois no Caixa, destacado e conferido no fechamento (4.7s)
  ✓  44 e2e/projeto.spec.ts:3:1 › a aplicação abre no navegador sem erro de script (699ms)
  ✓  45 e2e/sincronizacao.spec.ts:26:1 › o PDV envia a fila local e guarda o estado que o servidor devolve, mesmo no reenvio (13.7s)
  ✓  46 e2e/sincronizacao.spec.ts:51:1 › evento de outra loja ou de outra pessoa fica guardado no aparelho: não conta nem sobe nesta sessão (7.7s)
  ✓  47 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no computador (23.1s)
  ✓  48 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema claro, no celular (25.3s)
  ✓  49 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no computador (22.4s)
  ✓  50 e2e/telas.spec.ts:20:9 › login, Painel e PDV no tema escuro, no celular (26.0s)
  ✓  51 e2e/telas.spec.ts:177:1 › todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas (1.1s)
  ✓  52 e2e/telas.spec.ts:187:1 › o tema escolhido fica guardado por pessoa e vale antes de o JavaScript carregar (12.4s)
  ✓  53 e2e/telas.spec.ts:258:1 › sem preferência de movimento, menu, gaveta e menus suspensos se deslocam (5.3s)
  ✓  54 e2e/telas.spec.ts:268:1 › com menos movimento, nada se desloca, escala ou muda de largura: só esmaece ou troca de cor (5.6s)
  ✓  55 e2e/telas.spec.ts:281:1 › sair com venda a sincronizar pede confirmação, com o foco no botão seguro (8.8s)
  ✓  56 e2e/telas.spec.ts:304:1 › o Painel mostra esqueleto enquanto carrega os avisos e os primeiros passos com progresso (2.7s)

  56 passed (6.6m)

Suíte completa passou.
saida=0
```

