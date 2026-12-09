# Relatório da Fase 11 — Mesa e WhatsApp

Data: 2026-12-09. Histórias: H70 a H74 e H95 a H98, mais a pré-conta (C-010) e "Liberar mesa". Tag: `fase-11`.

## O que ficou pronto

- Mesas (H70):
  - com o módulo de mesas ligado, Proprietário e Gerente cadastram mesas;
  - o mapa mostra "Livre" ou "Ocupada" escrito e o valor em aberto;
  - mesa ocupada não abre de novo. Módulo desligado: a tela some do menu e as rotas respondem 404.
- Garçom e comanda (H71 e H72):
  - o garçom lança itens com opções pelo celular, na página da mesa;
  - cada envio vai para a cozinha como "Mesa 5", com número `M1`, `M2`…;
  - a mesa ganha comandas por pessoa ("Mesa 5 Ana"), e o garçom escolhe em qual lançar.
- Conta dividida (H73):
  - divisão igual (o centavo que sobra fica na primeira parte), por item ou por pessoa;
  - cada parte é recebida no caixa do aparelho, em dinheiro (com troco) ou cartão. Dinheiro abaixo da parte é recusado;
  - quando nada falta, a mesa fica livre. Mesa aberta por engano, sem nada a pagar, libera em "Liberar mesa" (D-64).
- Pré-conta (C-010): "Imprimir pré-conta" na mesa, quando o documento está ligado no ponto (D-63).
- Modos de WhatsApp (H74): desligado, manual (marca no PDV), link do cardápio e API oficial. O pedido da integração que não confere fica pendente com o motivo (D-65).
- WhatsApp por QR Code (H95 a H97):
  - serviço local em `servicos/whatsapp`, só em 127.0.0.1 com segredo, sessão cifrada, reconexão com espera crescente;
  - só o Proprietário conecta, depois de aceitar o aviso de conexão não oficial (o aceite fica na auditoria);
  - o estado aparece na configuração e no trilho da operação. Queda não trava venda;
  - mensagens recebidas aparecem em Mensagens, ligadas ao cliente pelo telefone, e são apagadas depois de 30 dias.
- Respostas e avisos (H98):
  - resposta automática com o link do cardápio, desligável, uma por número a cada 12 horas;
  - aviso de confirmado, saiu para entrega e pronto para retirada, só para o cliente daquele pedido;
  - envio só a quem escreveu à loja nas últimas 24 horas (D-66). Não existe envio em massa;
  - fila com intervalo sorteado de 4 a 9 segundos, até 6 por minuto por loja, e validade.

## Como testar

Pré-requisitos: os mesmos das fases anteriores. Para o QR Code de verdade, um celular com um número de WhatsApp de teste (pendência do usuário).

1. Suba o sistema como na Fase 10 (`cargo run`, `queue:work`, `reverb:start`). O agendador (`cargo run -- schedule:work`) envia a fila do WhatsApp a cada 5 segundos.
2. Serviço de WhatsApp, num terminal à parte:

   ```bash
   cd servicos/whatsapp && npm ci
   WHATSAPP_SERVICO_SEGREDO=<o mesmo do .env> WHATSAPP_SERVICO_CHAVE=$(openssl rand -hex 32) npm start
   ```

Passos sugeridos:

1. Como Proprietário, em Configurações, ligue os módulos Mesa e WhatsApp.
2. Em Mesas, cadastre a mesa 1 e abra. Num celular, abra a mesa, crie a comanda "Ana" e lance um X-Salada: a Cozinha recebe "Mesa 1 Ana".
3. Em "Conta", divida em 2 e receba cada parte em dinheiro: a mesa fica livre.
4. Em WhatsApp, escolha "Link do cardápio": a mensagem pronta traz o link com `?origem=whatsapp`.
5. QR Code: marque "Li o aviso…", toque "Conectar por QR Code" e leia o código com o celular de teste. O trilho do Caixa mostra "WhatsApp conectado".
6. Do celular de outra pessoa, mande "oi" para o número de teste: a mensagem aparece em Mensagens e, com a resposta automática ligada, volta o link do cardápio.

## Revisão independente

Subagente com as três perguntas da cadência, sobre os commits da fase (H70 a H74, H95 a H98, f75b315 e "Liberar mesa"), só leitura.

