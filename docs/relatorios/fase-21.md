# Relatório da Fase 21 — Decisões sensíveis respondidas

Data: 2026-12-10. Histórias: H145 a H149. Tag: `fase-21`.

Origem: respostas do usuário às decisões de dinheiro, permissão, dados pessoais e isolamento (`docs/decisoes-para-aprovar.md`), em 2026-12-10. As aprovadas viraram decisões; estas histórias são as mudanças.

## O que ficou pronto

- Isolamento também no login (H145, D-25): o papel de banco da loja não lê usuário de outra loja nem o hash de senha de quem não tem vínculo com a loja ativa; sessão e cache só pelo caminho do framework. Login, "lembrar de mim", troca de loja e bloqueio de tentativas continuam iguais.
- E-mail ao Proprietário quando a chave Pix muda (H146, D-37): já existia desde a H100. Nada a fazer.
- Pessoa "Cardápio online" e limites configuráveis (H147, D-60): o pedido do cardápio fica em nome de uma pessoa técnica que não entra no sistema; a loja ajusta o limite por IP (5 a 30 por minuto) e por loja (10 a 120 por minuto).
- Conta a pagar ligada ao fornecedor (H148, D-90): a conta aponta para um fornecedor cadastrado; a compra a prazo já gera a conta ligada; a página do fornecedor mostra as contas em aberto e o total devido.
- Status do pedido a quem já falou com a loja (H149, D-66): o cardápio pede o celular com DDD; o número que já escreveu à loja ou já é cliente com pedido recebe "confirmado", "pronto" e "saiu para entrega". Número sem histórico não recebe nada, para proteger o número da loja.

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10.

1. Entre com uma pessoa de duas lojas, troque de loja e saia. Entre de novo com "lembrar de mim". Erre a senha várias vezes: o bloqueio continua.
2. Em Configurações, ponha o limite por IP em 40: a tela recusa com a faixa de 5 a 30. Ponha 10 e salve.
3. Faça um pedido pelo cardápio. Na venda, o responsável é "Cardápio online", que não aparece na lista de pessoas.
4. Em Contas a pagar, lance uma conta com um fornecedor. Abra o fornecedor: a conta aparece em aberto, com o total devido.
5. Pelo cardápio, faça um pedido para retirada com o celular de um cliente que já escreveu à loja. Marque pronto na Cozinha: a fila do WhatsApp ganha o aviso. Repita com um número novo: nenhum aviso.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H145 CA1 a CA3 | `isolamento.rs` `a_loja_so_enxerga_as_pessoas_dela_e_nao_le_sessao_nem_cache`, `o_papel_de_loja_so_altera_colunas_de_autenticacao_dos_usuarios`; `cruzamento_lojas.rs`; testes de login existentes |
| H146 CA1 e CA2 | `chave_pix.rs` (e-mail `ChavePixAlterada` na fila) |
| H147 CA1 a CA3 | `cardapio.rs` `pedido_do_cardapio_fica_com_a_pessoa_cardapio_online`, `criacao_do_pedido_tem_limite_por_ip_e_por_loja` |
| H148 CA1 a CA3 | `compras.rs` `conta_a_pagar_ligada_ao_fornecedor` |
| H149 CA1 a CA3 | `whatsapp.rs` `aviso_de_status_so_para_o_cliente_do_pedido`, `telefone_do_cardapio_sem_conversa_nao_recebe_aviso` |

## Tempo por história

| História | Commit | Minutos |
|---|---|---|
| H145 | 10/12 00:30 | primeira da fase; o intervalo não mede a história |
| H146 | 10/12 00:37 | já existia; só o registro |
| H147 | 10/12 00:50 | 13 |
| H148 | 10/12 01:02 | 12 |
| H149 | 10/12 01:11 | 9 |

## Problemas conhecidos e replanejamento

- D-43 (endereço opcional no cadastro do cliente) continua sem resposta do usuário.

## Fechamento das Fases 16 a 21

As seis fases foram feitas entre 09/12 21:13 e 10/12 01:11 e fecham juntas.

O fechamento correu das 08:10 às 08:40 de 10/12.

### Revisão independente

Duas revisões sem o contexto da implementação leram o código atual: uma das Fases 16 a 18 e outra das Fases 19 a 21. Acharam 13 defeitos, todos corrigidos no commit 6452d0c (D-117).

O mais grave, da H147: a pessoa técnica "Cardápio online" tinha e-mail previsível (`cardapio-online+{loja}@lancheiro.invalid`). Quem cadastrasse esse e-mail antes do primeiro pedido do cardápio virava vendedor da loja e lia vendas e clientes. Agora o e-mail é sorteado, e conta técnica não abre loja nem tem perfil.

