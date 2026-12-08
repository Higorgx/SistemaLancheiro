# Relatório da Fase 7 — Cliente e correções de venda

Data: 2026-12-08. Histórias: H47 a H51. Tag: `fase-7`.

## O que ficou pronto

- Cadastro de cliente (H47):
  - tela Clientes no menu, para Proprietário, Gerente e Vendedor; o contador não vê dado pessoal de cliente (D-42);
  - nome e telefone com DDD obrigatórios; CPF ou CNPJ opcional, com dígito conferido;
  - erro no próprio campo, com o foco nele.
- Endereços (H48):
  - página do cliente com vários endereços: rua, número (aceita "s/n"), bairro, cidade e referência opcional;
  - o endereço é opcional no cadastro; pedido de entrega vai exigir pelo RF-05 na H68 (D-43);
  - cliente de outra loja responde 404.
- Cliente na venda (H49):
  - o PDV escolhe o cliente da venda (a lista vai com a página, para vender sem internet);
  - o histórico do cliente mostra número, data e total de cada compra, sem nada de fiado (RN-10);
  - o vendedor vê no histórico só as vendas dele.
- Dados do cliente, LGPD (H50):
  - o Proprietário baixa os dados do cliente em JSON: cadastro, endereços e compras com os itens;
  - o Proprietário exclui os dados: nome, telefone, documento e endereços somem, as vendas ficam;
  - cada exportação e cada exclusão vai para a auditoria, sem dado pessoal (D-44).
- Correções de venda (H51):
  - tela Vendas no menu Operação, com as 50 últimas vendas e a venda escolhida ao lado;
  - cancelar, estornar, devolver itens e reabrir, sempre com motivo;
  - Gerente e Proprietário autorizam a própria correção; o vendedor informa no painel lateral o e-mail e a senha de quem autoriza na hora (C-008);
  - a saída sai do caixa em que o pagamento entrou, por forma; devolução tira o valor dos itens, dos pagamentos mais antigos primeiro;
  - reabertura volta a venda para em aberto e tira o recebido do caixa; a venda é recebida de novo no PDV;
  - caixa já fechado não muda; venda cancelada ou estornada não aceita outra correção nem pagamento;
  - a auditoria guarda quem pediu, quem autorizou, o motivo, a hora, o estado anterior e o novo (D-45).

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

1. Entre como `vendedor@lancheriadoze.test` (senha `lancheiro123`) e abra "Clientes":
   - cadastre "Ana Paula", telefone `(51) 98765-4321`;
   - abra a ficha dela e adicione um endereço.
2. Abra o caixa, vá ao PDV, escolha "Ana Paula" em "Cliente", venda dois refrigerantes e receba.
3. Volte à ficha da Ana: a compra aparece, sem nada de fiado.
4. Abra "Vendas", escolha a venda e toque em "Devolver itens":
   - devolva 1 refrigerante com um motivo;
   - informe `gerente@lancheriadoze.test` e a senha em "Quem autoriza";
   - a saída aparece na venda, e o registrado do caixa cai.
5. Saia e entre como `proprietario@lancheriadoze.test`. Na ficha da Ana:
   - "Exportar dados" baixa o JSON;
   - "Excluir dados" anonimiza o cadastro; a venda continua em "Vendas".

## Revisão independente

Subagente com as três perguntas da cadência, sobre `fase-6..HEAD`, só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Não. Três lacunas parciais na H51: (a) nada falhava se a trava `FOR UPDATE` contra dupla reversão saísse; (b) o teste de "exige conexão" só conferia um tipo de evento; (c) a autorização só era testada no estorno. | (a) Segunda trava: a venda só muda se ainda está na situação lida, antes de gravar auditoria e saída; o banco recusa devolver mais do que foi vendido (`CHECK`), com teste. A concorrência real não é testável dentro da transação desfeita de cada teste do framework. (b) O teste confere que nenhum evento da fila do aparelho corrige venda (cinco nomes), e o e2e confere o botão desligado sem internet. (c) A falta de autorizador é testada nas quatro ações. |
| Há teste enfraquecido, pulado ou que não verifica nada? | Não. Nada de `ignore`, `skip`, `fixme` ou `only`; nenhuma asserção removida na mudança de pasta dos testes; nenhum tempo limite aumentado. | — |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. `clientes`, `enderecos_de_cliente` e `saidas_de_correcao` têm RLS forçada, estão no cruzamento e usam chaves compostas `(tenant_id, x_id)`. | — |

