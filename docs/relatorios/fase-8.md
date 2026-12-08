# Relatório da Fase 8 — Estoque, fornecedores, compras e ficha técnica

Data: 2026-12-08. Histórias: H52 a H58. Tag: `fase-8`.

## O que ficou pronto

- Insumos e ficha técnica (H52):
  - tela Insumos com nome, unidade (un, kg, l), custo médio, saldo e estoque mínimo;
  - saldo e custo médio nascem zerados e só mudam por movimento: compra, venda, perda, ajuste ou inventário (D-46);
  - ficha técnica no produto e em cada opção: insumo e quantidade, salva como lista;
  - Proprietário e Gerente cadastram; o contador consulta; o vendedor não acessa.
- Fornecedores (H53):
  - nome, CPF ou CNPJ opcional (com dígito conferido) e contato;
  - Proprietário e Gerente cadastram; vendedor e contador não acessam (D-47).
- Compras (H54):
  - a compra liga itens (insumo, quantidade e custo unitário) a um fornecedor;
  - salvar confirma a entrada: o saldo sobe e o custo médio ponderado é recalculado;
  - quantidade ou custo zerado impede confirmar; o banco também recusa (D-48).
- Baixa por ficha técnica (H55):
  - a venda aceita baixa os insumos do produto, de cada adicional e, no combo, dos produtos que o compõem;
  - cancelamento e devolução devolvem a baixa dos itens afetados, pelo que a venda baixou, não pela ficha de agora;
  - estorno e reabertura não devolvem: o lanche já saiu (D-49);
  - a venda sem estoque é aceita, o saldo fica negativo e a tela Insumos avisa "Estoque insuficiente".
- Perdas e ajustes (H56):
  - página do insumo com o histórico de movimentos;
  - perda com motivo, quantidade e usuário, sem passar do saldo;
  - ajuste com saldo anterior, saldo novo, motivo e usuário (D-50).
- Inventário (H57):
  - tela Inventário: abre com todos os insumos; a contagem pode ser salva aos poucos;
  - ao concluir, grava a diferença por item e ajusta o saldo dos insumos contados;
  - um inventário aberto por loja, garantido pelo banco (D-51).
- Mínimo e insuficiente (H58):
  - aviso "Abaixo do mínimo" na tela Insumos e contagem no Painel de quem vê o estoque;
  - a loja escolhe "Avisar" ou "Bloquear" para venda sem estoque; só o Proprietário muda;
  - o PDV confere o estoque antes de receber, quando tem internet; a venda que chega pela fila nunca é bloqueada (arquitetura 8.6, D-52).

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

   Em outros dois terminais: `cargo run -- queue:work` e `cargo run -- reverb:start`.

2. Abra http://localhost:8000.

Passos sugeridos:

1. Entre como `proprietario@lancheriadoze.test` (senha `lancheiro123`):
   - em "Insumos", cadastre "Pão" (un, mínimo 10) e "Carne" (kg, mínimo 2);
   - em "Produtos", abra o X-Salada e monte a ficha: 1 pão e 0,150 kg de carne.
2. Em "Fornecedores", cadastre um fornecedor. Em "Compras", registre 20 pães e 5 kg de carne com custo:
   - o saldo e o custo médio aparecem em "Insumos".
3. Abra o caixa e venda dois X-Salada no PDV. Em "Insumos", o saldo cai 2 pães e 0,300 kg de carne.
4. Em "Vendas", devolva um X-Salada: o saldo volta uma unidade.
5. Abra o insumo "Pão": registre uma perda e um ajuste, e veja os dois no histórico.
6. Em "Inventário", abra um, conte os insumos e conclua: a diferença aparece por item, e os saldos mudam.
7. Em "Insumos", escolha "Bloquear" em "Venda sem estoque". No PDV, um pedido maior que o saldo não passa do pagamento.

## Revisão independente

