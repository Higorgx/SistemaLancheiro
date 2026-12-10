# Ideias e polimento

Data: 2026-12-09. Pedido do usuário: uma geral de funcionalidades legais e de polimento.

Como foi feito: duas análises só de leitura, uma da interface (código e capturas de `docs/relatorios/telas/`) e outra de funcionalidades (requisitos, plano, código e banco). Cada item foi conferido no código; nada é suposição. Nada foi construído: é uma lista para você escolher.

Esforço: **P** até meio dia; **M** 1 a 2 dias; **G** mais. Risco marcado quando toca dinheiro, dados pessoais ou isolamento entre lojas.

## Resumo

- **Mais grave:** a tela Vendas mostra só as 50 vendas mais recentes, sem busca (`src/http/handlers/vendas.rs:99`). Num dia cheio, a venda de ontem some e não dá para cancelar nem reimprimir.
- **Seu exemplo (conversas do WhatsApp e cadastro rápido de cliente)** é o item 1 da Parte 1. O banco já tem o necessário; é trabalho de tela e de uma consulta.
- **Polimento que o operador sente na hora:** F9 que não faz nada no cartão e no Pix, quantidade que não muda no PDV, cozinha sem som quando chega pedido, troco que aparece tarde.
- **Primeira leva sugerida** (cerca de 3 dias, sem migração obrigatória): Parte 1 itens 1, 2, 3 e 6; Parte 2 itens 1, 3, 4, 5, 8 e 9.

## Parte 1 — Ligar o que já existe

O sistema guarda os dados, mas uma tela não leva à ação natural na outra.

| # | Ideia | Para quem | O que resolve | Esforço | Risco |
|---|---|---|---|---|---|
| 1 | **Conversas do WhatsApp por número e "Cadastrar cliente"** | Operador | Mensagens do mesmo cliente espalhadas; número desconhecido não leva a cadastro | M | Dados pessoais (mínimos) |
| 2 | Busca em Vendas, Clientes e no cliente do PDV | Operador, gerente | Venda antiga some (limite de 50); cliente escolhido num `<select>` com todos | P a M | — |
| 3 | Cliente, venda e PDV ligados | Operador | "Pedido N" na ficha do cliente é texto sem link; não há "Nova venda" a partir do cliente | P | — |
| 4 | Cadastro rápido de cliente e endereço dentro do PDV | Operador do delivery por telefone | Hoje o PDV manda sair para Clientes e o pedido montado se perde | M | — |
| 5 | Pedido do cardápio ligado ao cliente; "Cadastrar cliente" nas Entregas | Dono, operador | Pedido do cardápio não entra no histórico do cliente | M | Dados pessoais (telefone não é único) |
| 6 | Entregas: endereço abre no mapa, telefone abre no WhatsApp | Entregador, operador | Copiar e colar em outro app | P | — |
| 7 | Estoque baixo leva à compra já preenchida | Dono, gerente | O aviso de mínimo só leva à lista de insumos | P | — |
| 8 | Pedido pendente do WhatsApp lançado no PDV sem redigitar | Operador | O pendente nunca sai da lista e é redigitado | M | Dinheiro (item casado pelo nome) |
| 9 | Compra a prazo gera a conta a pagar | Dono | Dívida com fornecedor some do fluxo de caixa | M | Dinheiro (contar duas vezes) |
| 10 | Acerto do entregador no fim do dia | Dono | Taxas por motoboy somadas no papel | P | Dinheiro |
| 11 | Fornecedor com histórico de compras e preço por insumo | Dono | Negociar sem saber quanto pagou da última vez | P a M | — |

### 1. Conversas do WhatsApp por número e "Cadastrar cliente" (seu exemplo)

Hoje `WhatsApp/Mensagens.tsx` mostra uma lista corrida das últimas 200 mensagens. Com cliente cadastrado, aparece o nome com link; sem, só o número.

O que construir:
- **Conversas:** agrupar por telefone, a conversa com a mensagem mais recente no topo, com o trecho da última e quantas são. À esquerda as conversas, à direita a conversa aberta (`?telefone=`). Opcional: mostrar na conversa também o que a loja enviou (`fila_whatsapp` com estado `enviada`).
- **Cadastrar cliente:** no número sem cadastro, um formulário com nome e o telefone já preenchido, que usa o `POST /clientes` que já existe e volta para a conversa.
- **Mensagens antigas:** ao cadastrar, ligar ao cliente novo as mensagens antigas daquele número. Sem isso, a conversa continua "sem cadastro" até chegar outra mensagem.
- **Número que já tem cliente:** mostra o link, não o formulário (o telefone não é único no cadastro).
- **Testes:** agrupamento, cadastro que liga as mensagens antigas, e a loja B não vê as conversas da loja A.