| Pergunta | Resposta | O que foi feito |
|---|---|---|
| Há critério de aceite sem teste real? | Nenhum CA totalmente sem teste; quatro lacunas parciais. (1) H98 CA4: o intervalo "variável" não tinha teste. (2) H97 CA3: o trilho só aparecia no navegador com "esperando o QR Code". (3) H95 CA2: a escuta só em 127.0.0.1 não tinha teste. (4) H73 CA1 e CA2: as funções de divisão em `src/mesas.rs` não são usadas pela produção; a divisão real está na tela e é protegida pelo e2e. | (1) `fila_respeita_intervalo_limite_e_validade` mede a espera em três envios: todas entre 4 e 9 s, e diferentes entre si. (2) O e2e muda o serviço falso para "reconectando" e confere o trilho. (3) Teste `servico_escuta_so_no_endereco_local`. (4) `dividir_por_item` apagada; `dividir_igual` fica como a regra de referência que a tela copia. |
| Há teste enfraquecido, pulado ou que não verifica nada? | Nada pulado. O commit f75b315 mudou a regra do H98 CA3 (envio só a quem escreveu em 24 horas) sem decisão e sem teste da janela. Rigor: `limite_do_webhook_e_por_loja` usava `assert_ne!(status, 429)`, que passava até com 500; `nao_existe_envio_em_massa` só lia duas pastas. | D-66 escrita; plano, RF-17 CA10 e arquitetura alinhados. Teste com conversa de 25 horas que não libera o envio. O limite confere 403 exato da outra loja. A varredura desce por todo `src/`. |
| Há tabela de loja sem `tenant_id`, sem RLS forçada ou fora do teste de cruzamento? | Não. `mesas`, `comandas`, `pedidos_whatsapp`, `mensagens_whatsapp` e `fila_whatsapp` têm `tenant_id NOT NULL`, RLS forçada e estão em `TABELAS`. A sessão do WhatsApp fica cifrada no serviço, não no banco. | — |

Fora das três perguntas:
- A suíte completa do fechamento da F10 achou duas quebras desta fase: o cliente do serviço estava em `src/adapters`, onde só ficam interfaces e provedores falsos (D-67), e o teste do 403 da Configuração pegava a prop `auth.modulos`, que a H70 pôs em todas as páginas. Corrigidas em `1844c6f`.
- A revisão conjunta das F10, F11 e F14 (antes desta) achou a fila do WhatsApp sem agendamento, dinheiro abaixo da parte aceito na mesa, mesa sem pendência presa e o webhook sem limite por loja. Corrigidos nos commits das 18:27 às 18:36.

## Critério de aceite × teste

`i` = `tests/integracao/*.rs`, `e2e` = `e2e/*.spec.ts`, `svc` = `servicos/whatsapp/test/servico.test.ts`.

| CA | Teste |
|---|---|
| H70 CA1 | i `mesas.rs` `loja_cadastra_mesas_e_o_mapa_mostra_livre_ou_ocupada`; e2e `mesas.spec.ts` "H70 e H71" |
| H70 CA2 | i `mesas.rs` `mesa_ocupada_nao_abre_de_novo_e_modulo_desligado_recusa` |
| H71 CA1, CA2 | i `mesas.rs` `garcom_lanca_itens_e_a_cozinha_recebe`; e2e "H70 e H71" (390x844, Cozinha) |
| H72 CA1 | i `mesas.rs` `comanda_da_mesa_ou_da_pessoa`; e2e "H72 e H73" |
| H73 CA1, CA2 | e2e "H72 e H73" (4,68 / 4,66 / 4,66; por item; por pessoa) |
| H73 CA3 | i `mesas.rs` `conta_paga_em_partes_libera_a_mesa`; e2e "H72 e H73" |
| Liberar mesa | i `mesas.rs` `mesa_sem_pendencia_e_liberada` |
| C-010 (pré-conta) | i `mesas.rs` `pre_conta_sai_so_com_o_documento_ativo` |
| H74 CA1 a CA4 | i `whatsapp.rs` `modo_desligado_recusa_pedido_externo`, `modo_manual_lanca_no_pdv_com_canal_whatsapp`, `modo_link_manda_o_cardapio_e_o_pedido_entra_como_whatsapp`, `integracao_cria_pedido_e_falha_fica_pendente`; e2e `whatsapp.spec.ts` "H74 e H98" |
| H95 CA1 | svc "abre a sessão com QR Code…", "envia uma mensagem…sem lote" |
| H95 CA2 | svc "recusa chamada sem o segredo compartilhado"; i `servico_escuta_so_no_endereco_local` |
| H95 CA3 a CA5 | svc "sessão fica cifrada…", "sessão corrompida…", "reconecta com espera crescente…", "repassa a mensagem…assinada", "webhook que responde 429…" |
| H96 CA1 a CA3 | i `modo_qr_code_envia_pelo_servico_local`, `mensagem_do_servico_por_qr_code_aparece_ligada_ao_cliente` |
| H96 CA4 | i `cruzamento_lojas` (`mensagens_whatsapp` em `TABELAS`) |
| H96 CA5 | i `mensagens_vencidas_sao_apagadas` |
| H97 CA1, CA2 | i `proprietario_conecta_por_qr_code_depois_do_aviso`; e2e "H97" |
| H97 CA3 | e2e "H97" (QR, "esperando o QR Code" e "reconectando" no trilho); i `queda_do_qr_code_avisa_e_nao_trava_pedido` |
| H97 CA4 | i `queda_do_qr_code_avisa_e_nao_trava_pedido`; e2e "H97" (serviço fora) |
| H98 CA1 | i `resposta_automatica_manda_o_link_uma_vez`; e2e "H74 e H98" |
| H98 CA2 | i `aviso_de_status_so_para_o_cliente_do_pedido` |
| H98 CA3 | i `telefone_do_cardapio_sem_conversa_nao_recebe_aviso` (sem conversa e com conversa de 25 horas), `nao_existe_envio_em_massa`, `limite_do_webhook_e_por_loja` |
| H98 CA4, CA5 | i `fila_respeita_intervalo_limite_e_validade` (intervalo de 4 a 9 s e variável, limite por minuto, vencida não sai) |