A suíte completa achou mais dois problemas:
- **Formatação** do teste de navegador da H50 (`e2e/clientes.spec.ts`): corrigida.
- **Vite de desenvolvimento ligado durante a suíte.** O `npm run dev` estava rodando na máquina, e o arquivo `public/hot` levou oito testes de navegador a carregar os assets de `localhost:5173`. O servidor dos testes agora usa uma raiz espelhada sem `public/hot` (`target/e2e-raiz`, em `scripts/servidor-e2e.sh`), e o teste de atualização de versão também deixa o `hot` de fora. Os testes usam sempre o build, e o servidor de desenvolvimento continua ligado. O teste da fonte (`interface.spec.ts`), que recusa endereço externo, é o que pega a volta do problema.

### Critério de aceite × teste

| CA | Teste |
|---|---|
| H47 CA1 | `tests/integracao/clientes.rs` `cliente_tem_nome_e_telefone_e_documento_opcional`; `e2e/clientes.spec.ts` H47 |
| H47 CA2 | `tests/integracao/clientes.rs` `dado_invalido_impede_salvar_com_erro_no_campo` |
| H48 CA1 | `tests/integracao/enderecos_de_cliente.rs` `cliente_tem_um_ou_mais_enderecos`; `e2e/clientes.spec.ts` H48 |
| H48 CA2 | `tests/integracao/enderecos_de_cliente.rs` `endereco_de_cliente_de_outra_loja_nao_e_acessivel` e `endereco_nao_se_liga_a_cliente_de_outra_loja_no_banco` |
| H49 CA1 | `tests/integracao/cliente_na_venda.rs` `venda_registra_o_cliente_vinculado`; `e2e/clientes.spec.ts` H49 |
| H49 CA2 | `tests/integracao/cliente_na_venda.rs` `historico_lista_compras_sem_indicacao_de_fiado` |
| H49 CA3 | `tests/integracao/cliente_na_venda.rs` `vendedor_ve_so_as_proprias_vendas_no_historico` |
| H50 CA1 | `tests/integracao/lgpd_do_cliente.rs` `proprietario_exporta_os_dados_do_cliente_em_json`; `e2e/clientes.spec.ts` H50 |
| H50 CA2 | `tests/integracao/lgpd_do_cliente.rs` `exclusao_anonimiza_mantem_as_vendas_e_fica_na_auditoria`; `e2e/clientes.spec.ts` H50 |
| H51 CA1 | `tests/integracao/correcoes_de_venda.rs` `correcao_exige_motivo_e_autorizacao_na_hora` |
| H51 CA2 | `tests/integracao/correcoes_de_venda.rs` `caixa_recebe_a_saida_por_forma_de_pagamento`; unidade em `src/correcoes.rs`; `e2e/vendas.spec.ts` |
| H51 CA3 | `tests/integracao/correcoes_de_venda.rs` `reabertura_volta_para_aberta_e_desfaz_o_caixa`; unidade em `src/correcoes.rs` |
| H51 CA4 | `tests/integracao/correcoes_de_venda.rs` `auditoria_guarda_o_estado_anterior` |
| H51 CA5 | `tests/integracao/correcoes_de_venda.rs` `venda_revertida_nao_e_processada_de_novo`; unidade em `src/correcoes.rs`; `e2e/vendas.spec.ts` (sem internet, o botão fica desligado) |

## Tempo por história

Medido pelos horários dos commits. Fora da conta: a otimização da suíte pedida antes da H48 (das 12:02 às 13:09) e a auditoria de segredos com as travas de senha e de release (das 13:16 às 13:27).

