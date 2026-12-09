# Relatório da Fase 10 — Cardápio digital e delivery próprio

Data: 2026-12-09. Histórias: H64 a H69, mais as pendências C-010 (retirada) e C-014. Tag: `fase-10`.

## O que ficou pronto

- Cardápio publicado (H64):
  - Proprietário e Gerente publicam ou tiram do ar o cardápio em Cardápio digital;
  - a tela mostra o link pelo identificador público da loja e o QR Code dele;
  - o link abre sem login e mostra só os produtos disponíveis daquela loja. Fora do ar, 404.
- Pedido no cardápio (H65 e H66):
  - o cliente monta o pedido com opções, adicionais, observação e combo, com o mesmo painel do PDV;
  - opção obrigatória incompleta não deixa adicionar; o servidor confere de novo e recusa produto indisponível;
  - o pedido vira venda com canal "cardápio" e número `C1`, `C2`…, com comanda na cozinha e página de acompanhamento;
  - a venda fica em nome do Proprietário mais antigo (D-60). Limite de 10 pedidos por minuto por IP e 30 por loja.
- Taxa de entrega (H67):
  - a loja escolhe a regra em Entrega: fixa, por bairro ou por distância;
  - por distância, a conta é em linha reta, da loja até a localização que o cliente compartilha (D-61);
  - o cardápio mostra a taxa antes de confirmar. Bairro não atendido ou fora da área não confirma.
- Delivery (H68):
  - entrega exige endereço completo; retirada não pede endereço nem entregador;
  - em Entregas, o operador vê endereço, taxa e previsão, associa o entregador e avança o status;
  - entrega: recebido, em preparo, saiu para entrega, entregue. Retirada: recebido, em preparo, retirado;
  - o cliente acompanha o status pelo link do pedido.
- Delivery no PDV (H69 e C-014):
  - "Como recebe": balcão, entrega ou retirada. Entrega pede o cliente e um endereço dele;
  - a taxa vem da regra da loja (fixa ou por bairro). Por distância, o operador digita;
  - o pagamento precisa cobrir itens e taxa (D-62).
- Retirada impressa (C-010): o pedido para retirada, no PDV e no cardápio, imprime o número do pedido quando o documento está ligado no ponto (D-63).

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

1. Entre como `proprietario@lancheriadoze.test` (senha `lancheiro123`). Em Cardápio digital, toque "Publicar cardápio".
2. Abra o link no celular ou leia o QR Code. Monte um X-Salada (escolha o ponto) e um Combo X-Burger (escolha a bebida).
3. Em Entrega, escolha "Taxa fixa" com R$ 5,00. No cardápio, escolha entrega, preencha o endereço e confirme: o total leva a taxa.
4. Em Entregas, associe um entregador e avance o status. A página do pedido do cliente acompanha em até 15 s.
5. No PDV, com o caixa aberto, escolha "Entrega", o cliente e o endereço: aparece "Taxa de entrega: R$ 5,00" e o total a receber soma a taxa.
6. Em Impressoras, ligue "Retirada" no ponto do balcão e faça um pedido para retirada: o documento aparece na fila.

## Revisão independente

Subagente com as três perguntas da cadência, sobre os commits da fase (H64 a H69, C-010 e C-014), só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Sim, dois reais e quatro menores. (1) H65 CA3: o teste marcava o produto indisponível, e o pedido seguia com a versão antiga do catálogo; a recusa vinha de "O cardápio mudou", não da indisponibilidade. (2) H65 CA1: combo não era exercitado no cardápio. Menores: H68 CA4 ("retirado") só em unidade; H67 CA3 e H65 CA2 sem conferir a mensagem; QR do H64 só visível. | (1) O teste lê a versão nova que a página entrega e confere "indisponível" na mensagem. (2) `e2e/cardapio.spec.ts` monta um Combo X-Burger com a bebida e confere o que inclui e o preço. Mensagens de bairro, área e obrigatória conferidas. A retirada vai até "retirado" em `entregas.rs`. QR: fica a leitura visual (lista abaixo). |
| Há teste enfraquecido, pulado ou que não verifica nada? | Não. Nada de `skip`, `only`, `fixme` ou `ignore`. As linhas removidas são da C-010 (retirada saiu de "futuros") e de um caso instável em `convites.rs`. | — |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. `taxas_por_bairro`, `faixas_de_distancia` e `entregadores` têm `tenant_id NOT NULL`, RLS forçada e estão em `TABELAS`. A FK do entregador é composta. | — |

