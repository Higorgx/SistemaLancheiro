# Rotas e páginas — Sistema Lancheiro

Referente ao PRD v1.1 · Arquitetura 0.2 (revisão de 2026-12-07)

O que liga backend e frontend: cada rota entrega uma página Inertia e props tipadas ou executa uma ação validada no Rust.

## Convenções

| Assunto | Decisão |
|---|---|
| Datas e fuso | UTC no banco; exibição no fuso da loja; timestamp ISO nos logs |
| Valores monetários | inteiro em centavos no banco e `Decimal` para cálculo fiscal quando necessário; BRL na interface |
| Paginação | `page`, `per_page`, `total`, `last_page`, itens serializados; padrão 25 itens |
| Erros de validação | Inertia recebe `errors` por campo e mantém somente a entrada segura |
| Mensagens de ação | flash `success`, `warning` ou `error`; sem detalhe interno |
| Dados compartilhados | usuário autenticado, lojas vinculadas, tenant ativo e permissões úteis |
| Nomes de páginas | PascalCase por área: `PDV/Index`, `Produtos/Index` |
| Sem autenticação | redirect para login para navegador; 401 para consumidor JSON |
| Sem permissão | 403, sem confirmação do recurso; dados da outra loja chegam como não encontrado ou proibido |

## Fase 0 — Fundação e prova técnica

Objetivo da fase: projeto real com login, contexto de loja com RLS, PWA com o PDV abrindo sem servidor, canal de tempo real por loja, fila de impressão com agente simulado, adaptadores com provedor falso e sincronização idempotente.

Tipos TypeScript em `resources/js/types/` (dados compartilhados em `inertia.d.ts`), escritos à mão com os mesmos nomes de campo das structs Rust.

Dados compartilhados (todas as páginas autenticadas): `auth.usuario { id, nome, email }`, `auth.loja { id, nome, public_id } | null`, `auth.caixa: string | null` (caixa em uso, a partir da Fase 5), `auth.lojas: { id, nome }[]`, `auth.perfil: { chave, nome } | null` (perfil na loja ativa; a chave filtra o menu, H99), `auth.permissoes: string[]`, `status`. Aviso rápido por `inertia::flash("aviso", texto)`, mostrado pelo evento `flash` do Inertia.

### Rotas de página da fase 0

Situação: todas as rotas de página da fase 0 existem desde a H09. `/` e `/pdv` exigem login e loja ativa com vínculo ativo, conferido a cada requisição (middleware `exigir_loja`); sem loja escolhida vão para `/lojas`. `Painel/Index` recebe `hoje { vendas, pedidos, caixa_aberto }` (zerados até a F4/F5) e, adiado (`inertia::defer`), `situacao { impressora_configurada, falhas_de_impressao }`. Páginas usam layout persistente: `Painel/Index` na moldura Retaguarda, `PDV/Index` na moldura Operação (D-19). Página de erro (`Error`) em português para 403, 404, 419, 429, 503 e 500. `auth.permissoes` entra na Fase 2.

| Método e caminho | Handler | Página | Props tipadas | Perfis | Requisitos |
|---|---|---|---|---|---|
| GET `/login` | sessions::create | Auth/Login | `status: string \| null` | público | RNF-12 |
| GET `/` | painel::index | Painel/Index | `hoje`, `situacao` (adiada) e compartilhadas | P-01 a P-04 | RN-01 |
| GET `/pdv` | pdv::index | PDV/Index | compartilhadas (o trilho lê `auth.loja`, `auth.caixa` e `auth.usuario`); 403 para o Contador | P-01, P-02, P-03 | RF-23, RNF-15, RNF-16, matriz |
| GET `/lojas` | lojas_ativas::index | Lojas/Escolher | `lojas: { id: number; nome: string }[]` | usuário com vínculo | RN-01 |

### Rotas de ação da fase 0

| Método e caminho | Handler | Entrada validada | Sucesso | Erro esperado | Requisitos |
|---|---|---|---|---|---|
| POST `/login` | sessions::store | email, password | sessão criada, redirect `/` | erro de campo em `email`; 429 após 5 falhas por minuto | RNF-12 |
| POST `/logout` | sessions::destroy | sessão | sessão encerrada, redirect `/login` | — | RNF-12 |
| POST `/lojas/ativa` | lojas_ativas::store | loja_id | loja ativa trocada, aviso "Loja trocada para …", redirect `/` | 404 para loja sem vínculo | RN-01 |
| POST `/sync/eventos` (JSON) | sync_eventos::store | lote de eventos com UUID, tipo, aparelho, sequência, dados | estado por evento: `confirmado`, `conflito`, `rejeitado` | 401 sem sessão; 409 sem loja ativa; 403 evento de outra loja; 422 lote inválido | RF-23 |
| POST `/broadcasting/auth` | framework (canais em `src/routes/channels.rs`) | canal | autorizado | 403 canal de outra loja | RNF-14 |
| GET `/agente/documentos` (JSON, token do agente) | agente::documentos::index | — | documentos pendentes da loja do token | 401 token inválido | RF-18, RNF-06 |
| POST `/agente/documentos/{id}/resultado` (JSON, token do agente) | agente::resultados::store | `impresso` ou `falha` + motivo | estado do documento atualizado | 404 documento de outra loja | RF-06, RNF-06 |