Cuidados: cliente anonimizado (LGPD) não volta a ser ligado. Mensagens e Clientes já pedem a mesma permissão, então ninguém ganha acesso novo.

### Detalhes dos outros

- **2.** `?busca=` por número, nome ou telefone e filtro de dia em Vendas e Clientes. No PDV, campo de busca sobre a lista local (funciona sem internet). O Vendedor continua vendo só as próprias vendas.
- **3.** Link de cada pedido da ficha para `/vendas/{id}`; a venda mostra cliente e canal; botão "Nova venda" abre `/pdv?cliente=ID`; botão "Conversa no WhatsApp" leva ao item 1.
- **4.** Painel lateral no PDV com nome, telefone e endereço, sem sair da tela. Sem internet, aparece desativado com o motivo.
- **5.** Ao confirmar o pedido do cardápio, ligar ao cliente pelo telefone (mesma regra do WhatsApp). Nas Entregas, link para o cliente ou "Cadastrar cliente" com nome, telefone e endereço preenchidos. Exigir número completo; o vínculo automático pode juntar duas pessoas que usam o mesmo número.
- **6.** Link do Google Maps com o endereço montado e link `wa.me` com o telefone. O endereço vai na URL para o Google, como o entregador faria à mão.
- **7.** Botão "Comprar" no insumo abaixo do mínimo e no aviso do Painel, abrindo a compra com o fornecedor e o custo da última compra e a quantidade que repõe o mínimo.
- **8.** "Lançar no PDV" abre o pedido com os itens casados pelo nome no catálogo, para o operador conferir item a item. A venda marca o pendente como lançado, uma vez só, mesmo com dois aparelhos. Precisa de migração.
- **9.** Na compra, "pago agora" ou "a prazo" com vencimento; a prazo cria a conta a pagar na mesma transação, com link de ida e volta.
- **10.** Total por entregador e dia (entregas, taxas, dinheiro trazido de volta) na tela Entregas, sem vendas canceladas ou estornadas.
- **11.** Página do fornecedor com as compras e a evolução do custo de cada insumo.

## Parte 2 — Polimento da interface

Ordenados pelo impacto para quem opera a loja.

| # | Tela | Problema | Sugestão | Esforço | Impacto |
|---|---|---|---|---|---|
| 1 | PDV | F9 ("Receber") fica ativo, mas não faz nada no cartão e no Pix (`PDV/Index.tsx:408-418`); o "Confirmar recebimento" do Pix fica abaixo da dobra | F9 conclui no cartão e confirma o Pix | P | Alto |
| 2 | PDV | Com o caixa fechado, o aviso só aparece depois do primeiro item; "Abrir caixa" sai do PDV e perde o pedido | Avisar ao abrir o PDV; abrir o caixa sem sair, ou voltar ao PDV depois | M | Alto |
| 3 | PDV | Não dá para mudar a quantidade; só "Tirar" a linha inteira | Reaproveitar o −/+ do cardápio; teclas + e − | P | Alto |
| 4 | Cozinha e Entregas | Pedido novo chega sem som e sem destaque | Bipe curto e borda animada no pedido novo, com botão para ligar o som | P | Alto |
| 5 | Cozinha | Espera só em texto cinza pequeno ("há 2 min") | Espera grande; mostarda depois de X min, ketchup depois de Y | P | Alto |
| 6 | Cozinha | A comanda não diz se é balcão, entrega, retirada ou mesa, nem o nome | Selo "ENTREGA", "Mesa 4", "Retirada: Ana" | M | Alto |
| 7 | PDV no celular | Rodapé fixo com 5 botões cobre metade da tela | Uma linha "N itens · Receber R$ X" que abre uma folha com a comanda e o pagamento | M | Alto |
| 8 | PDV | Troco só aparece depois de lançar e some em 5 s | Troco ao vivo, grande; "Troco R$ X" fica na comanda até o próximo item | P | Alto |
| 9 | Painel | "Nenhum pedido hoje" sempre, mesmo com pedidos (`Painel/Index.tsx:217`) | Listar os últimos pedidos ou tirar a seção | M | Alto |
| 10 | PDV | "Cancelar pedido" apaga sem confirmar e deixa cliente, endereço e taxa para o próximo pedido | "Desfazer" por 5 s e limpeza completa | P | Médio |
| 11 | PDV | Sem Esc para voltar; Enter na busca não adiciona; foco se perde depois da venda | Esc volta; Enter adiciona o primeiro; foco volta à busca | P | Médio |
| 12 | PDV | A busca promete "código", mas produto não tem código | Trocar o texto, ou criar código e leitor de código de barras | P | Médio |
| 13 | PDV | Botões de observação e de tirar item com cerca de 24 px | 44 px, como o resto do sistema | P | Médio |
| 14 | PDV | "Adicionar" do painel de opções fica abaixo da dobra | Barra Voltar/Adicionar fixa; Enter adiciona | P | Médio |
| 15 | Cardápio | "Confirmar pedido" desativado sem dizer o que falta | "Falta: entrega, pagamento" ou rolar até a pendência | P | Médio |
| 16 | Cardápio | Voltar das opções provavelmente recomeça a lista do topo (pelo código; não testado em aparelho) | Guardar e restaurar a rolagem | P | Médio |
| 17 | Cozinha | "Pronto" sem desfazer e sem retorno; toque duplo possível | "Desfazer" por 5 s; botão desativado durante o envio | M | Médio |
| 18 | Cozinha | Fila em rolagem horizontal; na TV cabem 4 e o resto some | Grade que quebra linha | P | Médio |
| 19 | Caixa | Fecha sem confirmar; diferença sem cor; justificativa sempre visível | Confirmação com o resumo; falta em ketchup, sobra em mostarda; justificativa só com diferença | P | Médio |
| 20 | Painel | "Primeiros passos" volta todo dia antes da primeira venda; "Abrir o caixa" nunca fica feito | Só enquanto a loja nunca vendeu; passos com link | P | Baixo |