Subagente com as três perguntas da cadência, sobre `fase-7..HEAD`, só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Em parte, na H58 CA2. (a) O bloqueio acontece no PDV, e só o teste de navegador falharia se o PDV ignorasse "Bloquear". (b) Com internet, a conferência que voltava com erro do servidor (sessão vencida, erro 500) deixava vender mesmo com "Bloquear". (c) A mensagem de "Avisar" no PDV não era conferida. (d) A venda sem internet com "Bloquear" não era exercitada no navegador. | (a) O servidor não recusa a venda por estoque, porque o mesmo evento traz a venda feita sem internet (arquitetura 8.6, D-52). O PDV agora recebe a regra com a página, e o teste de integração confere essa regra. (b) Com "Bloquear", erro do servidor na conferência não deixa vender; só falha de rede, que é falta de internet, deixa seguir (D-52). O teste de navegador simula o erro 500. (c) e (d) O teste de navegador da H58 confere a mensagem de "Avisar" e vende sem internet com "Bloquear". |
| Há teste enfraquecido, pulado ou que não verifica nada? | Não. Nada de `ignore`, `skip`, `fixme` ou `only`; nenhuma linha removida de teste. Três detalhes de higiene: a perda lançada no meio do inventário e a reabertura não conferiam a resposta, e um comentário do teste da H58 falava em compra onde o teste muda o saldo direto. | As duas respostas passaram a ser conferidas (`assert_redirect_to`), e o comentário foi corrigido. |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. As oito tabelas novas têm `tenant_id`, RLS forçada e linha no cruzamento; toda chave entre tabelas de loja é composta `(tenant_id, x_id)`. | — |

Fora das três perguntas, a revisão notou que um movimento de estoque pode apontar um item de outra venda da mesma loja: o banco não amarra o item à venda do movimento. Só o código grava esses movimentos, sempre a partir da própria venda. Fica anotado em "Problemas conhecidos".

A suíte completa achou mais dois problemas:
- **Teste de capturas da retaguarda.** Com as quatro telas novas, o teste passou a capturar 19 telas e estourou os 30 s em quatro combinações de tema e largura. Foi dividido em dois testes: um até "Vendas" e outro com "Estoque e catálogo". O tempo limite não mudou. Na mesma rodada, dois testes de estoque passaram do tempo ao fechar o navegador: eu tinha compilado e rodado testes Rust ao mesmo tempo que a suíte. Sem nada concorrendo, passaram.
- **Seletor do aviso na H50** (`e2e/clientes.spec.ts`). O texto do aviso também aparece na região "Avisos" para leitor de tela. Conforme o tempo, o seletor achava os dois elementos. Passou a usar `{ exact: true }`, como os outros testes.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H52 CA1 | `tests/integracao/insumos.rs` `insumo_tem_nome_unidade_custo_saldo_e_minimo`; `e2e/estoque.spec.ts` H52 |
| H52 CA2 | `tests/integracao/insumos.rs` `produto_e_opcao_tem_ficha_tecnica`; `e2e/estoque.spec.ts` H52 |
| H53 CA1 | `tests/integracao/fornecedores.rs` `proprietario_e_gerente_cadastram_fornecedor`; `e2e/estoque.spec.ts` H53 |
| H54 CA1, CA2 | `tests/integracao/compras.rs` `compra_liga_itens_ao_fornecedor_e_recalcula_o_custo_medio`; unidade `estoque::custo_medio` em `src/estoque.rs`; `e2e/estoque.spec.ts` H54 |
| H54 CA3 | `tests/integracao/compras.rs` `quantidade_ou_custo_invalido_impede_confirmar` |
| H55 CA1 a CA3 | `tests/integracao/baixa_de_estoque.rs` `venda_baixa_pela_ficha_e_correcao_reverte` (um bloco por CA); `e2e/estoque.spec.ts` H55 |
| H56 CA1 | `tests/integracao/perdas_e_ajustes.rs` `perda_registra_motivo_quantidade_e_usuario`; `e2e/estoque.spec.ts` H56 |
| H56 CA2 | `tests/integracao/perdas_e_ajustes.rs` `ajuste_registra_saldo_anterior_novo_e_usuario`; `e2e/estoque.spec.ts` H56 |
| H57 CA1 | `tests/integracao/inventario.rs` `inventario_conta_gera_diferenca_e_ajusta_ao_concluir`; `e2e/estoque.spec.ts` H57 |
| H58 CA1 | `tests/integracao/estoque_minimo.rs` `saldo_abaixo_do_minimo_gera_alerta_na_retaguarda`; `e2e/estoque.spec.ts` H58 |
| H58 CA2 | `tests/integracao/estoque_minimo.rs` `loja_escolhe_bloquear_ou_avisar_estoque_insuficiente`; `e2e/estoque.spec.ts` H58 |