## Fase 1 — Criar loja, login e configuração inicial

| Método e caminho | Handler | Página | Props tipadas | Perfis | Requisitos |
|---|---|---|---|---|---|
| GET `/cadastro` | cadastro::create | Cadastro/Create | nenhuma (os três modelos são fixos na página, D-27) | público | RF-01 |
| GET `/configuracoes` | configuracoes::edit | Configuracoes/Edit | `nome`, `telefone`, `modelo`, `modulos` (os modelos são fixos na página, como no cadastro) | P-01 | RF-01 |

| Método e caminho | Handler | Entrada validada | Sucesso | Erro esperado | Requisitos |
|---|---|---|---|---|---|
| POST `/cadastro` | cadastro::store | nome, email, password, loja, modelo | usuário, loja, perfis padrão e configuração do modelo criados; sessão aberta; redirect `/` | e-mail já cadastrado; modelo inválido; nenhuma linha criada em erro | RF-01 |
| PUT `/configuracoes` | configuracoes::update | nome da loja, telefone, módulos ativáveis | configuração salva | 403 para quem não é P-01 | RF-01 |
| POST `/configuracoes/modelo` | modelos_aplicados::store | modelo | configuração do modelo reaplicada sem duplicar dados | 403 para quem não é P-01 | RF-01 |

As fases seguintes acrescentam suas rotas aqui, na história que as cria.

Lacuna: as rotas das Fases 2 a 6 não foram registradas aqui; a fonte delas é `src/routes/web.rs` (registro retomado na Fase 7).

## Fase 7 — Cliente e correções de venda