Menores: PDV vazio sem link para Produtos; cardápio mistura "5,00" com "R$ 33,00"; Dinheiro, Cartão e Pix duplicados durante o pagamento; "Copiar código" do Pix sem aviso quando a cópia falha. O contraste do tema escuro foi conferido e está bom.

## Parte 3 — Funcionalidades novas

Aproveitam dados que o sistema já guarda.

| # | Ideia | Para quem | O que resolve | Esforço | Risco |
|---|---|---|---|---|---|
| 1 | Produtos mais vendidos e mapa de vendas por hora e dia da semana | Dono | Não sabe o que vende, o que encalha, nem quando é o pico | P | — |
| 2 | Custo e margem por produto pela ficha técnica | Dono | Não sabe quanto lucra em cada lanche | P a M | Permissão (só com liberação da margem; Contador nunca) |
| 3 | Painel comparado com o mesmo dia da semana passada, com meta do mês | Dono | "Vendi R$ 1.200" não diz se o dia foi bom | P | — |
| 4 | Tempo de preparo e pedidos atrasados no relatório | Dono, cozinha | Atraso no pico sem medida | P | — |
| 5 | "Pedir de novo" no cardápio, guardado no aparelho do cliente | Cliente | Redigitar pedido, nome e endereço toda vez | P | Baixo (nada sai do aparelho) |
| 6 | Horário de funcionamento e "pausar pedidos 30 min" no cardápio | Dono, operador | Pedido com a loja fechada ou a cozinha afogada | M | — |
| 7 | Produto esgotado sozinho no cardápio quando o insumo zera | Operador, cliente | Ligar para o cliente cancelar | P a M | — |
| 8 | Quanto dura o estoque e lista de compras sugerida | Dono, gerente | Insumo acaba na sexta à noite | M | — |
| 9 | Resumo do fechamento por WhatsApp para o dono | Dono fora da loja | Só sabe do caixa no dia seguinte | M | Dinheiro (número errado vaza o faturamento) |
| 10 | Aviso quando o custo de um insumo sobe | Dono | Margem cai em silêncio | P (depois do 2) | Permissão |
| 11 | Previsão de entrega pela fila da cozinha | Cliente, operador | Previsão fixa mente no pico | P (depois do 4) | — |
| 12 | Avaliação depois da entrega | Dono | Só descobre o lanche frio quando o cliente some | M | Dados pessoais (comentário entra na LGPD) |
| 13 | Clientes que sumiram, com link para falar no WhatsApp | Dono | Cliente frequente parou e ninguém percebe | M | Dados pessoais (sem disparo em massa) |

Ficaram de fora:
- Cupom no cardápio e fidelidade: dependem do desconto no PDV, que espera sua decisão (PU-016).
- Pedido agendado: esforço G e depende do horário de funcionamento.
- Fiado: fora do MVP (RN-10).
- Pix integrado, NFC-e, assinatura e iFood: já adiados.