## Tempo por história

Medido pelos horários dos commits (`git log`), do commit anterior ao da história.

| História | Commit | Minutos |
|---|---|---|
| H70 | 14:45 | 5 |
| H71 e H72 | 14:50 | 5 |
| H73 | 14:54 | 4 |
| H74 | 15:03 | 9 |
| H95 | 15:10 | 7 |
| H96 | 15:16 | 6 |
| H97 | 15:24 | 8 |
| H98 | 15:32 | 8 |

São 9 histórias em 52 minutos de commit a commit, cerca de 6 minutos por história. O fechamento (revisão, correções e suíte) correu do commit da tag `fase-10` (19:03) ao da `fase-11` (19:11).

## Checklist de interface

- [x] Mapa de mesas com o estado escrito, não só pela cor.
- [x] Página da mesa usável no celular (390x844) pelo garçom.
- [x] Aviso da conexão não oficial antes de conectar, com aceite explícito.
- [x] Estado do WhatsApp no trilho, em texto.
- [x] Serviço fora do ar avisa e não trava a loja.

Capturas:

| Tela | Claro, computador | Escuro, celular |
|---|---|---|
| Mesas | ![](telas/mesas-claro-computador.png) | ![](telas/mesas-escuro-celular.png) |
| WhatsApp | ![](telas/whatsapp-claro-computador.png) | ![](telas/whatsapp-escuro-celular.png) |

## Problemas conhecidos e replanejamento

- **QR Code de verdade.** Os testes usam a conexão simulada e um serviço falso. Ler o QR Code com um celular real depende do número de teste do usuário.
- **Cliente do cardápio sem conversa (D-66).** Não recebe aviso no WhatsApp. É a leitura aplicada ao RF-17 CA10, a aprovar.
- **Pix na mesa.** Ainda não: dinheiro e cartão.
- **Erro de uma loja na fila.** `enviar_filas` segue para a próxima loja quando uma falha (registra no log); não há teste que force esse erro, porque a falha de envio já é tratada dentro da loja.
- **Garçom sem internet.** O lançamento na mesa exige conexão.

## Fechamento

Revisão, correções e suíte entre os commits das tags `fase-10` (19:03) e `fase-11` (19:11). A suíte passou na primeira rodada.

## Saída da suíte completa

Comando: `scripts/suite.sh`, em 2026-12-09 às 19:11. Resultado em 310 s:

| Etapa | Tempo |
|---|---|
| `cargo fmt --check` | 1 s |
| compilação dos testes Rust | 2 s |
| testes Rust | 27 s |
| verificação de tipos do frontend | 5 s |
| lint e formatação do frontend | 3 s |
| serviço de WhatsApp: tipos e testes | 9 s |
| build do Vite | 8 s |
| testes de navegador (Playwright) | 255 s |

Testes passando:
- **Rust:** 309 (60 de unidade e 249 de integração). Saiu um teste de unidade (`dividir_por_item`, função sem uso) e entrou um de integração (escuta local do serviço).
- **Serviço de WhatsApp (Node):** 8.
- **Navegador:** 106.

O navegador segue acima de 4 minutos; a redução para cerca de 2 minutos vem depois do fechamento da F14.