| Rota | Handler | Entrada | Saída | Erros | Requisito |
|---|---|---|---|---|---|
| GET `/clientes` | clientes::index | — | página `Clientes/Index` com `clientes` (id, nome, telefone, documento) | 403 para quem não vende (contador) | RF-25 |
| POST `/clientes` | clientes::store | nome, telefone, documento opcional | cliente salvo só com os dígitos; redirect `/clientes` | nome ou telefone vazio; telefone, CPF ou CNPJ inválido (erro no campo); 403 para o contador | RF-25 |
| GET `/clientes/{cliente}` | clientes::show | — | página `Clientes/Show` com `cliente`, `enderecos` (id, logradouro, numero, bairro, cidade, referencia) e `compras` (id, numero, total_centavos, criada_no_aparelho_em; quem não tem `vendas_ver_todas` vê só as próprias) | 404 para cliente de outra loja; 403 para o contador | RF-25 |
| POST `/clientes/{cliente}/enderecos` | enderecos_de_cliente::store | logradouro, numero, bairro, cidade, referencia opcional | endereço salvo; redirect `/clientes/{cliente}` | campo obrigatório vazio (erro no campo); 404 para cliente de outra loja; 403 para o contador | RF-25 |
| PUT `/clientes/{cliente}/telefones` | telefones_do_cliente::update | telefone, telefone_2 e telefone_3 opcionais, principal (1, 2 ou 3) | telefones salvos, o principal em `clientes.telefone`; redirect `/clientes/{cliente}` | número inválido ou repetido (erro no campo); principal em branco; 404 para cliente de outra loja; 403 para o contador | H170 |
| DELETE `/clientes/{cliente}` | clientes::destroy | — | dados do cliente anonimizados (nome, telefone, documento, endereços), vendas mantidas, auditoria `cliente_dados_excluidos`; redirect `/clientes` | 403 para quem não é Proprietário; 404 para cliente de outra loja ou já excluído | RNF-10, RF-25 |
| GET `/clientes/{cliente}/exportacao` | exportacoes_de_cliente::show | — | download `cliente-{id}.json` (cliente, enderecos, compras com itens, exportado_em); auditoria `cliente_dados_exportados` | 403 para quem não é Proprietário; 404 para cliente de outra loja ou já excluído | RNF-10, RF-25 |
| GET `/vendas` | vendas::index | — | página `Vendas/Index` com `vendas` (id, numero, total_centavos, situacao, vendedor, criada_no_aparelho_em, revisao; as 50 últimas; quem não tem `vendas_ver_todas` vê só as próprias), `venda` nulo, `autoriza_sozinho` e `conflitos` (eventos em conflito da loja: id, tipo, usuario, aparelho, criado_no_aparelho_em, motivo; nulo para quem não é Gerente nem Proprietário, H61) | 403 para quem não vende (contador) | RF-24 |
| GET `/vendas/{venda}` | vendas::show | — | mesma página com `venda` (itens com `devolvidos`, pagamentos com `desfeito`, saídas do caixa) | 404 para venda de outra loja ou, para o vendedor, de outra pessoa | RF-24 |
| POST `/vendas/{venda}/correcoes` | correcoes_de_venda::store | acao (cancelamento, estorno, devolucao, reabertura), motivo, email e senha de quem autoriza (só para quem não é Gerente nem Proprietário), itens [{item_id, quantidade}] na devolução | correção, auditoria com `valor_anterior` e saídas do caixa numa transação; redirect `/vendas/{venda}` | motivo vazio; autorização recusada (erro em `email`); venda já revertida, devolução acima do restante, caixa já fechado, Pix não confirmado (erro em `acao`); 404; 403 para o contador | RF-24, RN-03 |
| GET `/insumos` | insumos::index | — | página `Insumos/Index` com `insumos` (id, nome, unidade, custo_medio_centavos, saldo_milesimos, minimo_milesimos), `insuficientes` (ids dos insumos com saldo negativo, H55), `abaixo_do_minimo` (ids com saldo de zero até abaixo do mínimo, H58), `regra` (avisar ou bloquear), `pode_editar` e `pode_configurar` | 403 para quem não tem `estoque_ver` | RF-13 |
| POST `/insumos` | insumos::store | nome, unidade (un, kg, g, l, ml), minimo (texto com até três casas) | insumo com saldo e custo médio zerados; redirect `/insumos` | nome vazio ou repetido na loja, unidade fora da lista, mínimo inválido; 403 sem `estoque_editar` | RF-13 |
| PUT `/insumos/{insumo}` | insumos::update | nome, minimo | nome e mínimo novos (unidade não muda, D-46) | mesmos erros do cadastro; 404 para insumo de outra loja | RF-13 |
| GET `/insumos/{insumo}` | insumos::show | — | página `Insumos/Show` com `insumo`, `movimentos` (id, tipo, quantidade_milesimos com sinal, saldo_anterior_milesimos, motivo, venda, usuario, quando; os 50 últimos) e `pode_editar` | 403 sem `estoque_ver`; 404 para insumo de outra loja | RF-13 |
| POST `/insumos/{insumo}/perdas` | perdas::store | quantidade, motivo | movimento `perda` com quantidade, saldo anterior, motivo e usuário; redirect `/insumos/{insumo}` | quantidade zero, inválida ou acima do saldo (erro em `quantidade`), motivo vazio; 403 sem `estoque_editar`; 404 para insumo de outra loja | RF-13 |
| POST `/insumos/{insumo}/ajustes` | ajustes_de_estoque::store | saldo (novo), motivo | movimento `ajuste` com saldo anterior, diferença, motivo e usuário; redirect `/insumos/{insumo}` | saldo igual ao atual ou inválido (erro em `saldo`), motivo vazio; 403 sem `estoque_editar`; 404 | RF-13 |
| GET `/inventarios` | inventarios::index | — | página `Inventarios/Index` com `inventarios` (id, usuario, aberto_em, concluido_por, concluido_em, contados, itens; os 50 últimos) e `pode_editar` | 403 sem `estoque_ver` | RF-13 |
| POST `/inventarios` | inventarios::store | — | inventário aberto com todos os insumos da loja; se já há um aberto, leva a ele; redirect `/inventarios/{inventario}` | 403 sem `estoque_editar` | RF-13 |
| GET `/inventarios/{inventario}` | inventarios::show | — | página `Inventarios/Show` com `inventario` e `itens` (id, insumo, unidade, saldo_milesimos de agora ou da conclusão, contado_milesimos, diferenca_milesimos) | 403 sem `estoque_ver`; 404 para inventário de outra loja | RF-13 |
| PUT `/inventarios/{inventario}` | inventarios::update | itens [{item_id, contado}] (vazio: não contado) | contagem salva, saldo sem mudar; redirect `/inventarios/{inventario}` | quantidade inválida, item de outro inventário, inventário concluído (erro em `itens`); 403; 404 | RF-13 |
| POST `/inventarios/{inventario}/conclusao` | conclusoes_de_inventario::store | — | para cada insumo contado: saldo do sistema, diferença e movimento `inventario`; inventário concluído | nenhum insumo contado ou já concluído (erro em `inventario`); 403; 404 | RF-13 |
| PUT `/regra-de-estoque` | regra_de_estoque::update | regra (avisar, bloquear) | regra da loja para venda com internet sem estoque; redirect `/insumos` | regra fora das duas (erro em `regra`); 403 para quem não é Proprietário | RF-13 |
| POST `/estoque/conferencia` | conferencias_de_estoque::store | itens [{produto_id, quantidade, opcoes}] | JSON `{ regra, faltas: [{ insumo, unidade, falta_milesimos }] }` pela ficha do produto, das opções e do combo | 403 para quem não vende | RF-13 |
| PUT `/produtos/{produto}/ficha-tecnica` | fichas_tecnicas::update | itens [{insumo_id, quantidade}] | ficha do produto trocada inteira; redirect `/produtos/{produto}/edit` (a página recebe `fichas`, `insumos` e `pode_editar_ficha`) | quantidade zero ou inválida, insumo repetido ou de outra loja (erro em `itens`); 404 para produto de outra loja; 403 sem `estoque_editar` | RF-13 |
| PUT `/opcoes/{opcao}/ficha-tecnica` | fichas_tecnicas::update_da_opcao | itens [{insumo_id, quantidade}] | ficha da opção trocada inteira; redirect para a edição do produto da opção | mesmos erros da ficha do produto | RF-13 |
| GET `/fornecedores` | fornecedores::index | — | página `Fornecedores/Index` com `fornecedores` (id, nome, documento só com dígitos ou nulo, contato) | 403 para quem não tem `estoque_editar` (vendedor e contador) | RF-12 |
| POST `/fornecedores` | fornecedores::store | nome, documento (CPF ou CNPJ, opcional), contato | fornecedor da loja; redirect `/fornecedores` | nome vazio ou repetido na loja, documento inválido, contato vazio; 403 sem `estoque_editar` | RF-12 |
| PUT `/fornecedores/{fornecedor}` | fornecedores::update | nome, documento, contato | dados novos; documento vazio apaga o documento | mesmos erros do cadastro; 404 para fornecedor de outra loja | RF-12 |
| GET `/compras` | compras::index | — | página `Compras/Index` com `compras` (id, fornecedor, usuario, total_centavos, recebida_em, itens com insumo, unidade, quantidade_milesimos e custo_unitario_centavos; as 50 últimas), `fornecedores` (id, nome) e `insumos` (id, nome, unidade) | 403 para quem não tem `estoque_editar` (vendedor e contador) | RF-12 |
| POST `/compras` | compras::store | fornecedor_id, itens [{insumo_id, quantidade, custo_unitario_centavos}] | compra confirmada: cada item soma ao saldo e recalcula o custo médio ponderado, com saldo e custo anteriores no item, numa transação (D-48); redirect `/compras` | lista vazia, quantidade ou custo menor ou igual a zero, custo ausente, insumo de outra loja (erro em `itens`); fornecedor de outra loja (erro em `fornecedor_id`); 403 sem `estoque_editar` | RF-12 |