Fora das três perguntas:
- As telas novas da fase não estavam em `e2e/telas.spec.ts`. Entraram as capturas de Cardápio digital, Entrega, Entregas e do cardápio público, junto com as da F11 e da F14 (Mesas, WhatsApp, Fluxo de caixa e os dois relatórios), nos dois temas e nas duas larguras.
- A C-014 aceitava a taxa do PDV sem recalcular, sem decisão escrita. Ficou registrada na D-62, e `e2e/delivery-pdv.spec.ts` passou a ligar a regra fixa de R$ 5,00 e conferir R$ 12,00 a receber.
- Plano e status diziam F10 "A fazer" e C-010 e C-014 abertas; atualizados.

Antes da revisão, a suíte completa achou duas quebras da F11 (o cliente do WhatsApp em `src/adapters`, onde só ficam interfaces e provedores falsos; e o teste do 403 da Configuração, que pegava a prop `auth.modulos` de todas as páginas). Corrigidas no commit `1844c6f`.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H64 CA1 | `tests/integracao/cardapio.rs` `gerente_publica_o_cardapio_pelo_link_da_loja`; QR visível em `e2e/cardapio.spec.ts` |
| H64 CA2 | `cardapio.rs` `cardapio_mostra_so_produtos_disponiveis_da_loja` |
| H65 CA1 | `e2e/cardapio.spec.ts` "H65: cliente monta o pedido no cardápio publicado" (opção, adicional, observação e combo) |
| H65 CA2 | mesmo e2e ("Falta escolher", botão desativado); `cardapio.rs` `pedido_incompleto_ou_indisponivel_nao_confirma` (mensagem com "Ponto da carne") |
| H65 CA3 | `cardapio.rs` `pedido_incompleto_ou_indisponivel_nao_confirma` (versão atual, mensagem "indisponível"); unidade em `src/vendas.rs` |
| H66 CA1, CA2 | `cardapio.rs` `pedido_confirmado_entra_no_fluxo_interno` |
| H66 CA3 | `cardapio.rs` `criacao_do_pedido_tem_limite_por_ip_e_por_loja` |
| H67 CA1, CA2 | `tests/integracao/entregas.rs` `loja_escolhe_a_regra_e_o_cliente_ve_a_taxa`; unidade em `src/entrega.rs` |
| H67 CA3 | `entregas.rs` `fora_da_area_nao_confirma_a_entrega` (mensagens de bairro e de área) |
| H68 CA1 | `entregas.rs` `entrega_exige_endereco_completo_e_retirada_nao` |
| H68 CA2 a CA4 | `entregas.rs` `entrega_anda_do_recebido_ao_entregue` (entrega até "entregue" e retirada até "retirado") |
| H69 CA1 | `e2e/delivery-pdv.spec.ts`; `entregas.rs` `entrega_do_pdv_exige_cliente_e_endereco` |
| C-010 (retirada) | `tests/integracao/documentos_por_ponto.rs` `retirada_ativa_sai_com_o_pedido_para_retirada`, `cada_documento_liga_e_desliga_sozinho` |
| C-014 | `entregas.rs` `entrega_do_pdv_cobra_a_taxa`; `e2e/delivery-pdv.spec.ts` (regra fixa, R$ 12,00) |

## Tempo por história

