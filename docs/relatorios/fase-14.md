# Relatório da Fase 14 — Financeiro e relatórios

Data: 2026-12-09. Histórias: H84 a H90. Tag: `fase-14`.

As F12, F13 e F15 continuam adiadas (esperam provedor e contador). A F14 foi feita fora da ordem numérica, como combinado com o usuário.

## O que ficou pronto

- Contas a pagar e a receber (H84 e H85):
  - conta com tipo, origem, valor, vencimento e status; parcelas mensais, cada uma com vencimento próprio (D-90);
  - baixa parcial com o saldo restante; baixa acima do saldo é recusada;
  - cancelamento com motivo, sem apagar as baixas (D-91).
- Despesas e fluxo de caixa (H86):
  - despesa com categoria, descrição, valor e data, lançada por quem lança no financeiro;
  - fluxo por dia no período: vendas recebidas, contas recebidas e pagas, despesas, com totais e saldo;
  - o dia de cada valor é o dia em que o dinheiro entrou ou saiu (D-92). Sem período, o mês corrente; no máximo 366 dias (D-93).
- Relatório de vendas (H87): por canal (válidas, canceladas, estornadas e devolvido) e por forma de pagamento. Quem não vê todas as vendas vê só as próprias (D-94).
- Relatório de caixa (H88): fechamentos com registrado, conferido e diferença por forma, operador, horários e justificativa.
- CMV e margem (H89):
  - o custo do insumo fica guardado na hora da baixa; a devolução volta pelo custo da baixa original;
  - o Proprietário vê sempre; o Gerente só com a liberação do Proprietário, que fica na auditoria; Vendedor e Contador nunca (D-95).
- Exportação para o contador (H90):
  - CSV de vendas, fechamentos de caixa e contas do período, que o Excel em português abre sem configurar (D-96);
  - o Contador vê o estoque: saldo, mínimo e movimentos de cada insumo.

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10.

Passos sugeridos:

1. Como `proprietario@lancheriadoze.test` (senha `lancheiro123`), em Contas, lance um aluguel de R$ 1.500,00 em 3 parcelas. Dê baixa de R$ 200,00 na primeira: ela fica "paga em parte", com o saldo.
2. Em Fluxo de caixa, lance uma despesa "Gás" de R$ 120,00 com a data de hoje: ela aparece no dia, junto das vendas recebidas e da baixa.
3. Faça duas vendas no PDV (uma em dinheiro, outra no cartão) e feche o caixa com R$ 1,00 a menos no dinheiro.
4. Em Relatórios, Vendas por canal: as duas vendas no balcão e as formas separadas. Fechamentos de caixa: a diferença de R$ 1,00.
5. Em Vendas por canal, marque "O Gerente também vê CMV e margem" e entre como `gerente@lancheriadoze.test`: a margem aparece. Desligue: some.
6. Entre como `contador@lancheiro.test`: em Vendas por canal, "Exportar em CSV" baixa os três arquivos; abra no Excel ou no LibreOffice.

## Revisão independente

Subagente com as três perguntas da cadência, sobre os commits da fase (H84 a H90 e as correções da revisão conjunta), só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Não. Todo CA tem teste de integração, e os de tela, de navegador (`e2e/financeiro.spec.ts`). Rigor: o teste da H90 conferia só o cabeçalho do CSV de caixa e que a página do insumo tinha uma lista de movimentos, sem dado real. | O teste fecha o caixa do dia com R$ 0,50 de diferença e confere a linha inteira (operador, fechamento, forma, registrado, conferido e diferença). Uma perda lançada pelo Gerente aparece no saldo e no primeiro movimento, com o motivo. |
| Há teste enfraquecido, pulado ou que não verifica nada? | Não. A única asserção mudada na revisão conjunta foi o CMV da devolução (de 450 para 300), que é a regra corrigida: a devolução volta pelo custo da baixa original. Opcional: conferir a auditoria da liberação e a revogação. | O teste da H89 desliga a liberação, confere que o Gerente deixa de ver na hora e que há duas linhas de auditoria do Proprietário. |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. `contas`, `baixas_de_conta` e `despesas` têm `tenant_id NOT NULL`, RLS forçada e estão em `TABELAS`; a 000052 só acrescenta colunas. | — |

Fora das três perguntas:
- Faltavam as decisões das H86 a H90: escritas como D-92 a D-96.
- Plano, status, diário e rotas estavam sem as H86 a H90: atualizados.
- As migrations 000051 e 000052 não seguem a numeração `9000NN` anunciada na D-90. A ordem por data continua correta; ficou registrado no diário.