| História | Minutos |
|---|---|
| H47 | 13 |
| H48 | 7 |
| H49 | 7 |
| H50 | 8 |
| H51 | 14 |

São 5 histórias em 49 minutos, perto de 10 minutos por história. Na Fase 6 foram 6. A H51 pesou mais: quatro ações com efeito no caixa, a tela nova e o painel lateral.

## Checklist de interface

- [x] Clientes e ficha do cliente na retaguarda, com erro no campo e foco nele.
- [x] Cliente escolhido no PDV numa lista com nome e telefone; volta para "Sem cliente" depois de receber.
- [x] Excluir dados pede confirmação com o nome do cliente; o botão que confirma é o único com fundo ketchup.
- [x] Tela Vendas na operação: lista à esquerda, venda em comanda à direita; a correção abre no lugar da comanda, sem janela por cima (C-008).
- [x] Sem internet, o painel avisa e o botão de confirmar fica desligado.
- [x] Telas Clientes e Vendas nos dois temas, em computador e celular.
- [ ] O descarte de impressão (H45) continua na janela do aviso de falha, que aparece em telas sem coluna lateral; usa a mesma conferência de quem autoriza (D-45).

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Clientes | ![](telas/clientes-claro-computador.png) | ![](telas/clientes-escuro-celular.png) |
| Vendas | ![](telas/vendas-claro-computador.png) | ![](telas/vendas-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **RF-24 em andamento.** Estoque na devolução (CA4) entra com o estoque, na Fase 8; NFC-e (CA5), na Fase 13.
- **Venda cancelada na cozinha.** A venda cancelada continua na fila da cozinha até ser marcada como pronta; o RF-24 não pede retirar, e nenhuma história da F7 cobre. Fica anotado para a F9 (operação).
- **Outra sessão no mesmo diretório.** Durante a H51, outra sessão do Claude trabalhava no mesmo repositório (reenvio de convite e QR Code do segundo fator, a pedido seu) e rodou a migration no banco de desenvolvimento. Os commits desta fase levam só os arquivos e trechos das histórias; as mudanças da outra sessão continuam fora do commit.
- **C-011.** Os testes novos rodam em loja própria; os antigos seguem para a F9.
- Pendências anteriores seguem como estavam: C-003, C-004, C-005, C-006, C-010, D-25, PU-016.

## Fechamento

Do commit da H51 (13:55) até a tag, cerca de 15 minutos. Inclui:
- revisão independente e as três correções da H51;
- três rodadas da suíte completa:
  - a primeira parou na formatação do teste da H50;
  - a segunda falhou em oito testes de navegador, porque o Vite de desenvolvimento estava ligado;
  - a terceira passou.

Fase inteira: cerca de 64 minutos para 5 histórias (49 nas histórias e 15 no fechamento), perto de 13 minutos por história com o fechamento. Na Fase 6 foram 16. Fora da conta: a otimização da suíte e a auditoria de segredos.

Build de release no fim da fase: 77 s, sem erro nem aviso. Ganho de compilação: nenhum novo disponível sem sudo.

## Saída da suíte completa

Comando: `scripts/suite.sh`. Resultado em 171 s, com o build do Vite:

| Etapa | Tempo |
|---|---|
| `cargo fmt --check` | 1 s |
| compilação dos testes Rust | 12 s |
| testes Rust | 9 s |
| verificação de tipos do frontend | 4 s |
| lint e formatação do frontend | 4 s |
| build do Vite | 8 s |
| testes de navegador (Playwright) | 133 s |

Testes passando:
- **Rust:** 226 (43 de unidade e 183 de integração). Um deles é da outra sessão (reenvio de convite), que estava na árvore de trabalho e não entra nos commits desta fase. Nos commits: 225.
- **Navegador:** 69.

A suíte rodou com o `npm run dev` ligado na máquina; os testes de navegador usaram o build, pela raiz sem `public/hot`.