## Parte 4 — Pesquisa de concorrentes (2026-12-09)

Pesquisa na web, só leitura: sites oficiais, páginas de planos, Reclame Aqui e lojas de apps. **[F]** é fato com fonte; **[O]** é opinião. Preços conferidos em 09/12/2026.

### Achados que mudam prioridade

- **QR da mesa aceita pedido com a mesa livre.** `src/cardapio.rs` (`pedido_da_mesa`) abre a comanda só com o código do QR. Quem fotografou o QR manda pedido para a cozinha de casa. A Goomer só aceita pedido com a mesa aberta pela casa e bloqueia depois do fechamento [F]. Passado à sessão que fez o QR da mesa.
- **O PDV sem internet é argumento de venda.** A Saipos caiu no país inteiro em 29/05 e em 12/06/2026 (Dia dos Namorados), com pedido duplicado e perdido, e depois prometeu contingência offline [F] ([Reclame Aqui](https://www.reclameaqui.com.br/saipos/falha-grave-da-saipos-no-dia-dos-namorados-causou-prejuizos-financeiros-perda-de-clientes-e-caos-operacional_EVJJ1MkDJ3EqRKhU/)).
- **NFC-e em SP.** O SAT acabou em 01/01/2026; a NFC-e é obrigatória no varejo paulista [F]. Pesa contra deixar a F13 adiada por muito tempo; o MEI provavelmente fica dispensado na venda a pessoa física, a confirmar com o contador (PU-005) [O].

### Concorrentes

| Concorrente | Entrada | Foco | Diferenciais |
|---|---|---|---|
| Saipos | R$ 240,79/mês | PDV e delivery | Integradora do iFood; app de garçom e de entregador; suporte 24/7 anunciado |
| Anota AI (iFood) | R$ 99,99/mês até 150 pedidos | Delivery por WhatsApp | Robô no WhatsApp; recupera pedido abandonado; anúncios |
| Consumer | Grátis até 200 pedidos/mês; 12x R$ 49,90 por ano | PDV | Estoque, ficha técnica e fiado no grátis; NFC-e e balança |
| MenuDino | Grátis até 30 pedidos/mês | Cardápio e delivery | Cashback; pedido agendado; taxa por CEP ou área |
| Goomer | Grátis até 30 pedidos; R$ 99,90/mês | Mesa e delivery | Tablet e totem; chamar garçom; promoção agendada; horário por produto |
| Cardápio Web | R$ 169,99 a R$ 269,99/mês | Delivery e mesa | Fiado; módulos à parte (fiscal, totem, TEF); taxa de serviço com produto isento |
| Neemo (Linx) | R$ 129/mês + implantação (fonte de terceiros) | Delivery com app próprio | App com a marca da loja; domínio próprio |
| Delivery Much | 12% de comissão | Marketplace no interior | Franquia por cidade; entrega opcional |
| Linx Degust, Colibri | Sob consulta | PDV de redes | Painel de senha; totem; PDV sem internet (Colibri) |
| Stone/Ton | Sem mensalidade | Pagamento | Catálogo na maquininha, com ficha impressa, sem internet |
| Brendi | A partir de R$ 120 | Delivery próprio | Cashback; CRM de clientes inativos |

Fontes: [Saipos](https://saipos.com/planos-e-precos), [Anota AI](https://anota.ai/), [Consumer](https://www.consumer.com.br/), [MenuDino](https://loja.consumer.com.br/home/compare-menudino), [Goomer](https://goomer.com.br/blog/conheca-os-planos-da-goomer), [Cardápio Web](https://ajuda.cardapioweb.com/boas-vindas/planos-funcionalidades-e-modulos-adicionais), [Colibri](https://colibri.com.br/solucoes), [Ton](https://www.ton.com.br/catalogo-na-maquininha), [Brendi](https://brendi.com.br/nossos-planos).

### Funcionalidades dos concorrentes que faltam aqui

Ordenadas pela frequência nos concorrentes e pelo valor para a lanchonete pequena [O]. As que já estão nas Partes 1 a 3 ficaram de fora.

| # | Funcionalidade | Quem tem | O que resolve | Esforço |
|---|---|---|---|---|
| 1 | QR da mesa só com a mesa aberta pela casa | Goomer | Pedido de trote pelo QR fotografado | P |
| 2 | Taxa de serviço (10%) opcional na mesa, com produto isento e relatório para repasse | Cardápio Web, Food Sistemas | Garçom soma à mão; a lei da gorjeta exige repasse | P |
| 3 | Transferir itens ou a mesa e juntar mesas | Consumer, SisFood, GrandChef | Item na mesa errada obriga a cancelar e lançar de novo | M |
| 4 | Chamar garçom e pedir a conta pelo QR | Goomer | Cliente acenando no salão cheio | P |
| 5 | Painel de senha na TV ("pedido pronto") | Colibri, Linx | Gritar o nome no balcão; usa o "Pronto" da cozinha | P |
| 6 | Pedido mínimo do delivery | Cardápio Web | Entrega de R$ 8 que dá prejuízo | P |
| 7 | Avisos no cardápio e pergunta própria no checkout | Cardápio Web, MenuDino | "Hoje sem entrega no centro"; "CPF na nota?" | P |
| 8 | Etiquetas ("mais pedido", "novo") e sugestão no carrinho | Goomer | Aumenta o ticket médio | P a M |
| 9 | Horário por produto e preço promocional agendado | Goomer | Ligar e desligar à mão todo dia | M |
| 10 | Modo totem no navegador (tablet comum) | Goomer, Consumer, Cardápio Web | Fila no balcão no pico | M |
| 11 | Importar o cardápio de planilha | Saipos, MeuCardápio.ai | Implantação lenta, 4ª reclamação mais comum | M |
| 12 | Receita líquida: taxa da maquininha por forma e bandeira | SisFood, Brendi | "Vendi R$ 2.000" não é o que cai na conta | P a M |
| 13 | Venda por ficha (uma ficha impressa por item) | Ton, SisFood | Festa, quermesse e retirada separada no interior | P a M |
| 14 | Prévia do link do cardápio (Open Graph) e guia para o Google | MenuDino, Anota AI | Link sem prévia no WhatsApp; loja fora do Google | P |
| 15 | Relatório por bairro de entrega | Saipos | Onde a taxa não cobre o custo | P |
| 16 | Link do entregador com "saí" e "entreguei" (sem GPS ao vivo) | Saipos, Consumer | Operador avança o status pelo entregador | M |
| 17 | Maquininha integrada (TEF ou POS) | Cardápio Web, Consumer, Stone Connect | Valor digitado duas vezes e diferença no caixa | G |

Os mais frequentes nos concorrentes já estão aqui ou esperam decisão: cupom e fidelidade (espera PU-016), iFood (adiado), fiado (fora do MVP), pedido agendado, avaliação e pausa do cardápio (Parte 3).

### As 5 reclamações mais comuns e como ficamos

1. **Sistema fora do ar no pico, com pedido perdido ou duplicado** (Saipos, Cardápio Web, Consumer). O PDV funciona sem internet e a sincronização não duplica. Falta: monitoramento com alerta e uma página de status; cardápio, mesa e WhatsApp dependem do servidor.
2. **Dificuldade para cancelar, multa e cobrança depois de cancelar** (Saipos, Anota AI, Goomer). Para a F15: cancelar pelo painel em 2 cliques, sem multa; aviso antes de renovar; ao cancelar, o cardápio sai do ar com "loja não recebe pedidos".
3. **Suporte ausente ou só robô, sem fim de semana** (Cardápio Web, Consumer, Anota AI). Um desenvolvedor só não sustenta 24/7: diagnóstico na própria tela (impressora, WhatsApp, internet) com o que fazer, e plantão de sexta a domingo à noite [O].
4. **Implantação malfeita: impressora, cardápio e fiscal** (Saipos, Cardápio Web). Temos modelo pronto e primeiros passos. Falta importar o cardápio e "imprimir teste" nos primeiros passos.
5. **Robô de WhatsApp que leva ao banimento do número** (Anota AI, Cardápio Web). O desenho atual evita: sem envio em massa, limite por minuto e janela de 24 h (D-66). Manter.

### O que não copiar [O]

- App próprio nas lojas de aplicativos: o PWA resolve.
- Robô com IA anotando pedido, disparo em massa, SMS e recuperação de carrinho: custo, erro de preço e risco de banimento.
- Roteirização e GPS ao vivo: grande para loja com 1 a 3 motoboys; o link simples do entregador basta.
- Pacote de anúncios, hardware próprio, domínio próprio por loja, tradução do cardápio e hub de vários marketplaces.
- Modelo comercial com cobrança por pedido excedente, multa de fidelidade e anual que não se cancela.

Lacunas: sem preço oficial atual da Neemo, Linx, Colibri e dos planos pagos do MenuDino.

## Como escolher

Diga os números ("Parte 1: 1, 2, 3; Parte 2: 1 a 5") e cada escolha vira história no plano, com critério de aceite e teste, um commit por história.