## API JSON para consumidores externos

Não existe API JSON pública. Inertia atende as telas. As rotas JSON técnicas são só as da D-03: sincronização do PDV (`/sync/*`), agente de impressão (`/agente/*`) e, na Fase 12, webhooks.

Exceções futuras:
- Webhook Pix será endpoint HTTP externo assinado, mas não será contrato público para browser/app;
- consumidor fiscal usa SDK/HTTP no adaptador interno;
- iFood e apps futuros ficam fora do MVP e precisam OpenAPI própria quando forem aprovados.

## Histórico

| Data | Rota ou página | Mudança | História |
|---|---|---|---|
| 2026-12-07 | Documento inicial | Arquitetura do MVP registrada | antes da fase 0 |
| 2026-12-07 | Recorte por fase 0 e fase 1 | Documento refeito para Gate 4 com foco em props tipadas e ações mínimas | Etapa A |
| 2026-12-07 | Fases 0 e 1 | Reescritas conforme as fases do PRD 1.1 (fundação; criar loja) | Gate 4 |
| 2026-12-08 | `/clientes` | Cadastro e lista de clientes | H47 |
| 2026-12-08 | `/clientes/{cliente}` | Página do cliente com vários endereços | H48 |
| 2026-12-08 | `/pdv`, `/clientes/{cliente}`, evento `venda_criada` | PDV recebe `clientes` e escolhe o cliente da venda (`cliente_id` no evento, rejeitado se não for da loja); página do cliente lista as compras | H49 |
| 2026-12-08 | `/clientes/{cliente}`, `/clientes/{cliente}/exportacao` | Proprietário exporta e exclui os dados do cliente (D-44); `pode_gerir_dados` na página do cliente | H50 |
| 2026-12-08 | `/vendas`, `/vendas/{venda}`, `/vendas/{venda}/correcoes` | Tela Vendas com cancelamento, estorno, devolução e reabertura no painel lateral de autorização (D-45); item Vendas no menu, grupo Operação | H51 |
| 2026-12-08 | `/insumos`, `/produtos/{produto}/ficha-tecnica`, `/opcoes/{opcao}/ficha-tecnica` | Cadastro de insumos e ficha técnica do produto e de cada opção na edição do produto (D-46); item Insumos no menu, grupo Estoque | H52 |
| 2026-12-08 | `/fornecedores` | Cadastro de fornecedores (D-47); item Fornecedores no menu, grupo Estoque | H53 |
| 2026-12-08 | `/compras` | Compra recebida com entrada de mercadoria e custo médio ponderado (D-48); item Compras no menu, grupo Estoque | H54 |
| 2026-12-08 | evento `venda_criada`, `/vendas/{venda}/correcoes`, `/insumos` | A venda baixa os insumos pela ficha; cancelamento e devolução revertem; `insuficientes` e aviso de estoque insuficiente na tela Insumos (D-49) | H55 |
| 2026-12-08 | `/insumos/{insumo}`, `/insumos/{insumo}/perdas`, `/insumos/{insumo}/ajustes` | Página do insumo com movimentos, perda e ajuste de saldo (D-50); nome do insumo na lista leva à página | H56 |
| 2026-12-08 | `/inventarios`, `/inventarios/{inventario}`, `/inventarios/{inventario}/conclusao` | Inventário com contagem salva aos poucos, diferença por item e ajuste ao concluir (D-51); item Inventário no menu, grupo Estoque | H57 |
| 2026-12-08 | `/insumos`, `/`, `/regra-de-estoque`, `/estoque/conferencia`, `/pdv` | Alerta de mínimo na tela Insumos e no Painel (`situacao.estoque_baixo`); regra avisar ou bloquear; PDV confere o estoque antes de receber, com internet (D-52) | H58 |
| 2026-12-08 | `/pdv` | PDV recebe `regra_de_estoque`; com bloquear, conferência com erro do servidor não deixa vender (revisão da Fase 8, D-52) | Fase 8 |
| 2026-12-08 | `/vendas`, evento `venda_criada`, `/sync/eventos` | Venda com catálogo antigo marcada para revisão (`revisao`); recusa por permissão fica em `conflito` e aparece em `conflitos` para Gerente e Proprietário (D-55) | H61 |
| 2026-12-08 | `/pdv`, `/impressoras`, evento `venda_criada` | PDV recebe `agente_local` (segredo, só com agente pareado) e Impressoras recebe `segredo_do_agente`; `venda_criada` aceita `comanda_local` (UUID da comanda impressa pelo agente sem servidor, D-56) | H62 |
| 2026-12-08 | `/contas` | Contas a pagar e a receber: lista por vencimento para Proprietário, Gerente e Contador; lançamento com parcelas mensais só para quem lança (`pode_lancar`); item Contas no menu, grupo Financeiro (D-90) | H84 |
| 2026-12-08 | `/contas`, `/contas/{conta}/baixas`, `/contas/{conta}/cancelamento` | Baixa parcial com saldo restante e recusa acima do saldo; cancelamento com motivo que mantém as baixas; `contas` traz `pago_centavos`, `motivo_do_cancelamento` e `baixas` (D-91) | H85 |
| 2026-12-09 | `/cardapio-digital`, `/cardapio/{loja}` | Proprietário e Gerente publicam o cardápio; link público e QR Code; o cardápio mostra só produtos disponíveis da loja (D-60) | H64 |
| 2026-12-09 | `/cardapio/{loja}` | Cliente monta o pedido com opções, adicionais, observação e combo; obrigatória incompleta não deixa adicionar | H65 |
| 2026-12-09 | `/cardapio/{loja}/pedidos`, `/cardapio/{loja}/pedidos/{pedido}` | Pedido público vira venda com canal `cardapio` e número `C{n}`, comanda na cozinha e página de acompanhamento; 10 por minuto por IP e 30 por loja (D-60) | H66 |
| 2026-12-09 | `/entrega`, `/taxas-por-bairro`, `/faixas-de-distancia`, `/cardapio/{loja}/taxa` | Regra da taxa de entrega (fixa, por bairro ou por distância em linha reta) e cotação pública; fora da área não confirma (D-61); item Entrega no menu | H67 |
| 2026-12-09 | `/entregadores`, `/entregas`, `/entregas/{venda}` | Entregadores, painel de entregas com estimativa e status (recebido, em preparo, saiu, entregue ou retirado); item Entregas no menu | H68 |
| 2026-12-09 | `/pdv`, evento `venda_criada` | Entrega no PDV pede cliente e endereço e cobra a taxa da regra ou digitada (`tipo_de_entrega`, `endereco_id`, `taxa_entrega_centavos`; prop `entrega`, D-62) | H69, C-014 |
| 2026-12-09 | `/impressoras` | Retirada sai com o pedido para retirada, no PDV e no cardápio (D-63) | C-010 |
| 2026-12-09 | `/mesas`, `/mesas/{mesa}/abertura`, `/mesas/{mesa}` | Mapa de mesas com Livre ou Ocupada escrito e valor em aberto; abrir cria a comanda da mesa; módulo desligado responde 404 e o item some do menu (`auth.modulos`, D-64) | H70 |
| 2026-12-09 | `/mesas/{mesa}`, `/comandas/{comanda}/lancamentos`, `/mesas/{mesa}/comandas` | Garçom lança itens com opções pelo celular (venda canal `mesa`, número `M{n}`); comanda por pessoa | H71, H72 |
| 2026-12-09 | `/mesas/{mesa}/pagamentos`, `/mesas/{mesa}/liberacao` | Conta dividida (igual, por item, por pessoa) recebida parte por parte no caixa do aparelho; dinheiro cobre a parte; mesa sem pendência libera (D-64) | H73 |
| 2026-12-09 | `/mesas/{mesa}/pre-conta` | Pré-conta impressa sob demanda, quando ativa no ponto (D-63) | C-010 |
| 2026-12-09 | `/whatsapp`, `/webhooks/whatsapp/{loja}`, `/pdv` | Modos desligado, manual, link, API oficial e QR Code; webhook assinado cria a venda ou deixa pendente com o motivo; 120 por minuto por loja e 1.200 por IP; marca "veio do WhatsApp" no PDV (D-65) | H74 |
| 2026-12-09 | `/whatsapp/mensagens` | Mensagens recebidas ligadas ao cliente pelo telefone, para quem vende | H96 |
| 2026-12-09 | `/whatsapp/conexao` | Proprietário conecta por QR Code depois do aviso aceito (na auditoria) e desconecta; estado no trilho da operação | H97 |
| 2026-12-09 | `/whatsapp/resposta` | Resposta automática com o link do cardápio, desligável; avisos de status só ao cliente do pedido; envio só a quem escreveu nas últimas 24 horas (D-66) | H98 |
| 2026-12-09 | `/fluxo-de-caixa`, `/despesas` | Fluxo de caixa por dia no período (vendas pelo pagamento, baixas de conta, despesas), com totais e saldo; despesa com categoria livre e sugestões, só para quem lança (D-92, D-93); item no grupo Financeiro | H86 |
| 2026-12-09 | `/relatorios/vendas` | Vendas por canal (válidas, canceladas, estornadas, devolvido) e por forma de pagamento; sem `vendas_ver_todas`, só as próprias (D-94) | H87 |
| 2026-12-09 | `/relatorios/caixa` | Fechamentos com registrado, conferido e diferença por forma, operador, horários e justificativa (D-94) | H88 |
| 2026-12-09 | `/relatorios/vendas`, `/relatorios/margem-do-gerente` | Receita, CMV e margem para quem tem `lucro_ver` e para o Gerente liberado pelo Proprietário, com auditoria (D-95) | H89 |
| 2026-12-09 | `/relatorios/exportacoes/{tipo}`, `/insumos` | CSV de vendas, caixa e contas para o contador (D-96); prop `exportar`; Contador lê o estoque | H90 |
| 2026-12-09 | `/impressoras/teste-bluetooth` | Teste da impressora Bluetooth do aparelho (Web Serial e Web Bluetooth), com o ESC/POS gerado no navegador em três páginas de código; aviso no iPhone e no iPad e em navegador sem Bluetooth (D-68) | H103 |
| 2026-12-09 | `/plataforma` | Administrador da plataforma vê todas as lojas; outros recebem 403; comando `admin:criar` | F15 (início) |
| 2026-12-09 | `/produtos/{produto}/foto` | Foto do produto (POST troca, DELETE remove) e campo "O que vai"; cardápio e cozinha mostram | Pedido do usuário |
| 2026-12-09 | `/cardapio/{loja}`, `/cardapio/{loja}/pedidos/{pedido}` | Forma de pagamento no pedido (Pix pela chave, cartão, dinheiro com troco) e QR Code do Pix no acompanhamento | Pedido do usuário |
| 2026-12-09 | `/mesas`, `/cardapio/{loja}?mesa=<código>` | QR Code por mesa; o pedido feito sentado entra na comanda da mesa | Pedido do usuário |
| 2026-12-09 | `GET /relatorios/tendencias` | Tendências para o dono: sacadas em frase, faturamento mês a mês, mapa dia × hora, produtos contra os 30 dias antes, canais e formas contra seis meses atrás, clientes frequentes que sumiram; exige `relatorios_ver` e `vendas_ver_todas` | Pedido do usuário |
| 2026-12-09 | `GET /entrega`, `PUT /entrega/tempos`, `GET /cardapio/{loja}/taxa` | Tempo de entrega = preparo médio (pedidos prontos em 30 dias, ou o informado) + deslocamento da faixa de km; perfis de trânsito (interior, cidade média, centro urbano) e tabela editável sem buraco; além da última faixa, bloqueia ou soma minutos por km. A cotação devolve `minutos: [mín, máx]` | Pedido do usuário |
| 2026-12-09 | `POST /cadastro`, `POST /lojas`, `PUT /configuracoes/endereco` | Endereço da loja obrigatório ao criar a loja (CEP, rua, número, bairro, cidade, UF); o CEP preenche o resto pelo ViaCEP e o endereço vira latitude e longitude pelo Nominatim, no navegador. A Configuração edita o endereço; a entrega mede a distância a partir dele | Pedido do usuário |
| 2026-12-09 | `GET /fornecedores/{fornecedor}` | Página do fornecedor: compras recebidas e último custo por insumo contra o anterior | H118 |
| 2026-12-09 | `GET /pdv?whatsapp=<id>` | Pedido pendente do WhatsApp aberto no PDV para conferir; a venda o marca como lançado, uma vez só | H119 |
| 2026-12-09 | `DELETE /cozinha/{pedido}/pronto` | Desfaz o "Pronto" nos primeiros 5 minutos; a cozinha mostra "Acabaram de sair" | H140 |
| 2026-12-09 | `GET /senhas` | Painel de senha para a TV: "Preparando" e "Pronto, pode retirar" (15 min), sem mesa e entrega; item no grupo Pedidos | H141 |
| 2026-12-09 | `GET` e `PUT /entregador/{loja}/{entrega}` | Link do entregador, sem login: endereço, mapa, telefone, valor a cobrar, "Saí" e "Entreguei"; troca quando muda o entregador; terminado, não mostra o pedido. 30 por minuto | H142 |
| 2026-12-09 | `PUT /cardapio-digital/horarios`, `POST` e `DELETE /cardapio-digital/pausa`, `GET /cardapio/{loja}` | Horário por dia da semana e pausa de pedidos (30 min, 1 h, até retomar), com `produtos_editar`; o cardápio recebe `funcionamento {aberto, texto}` e, fechado, não confirma; a mesa não segue o horário | H120 |
| 2026-12-09 | `PUT /entrega`, `GET /cardapio/{loja}` | Pedido mínimo da entrega (`pedido_minimo_centavos`); o cardápio recebe `entrega.minimo_centavos`, mostra quanto falta e o servidor recusa a entrega abaixo dele | H121 |
| 2026-12-09 | `POST /cardapio/{loja}/chamados`, `DELETE /mesas/{mesa}/chamado` | Pelo QR da mesa, sem login, "Chamar garçom" e "Pedir a conta" (10 por minuto); a tela Mesas recebe pelo canal `loja.{id}.mesas`, mostra o selo escrito e "Atendido" limpa | H122 |
| 2026-12-09 | `PUT /mesas/taxa-de-servico`, `POST` e `DELETE /comandas/{comanda}/recusa-da-taxa`, `GET /mesas/{mesa}` | Taxa de serviço da mesa: o Proprietário escolhe a porcentagem (0 a 30, zero desliga); a conta mostra a taxa separada; "Cliente não aceita a taxa" tira daquela comanda antes de receber, "Cobrar a taxa" volta | H125 |
| 2026-12-10 | `GET /cardapio/{loja}` | Prévia do link (Open Graph): nome da loja, situação agora e banner, logo ou foto de produto | H123 |
| 2026-12-10 | `GET /cardapio/{loja}?de_novo=1`, `GET /cardapio/{loja}/pedidos/{pedido}` | "Pedir de novo" no acompanhamento: refaz o último pedido do aparelho com o cardápio de agora e avisa o que saiu | H124 |
| 2026-12-10 | `PUT /cardapio-digital/limites`, `POST /cardapio/{loja}/pedidos` | Limites de pedido escolhidos pela loja (por aparelho 5 a 30, na loja 10 a 120 por minuto), com `configuracao`; teto de 30 por IP na rota; o pedido sem login fica com a pessoa técnica "Cardápio online", que não entra e não aparece em Usuários | H147 |
| 2026-12-10 | `POST /contas`, `GET /contas`, `GET /fornecedores/{fornecedor}` | Conta a pagar pode apontar para um fornecedor cadastrado (sem texto, leva o nome dele; só em conta a pagar); a compra a prazo já nasce ligada; a página do fornecedor mostra as contas em aberto e o total devido, para quem vê o financeiro | H148 |
| 2026-12-10 | `POST /cardapio/{loja}/pedidos`, `GET /cardapio/{loja}` | Celular com DDD no pedido (na entrega, o do endereço; na retirada, opcional); o status vai pelo WhatsApp a quem já tem histórico com a loja: conversa guardada ou cliente cadastrado com outra compra | H149 |
| 2026-12-10 | `/plataforma`, `/plataforma/seguranca`, `/plataforma/equipe`, `PUT /plataforma/equipe/{pessoa}`, `/plataforma/auditoria` | Painel com moldura própria; segundo fator obrigatório; equipe com papéis (dono da plataforma, financeiro, suporte), incluir, trocar papel e desativar com motivo; auditoria só de leitura; prop `auth.plataforma` (D-105) | H150 |
| 2026-12-10 | `/plataforma`, `/plataforma/lojas/{loja}` | Lista com busca por nome ou cidade, filtro de saúde, último pedido; ficha com uso dos 30 dias (gráfico e tabela), pessoas e perfis, integrações e ações da plataforma; retrato de uso agendado (D-106) | H151 |
| 2026-12-10 | `PUT /configuracoes/taxa-de-servico` (era `PUT /mesas/taxa-de-servico`), `GET /configuracoes` (prop `taxa_de_servico`), `GET /mesas` (sem a prop) | Taxa de serviço sai da tela de Mesas e vai para Configurações, junto com as outras parametrizações; aparece com o módulo Mesas ligado | Pedido do usuário |
| 2026-12-10 | `/plataforma/planos`, `PUT /plataforma/planos/{plano}`, `PUT /plataforma/interruptores/{chave}`, `POST /plataforma/lojas/{loja}/excecoes`, `/configuracoes` (prop `bloqueios`), `POST /convites` | Planos com funcionalidades e limite de pessoas; interruptor geral; exceção por loja com prazo; Configuração mostra o motivo do bloqueio; convite recusado no limite do plano; filtros por plano e assinatura na lista (D-107) | H152 |
| 2026-12-10 | `PUT /plataforma/lojas/{loja}/plano`, `POST /webhooks/cobranca` | Troca de plano pelo provedor de cobrança, com motivo; webhook de cobrança com token, idempotente pelo id do evento; loja nova em teste de 14 dias no Completo (D-108) | H153 |
| 2026-12-10 | `PUT /configuracoes/abertura`, `POST` e `DELETE /abertura`, `PUT /cardapio-digital/horarios` e pausa (voltam para a página de origem), `GET /configuracoes` (props `abertura` e `horarios`), prop compartilhada `funcionamento` | Modo de abertura automático ou manual em Configurações, com dias e horários; seletor da situação da loja no topo e no trilho da operação, com confirmação | H180 |
| 2026-12-10 | `GET` e `PUT /assinatura`, prop compartilhada `auth.assinatura {estado, faixa}`, `GET /cardapio/{loja}` (410 na loja suspensa) | Tela Assinatura da loja (plano, cobranças, troca de plano com confirmação); faixa do teste, do atraso e da restrição; restrita só lê na retaguarda; suspensa só abre a assinatura e a exportação | H154 |
| 2026-12-10 | `POST /plataforma/lojas/{loja}/suporte`, `DELETE /suporte`, prop compartilhada `auth.suporte {loja, ate}` | Sessão de suporte só leitura por 30 minutos, com motivo, faixa e encerramento; telas com dado de cliente fechadas | H155 |
| 2026-12-10 | `POST /plataforma/lojas/{loja}/extensoes-de-teste`, `/suspensao`, `/reativacao`, `/pagamentos-por-fora`; `GET /plataforma/lojas/{loja}` (assinatura com `dias_estendidos` e `cobrancas_abertas`) | Ações controladas na ficha, por papel, com motivo e auditoria nos dois lados | H156 |
| 2026-12-10 | `GET /plataforma/visao-geral`, `GET /plataforma?estado=` | Visão geral com lojas por estado, receita, conversão do teste, paradas e inadimplência; o suporte não vê valores | H157 |
| 2026-12-10 | `GET` e `POST /plataforma/comunicados`, `DELETE /plataforma/comunicados/{comunicado}`, prop compartilhada `auth.comunicados` | Comunicados para todas as lojas ou por plano, com início e fim; faixa na retaguarda | H158 |