Medido pelos horários dos commits (`git log`), do commit anterior ao da história.

| História | Commit | Minutos |
|---|---|---|
| H64 | 14:21 | 3 |
| H65 e H66 | 14:27 | 6 |
| H67 e H68 | 14:36 | 9 |
| H69 | 14:39 | 3 |
| D-60, D-61 e C-014 anotada | 14:40 | 1 |
| C-014 | 18:40 | 4 |

As histórias da fase somaram 22 minutos de commit a commit. A conta não inclui as revisões e o fechamento, das 18:27 em diante, que cuidaram junto da F11 e da F14. A C-010 saiu num commit só com a pré-conta da F11 (18:27).

## Checklist de interface

- [x] Cardápio público no celular sem estourar a largura, nos dois temas (captura `cardapio-publico`).
- [x] Opção obrigatória com o motivo escrito ("Falta escolher: …"), não só o botão cinza.
- [x] Taxa de entrega visível antes de confirmar, no cardápio e no PDV.
- [x] Entregas com endereço, taxa, previsão e status em texto.
- [x] Telas novas no menu só para os perfis que podem abrir.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Cardápio digital | ![](telas/cardapio-digital-claro-computador.png) | ![](telas/cardapio-digital-escuro-celular.png) |
| Cardápio público | ![](telas/cardapio-publico-claro-computador.png) | ![](telas/cardapio-publico-escuro-celular.png) |
| Entrega | ![](telas/entrega-claro-computador.png) | ![](telas/entrega-escuro-celular.png) |
| Entregas | ![](telas/entregas-claro-computador.png) | ![](telas/entregas-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **QR Code do cardápio.** O teste confere que a imagem aparece, não o conteúdo. A leitura com `jsqr`, que o Pix já usa, fica para quando o arquivo mudar.
- **Retirada desligada.** O teste confere que o balcão sem retirada não gera o documento e que cada documento liga e desliga sozinho; o caminho do cardápio com a retirada desligada não tem teste próprio.
- **Taxa do PDV sem recálculo (D-62).** O servidor aceita a taxa digitada entre R$ 0 e R$ 500. Se a loja quiser travar no valor da regra, é uma mudança na D-62.
- **Distância em linha reta (D-61).** Pode diferir do caminho pelas ruas.
- **H42 parcial.** Só falta o cupom fiscal, que chega com a NFC-e (F13).

## Fechamento

Revisão, correções e suíte de 18:53 a 19:03, depois do commit `1844c6f` (as duas quebras da F11 que a primeira suíte completa achou). A suíte passou na primeira rodada depois das correções.

A suíte voltou a passar de 4 minutos no navegador (260 s, eram 115 s na otimização da Fase 6 e 186 s na Fase 8): são 106 testes, 16 a mais que na F9, e a carga média da máquina chegou a 34 durante a rodada, com processos de outros projetos. Trazer de volta para cerca de 2 minutos sem tirar teste é o item 6 do pedido do usuário, depois do fechamento das F11 e F14.

## Saída da suíte completa

Comando: `scripts/suite.sh`, em 2026-12-09 às 19:03. Resultado em 322 s:

| Etapa | Tempo |
|---|---|
| `cargo fmt --check` | 1 s |
| compilação dos testes Rust | 12 s |
| testes Rust | 24 s |
| verificação de tipos do frontend | 5 s |
| lint e formatação do frontend | 3 s |
| serviço de WhatsApp: tipos e testes | 9 s |
| build do Vite | 8 s |
| testes de navegador (Playwright) | 260 s |

Testes passando:
- **Rust:** 309 (61 de unidade e 248 de integração).
- **Serviço de WhatsApp (Node):** 8.
- **Navegador:** 106.

A árvore da rodada já tinha os ajustes de teste da F11 (WhatsApp) em edição, que não entram neste commit; os testes Rust rodaram antes dessas edições serem gravadas.