| Fase | Achado | Correção |
|---|---|---|
| F20 (H125) | Liberar a mesa ignorava a taxa de serviço: a venda ficava pendente para sempre | soma a taxa no que falta |
| F20 (H125) | Recusar a taxa durante um pagamento deixava a venda paga a mais e nunca quitada | a recusa trava as vendas antes de conferir o pagamento |
| F20 (H125) | Cobrar a taxa de novo usava a porcentagem de hoje | a venda guarda a porcentagem (migração 000092) |
| F20 (H122) | Chamado aceito de mesa livre, por quem tem a foto do QR | só com a mesa aberta; o cardápio mostra o motivo |
| F20 (H125) | Acompanhamento e lista de Mesas mostravam o total sem a taxa | somam a taxa |
| F17 (relatório Tendências) | O Contador via nome e telefone de clientes sumidos | só para quem atende cliente (D-42) |
| F17 (H113) | Acerto do entregador pela hora do pedido, no dia do calendário | pela hora da entrega (migração 000093), dia virando às 5 h |
| F16 (H104) | Desfazer o cancelamento perdia cliente, entrega e pedido do WhatsApp; o pendente podia ser lançado duas vezes | volta o pedido inteiro |
| F18 (H119) | Produto com opções do WhatsApp entrava com 1 unidade em vez de N | monta todas as unidades |
| F16 (H105) | Cliente excluído (LGPD) seguia ligado às mensagens antigas | as mensagens se soltam do cliente |
| F18 (H119) | O PDV escolhia o cliente mais novo do telefone; a conversa, o mais antigo | mesma regra da conversa |
| F18 (H117) | O Contador via em Contas o link da compra, que dá 403 | links só para quem mexe no estoque |

Também saiu um problema conhecido da Fase 22: aceitar convite com uma conta que tem segundo fator agora pede o código antes de entrar.

Testes novos ou reforçados: `cardapio.rs` (e-mail da pessoa técnica cadastrado antes não vira vendedor; conta técnica sem loja e sem perfil; chamado de mesa livre recusado), `mesas.rs` (porcentagem guardada e liberação que cobra a taxa), `tendencias.rs` (Contador sem clientes), `entregas.rs` (pedido de ontem entregue hoje entra no acerto), `convites.rs` (`aceite_de_conta_com_segundo_fator_pede_o_codigo`) e `e2e/mesas.spec.ts` (H122 com a mesa livre recusada).

Verificado e descartado pela revisão: corrida do "lançado uma vez só" no pedido do WhatsApp, conta a prazo na mesma transação, endereço do cliente novo na mesma transação, RLS de fornecedores, compras e conversas, troco e F9, comparação com a semana passada e fechamento do caixa.

### Suíte completa

Primeira rodada, antes das correções (`scripts/suite.sh` sem o `npm ci` do serviço de WhatsApp, que está no ar):

```
cargo fmt --check                     passou
testes Rust                           87 de unidade e 306 de integração, todos passaram
tipos e lint do frontend              passaram
serviço de WhatsApp: tipos e testes   passaram
build do Vite                         passou
Playwright                            118 passaram, 4 falharam (4,9 min)
  ✘ clientes.spec.ts:140 H106 e H107        tempo esgotado na sincronização, com a máquina carregada
  ✘ delivery-pdv.spec.ts:8 H69 ... H142     tempo esgotado esperando o link do entregador
  ✘ interface.spec.ts:185 selo no Painel    contava com a loja do Zé sem venda; passou para loja própria
  ✘ whatsapp.spec.ts:73 H97                 espera o serviço fora do ar; aqui ele atende clientes
```

Depois das correções:

```
cargo fmt --check e testes Rust       87 de unidade e 307 de integração, todos passaram
tipos, lint e build                   passaram
Playwright, 10 arquivos, 2 processos  75 passaram, 3 falharam
  ✘ estoque.spec.ts H117     a correção de Contas trocou o link da compra pelo do fornecedor; desfeito
  ✘ mesas.spec.ts H122       o teste chamava o garçom de mesa livre; agora abre a mesa e confere a recusa
  ✘ whatsapp.spec.ts H97     o mesmo de sempre
Playwright, 4 arquivos, 1 processo    19 passaram (mesas, estoque, clientes e delivery-pdv)
```

O H97 do WhatsApp continua falhando nesta máquina, porque o serviço real fica no ar atendendo clientes.

Tags: `fase-16` a `fase-21`, no commit deste fechamento.