As tabelas novas (`insumos`, `itens_da_ficha`, `fornecedores`, `compras`, `itens_da_compra`, `movimentos_de_estoque`, `inventarios`, `itens_do_inventario`) estão no teste de cruzamento (`tests/integracao/cruzamento_lojas.rs`).

## Tempo por história

Medido pelos horários dos commits.

| História | Minutos |
|---|---|
| H52 | 20 |
| H53 | 6 |
| H54 | 8 |
| H55 | 8 |
| H56 | 8 |
| H57 | 10 |
| H58 | 8 |

São 7 histórias em 68 minutos, perto de 9,7 minutos por história. Na Fase 7 foram 10. A H52 pesou mais, porque trouxe a base do estoque: a unidade de medida em milésimos, a ficha técnica no produto e na opção, e a tela nova. A H56 teve um segundo commit (`994b38d`), porque as rotas ficaram fora do primeiro (ver diário).

## Checklist de interface

- [x] Insumos, Fornecedores, Compras e Inventário no menu da retaguarda, para quem tem permissão.
- [x] Ficha técnica dentro da edição do produto, com o rótulo ligado a cada campo.
- [x] Estoque insuficiente e abaixo do mínimo como aviso na tela Insumos; contagem no Painel.
- [x] No PDV, falta de estoque aparece antes do pagamento: alerta que bloqueia ou aviso que deixa seguir, conforme a regra da loja.
- [x] Telas novas nos dois temas, em computador e celular.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Insumos | ![](telas/insumos-claro-computador.png) | ![](telas/insumos-escuro-celular.png) |
| Fornecedores | ![](telas/fornecedores-claro-computador.png) | ![](telas/fornecedores-escuro-celular.png) |
| Compras | ![](telas/compras-claro-computador.png) | ![](telas/compras-escuro-celular.png) |
| Inventário | ![](telas/inventario-claro-computador.png) | ![](telas/inventario-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **Contagem física.** O inventário registra o que a pessoa conta; a contagem em si não é testável.
- **Venda cancelada na cozinha.** Continua na fila da cozinha até ser marcada como pronta. Segue para a F9 (C-012).
- **RF-24 CA5 (NFC-e).** Segue na Fase 13.
- **Outra sessão no mesmo diretório.** O reenvio de convite e o QR Code do segundo fator continuam na árvore de trabalho, fora dos commits desta fase.
- **Movimento e item de venda.** O banco não impede que um movimento aponte um item de outra venda da mesma loja; só o código grava esses movimentos, a partir da própria venda. Reforço possível: chave `(tenant_id, venda_id, item_da_venda_id)`.
- **Regra de estoque no PDV aberto.** O PDV recebe a regra com a página. Se a regra muda com o PDV aberto, ele usa a regra antiga só quando a conferência falha; a conferência que funciona traz a regra nova.
- **C-011.** Os testes novos rodam em loja própria; os antigos seguem para a F9.
- Pendências anteriores seguem como estavam: C-003, C-004, C-005, C-006, C-010, D-25, PU-016.

## Fechamento

Do commit da H58 (15:15) até a tag, cerca de 25 minutos. Inclui:
- revisão independente e as correções da H58;
- três rodadas da suíte completa:
  - a primeira falhou em sete testes de navegador (a captura da retaguarda passou do tempo e a máquina estava disputada);
  - a segunda falhou no seletor da H50;
  - a terceira passou.

Fase inteira: cerca de 93 minutos para 7 histórias (68 nas histórias e 25 no fechamento), perto de 13 minutos por história com o fechamento. Na Fase 7 também foram 13.

Build de release no fim da fase: 98 s, sem erro nem aviso.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado em 218 s, com o build do Vite:

| Etapa | Tempo |
|---|---|
| `cargo fmt --check` | 1 s |
| compilação dos testes Rust | 2 s |
| testes Rust | 11 s |
| verificação de tipos do frontend | 4 s |
| lint e formatação do frontend | 4 s |
| build do Vite | 10 s |
| testes de navegador (Playwright) | 186 s |

Testes passando:
- **Rust:** 241 (47 de unidade e 194 de integração). Um deles é da outra sessão (reenvio de convite): está na árvore de trabalho e não entra nos commits desta fase. Nos commits: 240.
- **Navegador:** 80.

A suíte rodou com o `npm run dev` ligado na máquina.