A revisão conjunta das F10, F11 e F14 (antes desta) achou o CMV da devolução pelo custo de hoje e a proteção do CSV sem tabulação e retorno; corrigidos em `59127ae`.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H84 CA1, CA2 | `tests/integracao/contas.rs`; unidade `financeiro::dividir` |
| H85 CA1 a CA3 | `tests/integracao/baixas_de_conta.rs`; unidade `financeiro::baixar` |
| H86 CA1, CA2 | `tests/integracao/fluxo_de_caixa.rs`; `e2e/financeiro.spec.ts` |
| H87 | `tests/integracao/relatorio_de_vendas.rs` `relatorio_separa_canais_formas_e_correcoes`; `e2e/financeiro.spec.ts` |
| H88 | `tests/integracao/fechamento_do_caixa.rs` `relatorio_de_caixa_mostra_conferencia_e_diferenca`; `e2e/financeiro.spec.ts` |
| H89 | `relatorio_de_vendas.rs` `cmv_e_margem_so_com_liberacao` (custo da baixa na devolução, liberação, revogação e auditoria) |
| H90 CA1 a CA3 | `relatorio_de_vendas.rs` `contadora_exporta_csv_e_ve_estoque` (linhas reais de vendas, caixa e contas; perda no estoque; 403 sem dado); unidade `formata_reais_e_escapa_campos` |

## Tempo por história

Medido pelos horários dos commits (`git log`), do commit anterior ao da história.

| História | Commit | Minutos |
|---|---|---|
| H84 | 08/12 16:30 | feita em paralelo com a H63 por outra sessão; o intervalo entre commits não mede a história |
| H85 | 08/12 16:37 | 7 |
| H86 | 09/12 15:38 | 6 |
| H87 | 09/12 15:45 | 7 |
| H88 | 09/12 15:49 | 4 |
| H89 | 09/12 15:55 | 6 |
| H90 | 09/12 16:01 | 6 |

As H85 a H90 somaram 36 minutos, 6 por história. O fechamento correu do commit da tag `fase-11` (19:11) ao da `fase-14` (19:24).

## Checklist de interface

- [x] Telas financeiras só para quem pode ver, no menu e na rota (403 sem dado).
- [x] Valores em reais com vírgula; datas sem hora mostradas no dia certo no fuso de Brasília.
- [x] Período com padrão no mês corrente e sem erro para data inválida.
- [x] Liberação da margem numa caixa de marcar com o texto do que libera.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Fluxo de caixa | ![](telas/fluxo-de-caixa-claro-computador.png) | ![](telas/fluxo-de-caixa-escuro-celular.png) |
| Vendas por canal | ![](telas/relatorio-de-vendas-claro-computador.png) | ![](telas/relatorio-de-vendas-escuro-celular.png) |
| Fechamentos de caixa | ![](telas/relatorio-de-caixa-claro-computador.png) | ![](telas/relatorio-de-caixa-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **Formato para o contador.** O CSV é genérico. Arquivo para sistema contábil (SPED ou importação do escritório) depende do contador da loja (pendência PU-005).
- **Regime de caixa (D-92).** O fluxo não mostra competência; o contador faz a dele com o CSV.
- **Contas sem vínculo.** A conta não aponta para fornecedor nem compra, e nenhuma conta nasce sozinha (D-90).

## Fechamento

Revisão, correções e duas rodadas da suíte entre os commits das tags `fase-11` (19:11) e `fase-14` (19:24).
- A 1ª rodada (19:18) falhou em 1 de 106 testes de navegador: o teste de movimento entrava como Vendedor e caía no PDV, não no Painel. A sessão guardada por processo volta à página do primeiro login, e o primeiro login do Vendedor naquele processo tinha sido pelo PDV. O teste não mudou nesta fase; a ordem dos testes mudou com as capturas novas. Agora o teste abre o Painel antes de percorrer.
- A 2ª rodada passou.

## Saída da suíte completa

Comando: `scripts/suite.sh`, em 2026-12-09 às 19:23. Resultado em 293 s:

| Etapa | Tempo |
|---|---|
| `cargo fmt --check` | 1 s |
| compilação dos testes Rust | 1 s |
| testes Rust | 21 s |
| verificação de tipos do frontend | 3 s |
| lint e formatação do frontend | 4 s |
| serviço de WhatsApp: tipos e testes | 11 s |
| build do Vite | 10 s |
| testes de navegador (Playwright) | 242 s |

Testes passando:
- **Rust:** 309 (60 de unidade e 249 de integração).
- **Serviço de WhatsApp (Node):** 8.
- **Navegador:** 106.

O navegador segue acima de 4 minutos. A redução para cerca de 2 minutos, sem tirar teste, é o próximo item.
