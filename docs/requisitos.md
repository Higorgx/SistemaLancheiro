# Requisitos — Sistema Lancheiro

Estados: `[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto.

## Perfis
### P-01 [C] Proprietário
Quem é: responsável pela loja e assinatura. Objetivo: configurar e controlar toda a operação. Frequência de uso: diária.

### P-02 [C] Gerente
Quem é: operador administrativo autorizado. Objetivo: operação geral, caixa, estoque, fiscal e relatórios. Frequência de uso: diária.

### P-03 [C] Vendedor
Quem é: operador comercial. Objetivo: lançar vendas próprias e receber no caixa. Frequência de uso: diária.

### P-04 [C] Contador
Quem é: profissional externo autorizado. Objetivo: consultar e exportar dados financeiros e fiscais. Frequência de uso: periódica.

### P-05 [C] Administrador da plataforma
Quem é: operador do SaaS. Objetivo: administrar planos, assinaturas e suporte. Frequência de uso: periódica.

## Matriz de permissões
| Entidade / ação | Proprietário | Gerente | Vendedor | Contador | Administrador da plataforma |
|---|---|---|---|---|---|
| Plano e assinatura da loja: ver/editar | Sim/Sim | Não/Não | Não/Não | Não/Não | Ver/editar por plano |
| Configuração geral da loja: ver/editar | Sim/Sim | Não/Não | Não/Não | Não/Não | Não/Não |
| Configuração de impressoras e estações: ver/editar | Sim/Sim | Sim/Sim | Não/Não | Não/Não | Não/Não |
| Chave Pix e credenciais de pagamento: ver/alterar (RN-16) | Sim/Sim, com senha digitada de novo | Mascarada/Não | Mascarada/Não | Mascarada/Não | Não/Não |
| Dados fiscais da empresa: ver/editar | Sim/Sim | Não/Não | Não/Não | Exportar somente | Não/Não |
| Proprietários e usuários: criar/editar/excluir | Sim/Sim/Sim | Não/Não/Não | Não/Não/Não | Não/Não/Não | Suporte não altera sem autorização |
| Vendedores: criar/editar | Sim/Sim | Sim/Sim | Não/Não | Não/Não | Não/Não |
| Lucro e margem: ver | Sim | Sim apenas após liberação do Proprietário | Não | Não | Não |
| Vendas: ver/criar | Todas/Todas | Todas/Todas | Próprias/Próprias | Todas/Não | Indicadores agregados |
| Caixa: operar | Sim | Sim | Apenas caixa atribuído | Não | Não |
| Produtos: ver/criar/editar | Sim/Sim/Sim | Sim/Sim/Sim | Ver/Não/Não | Ver/Não/Não | Não/Não/Não |
| Compras e estoque: ver/criar/editar | Sim/Sim/Sim | Sim/Sim/Sim | Não/Não/Não | Ver/Não/Não | Não/Não/Não |
| Financeiro: ver/lançar | Sim/Sim | Sim/Sim | Não/Não | Ver/Não | Indicadores agregados |
| Fiscal: emitir/cancelar/exportar | Sim/Sim/Sim | Sim/Sim/Sim | Emitir na venda/Não/Não | Não/Não/Exportar permitido | Não/Não/Não |
| Desconto: aplicar | Sem limite | Até o limite definido pelo Proprietário | Até o próprio limite; acima, somente com autorização | Não | Não |
| Cancelamento: executar | Sim | Sim | Somente com autorização na hora | Não | Não |
| Estorno: executar | Sim | Sim | Somente com autorização na hora | Não | Não |
| Reabertura de venda: executar | Sim | Sim | Somente com autorização na hora | Não | Não |
| Reimpressão: solicitar | Sim | Sim | Sim apenas documentos próprios permitidos | Não | Não |
| Relatórios operacionais: ver/exportar | Sim/Sim | Sim/Sim | Apenas próprios/Não | Financeiro e fiscal/Exportar permitido | Indicadores agregados/Não |

## Regras de negócio
### RN-01 [C] Tenant de loja
Cada usuário só pode operar dados da loja autorizada. Um mesmo login pode acessar várias lojas, mas o contexto ativo é isolado.

### RN-02 [C] Proprietário único mínimo
Toda loja possui pelo menos um Proprietário. O último proprietário não pode ser excluído.

### RN-03 [C] Autorização sensível
Desconto acima do limite, cancelamento, estorno e reabertura exigem aprovação imediata de Gerente ou Proprietário. Usuário, hora e autorizador são registrados.

### RN-04 [C] Permissões por limite
Permissões podem usar limites quantitativos. Exemplo: desconto máximo percentual por perfil.

### RN-05 [C] Produto com composição
Adicionais pagos, adicionais grátis, complementos, opções obrigatórias, combos e observações podem variar por produto.

### RN-06 [C] Taxa de entrega
Taxa própria pode ser fixa, calculada por bairro ou calculada por distância. A regra ativa é exibida ao cliente antes da confirmação.

### RN-07 [C] Impressão por estação
Com estações desligadas, pedido inteiro usa uma comanda. Com estações ativadas, itens são separados por categoria e estação configurada.

### RN-08 [C] Categoria sem estação
Categoria sem estação definida é enviada à estação padrão.

### RN-09 [C] Falha de impressão
Falha avisa o operador e mantém o documento na fila. O pedido não é perdido silenciosamente.

### RN-10 [C] Fiado fora do MVP
O MVP possui cadastro de cliente vinculado à venda, mas não oferece limite de crédito, cobrança, baixa parcial ou inadimplência.

### RN-11 [C] Métrica principal do PDV
Pedido típico de balcão deve ser concluído em até 20 segundos, do primeiro toque até a comanda sair. Venda simples de 1 item sem adicional deve ser concluída em até 10 segundos.

### RN-12 [C] Responsividade com conexão instável
A interface deve confirmar visualmente qualquer toque em menos de 200 ms mesmo quando a rede estiver instável.

### RN-13 [C] Contador sem margem por padrão
O Contador nunca vê lucro ou margem. Ele vê somente dados financeiros, fiscais, vendas, caixa, produtos e compras explicitamente incluídos no perfil Contador. Liberação de lucro ou margem exige outra política e não faz parte do perfil Contador padrão.

### RN-14 [C] Configuração de impressão separada
Configuração de impressoras e estações é uma área própria do sistema. Proprietário e Gerente podem editar essa área. Alterar impressoras não equivale a alterar configuração geral da loja e não concede outras permissões.

## Requisitos funcionais
### RF-01 [C] Criar loja por autoatendimento
Objetivo: permitir que o proprietário crie sua loja sem atendimento manual.
Perfis: P-01.
Comportamento: o proprietário cadastra loja, escolhe modelo pronto e ajusta configurações.
Critérios de aceite:
- CA1. O proprietário cria loja independente sem interferência de outra loja.
- CA2. Cada modelo pronto aplica configuração inicial.
- CA3. Configuração inicial pode ser alterada depois.
Erros: falha de cadastro mantém usuário informado e não cria duplicata.
Origem: descoberta.md, Configuração da loja.

### RF-02 [C] Operar PDV no pico
Objetivo: registrar venda rapidamente em balcão, mesa ou delivery.
Perfis: P-01, P-02, P-03.
Comportamento: usuário busca produto, configura opções e confirma pedido.
Critérios de aceite:
- CA1. Produto pode ser lançado por busca ou catálogo.
- CA2. Opções obrigatórias impedem confirmação incompleta.
- CA3. Observações aparecem no pedido e na comanda.
Erros: indisponibilidade de produto impede adição sem perder a venda aberta.
Origem: descoberta.md, Objetivo e sucesso; Produto de lanchonete.

### RF-03 [C] Configurar adicionais e complementos
Objetivo: configurar variações de produto.
Perfis: P-01, P-02.
Comportamento: produto pode receber adicionais gratuitos ou pagos, opções obrigatórias e observação.
Critérios de aceite:
- CA1. Opção obrigatória exige escolha antes da confirmação.
- CA2. Adicional pago altera preço.
- CA3. Adicional gratuito não altera preço.
- CA4. Escolhas aparecem no PDV, cardápio digital e comanda.
Erros: configuração inválida impede publicação do produto.
Origem: descoberta.md, Produto de lanchonete.

### RF-04 [C] Configurar combo
Objetivo: vender conjunto de produtos como combo.
Perfis: P-01, P-02.
Comportamento: dono monta itens, opções e preço do combo.
Critérios de aceite:
- CA1. Escolhas obrigatórias são validadas.
- CA2. Conteúdo escolhido aparece na venda e comanda.
- CA3. Preço do combo é aplicado ao conjunto.
Erros: combo incompleto não pode ser confirmado.
Origem: descoberta.md, Produto de lanchonete.

### RF-05 [C] Registrar pedido de delivery próprio
Objetivo: atender pedido entregue pela própria loja.
Perfis: P-01, P-02, P-03.
Comportamento: pedido registra endereço, taxa, estimativa, entregador e status.
Critérios de aceite:
- CA1. Pedido precisa de endereço antes da confirmação.
- CA2. Taxa pode ser fixa, por bairro ou por distância.
- CA3. Tempo estimado é mostrado ao operador e cliente conforme canal.
- CA4. Entregador pode ser associado ao pedido.
- CA5. Status pode ser consultado e atualizado.
- CA6. Retirada no local não exige endereço nem entregador.
Erros: endereço incompleto impede confirmação do delivery.
Origem: descoberta.md, Delivery próprio.

### RF-06 [C] Configurar impressoras
Objetivo: associar documentos a pontos e impressoras térmicas.
Perfis: P-01, P-02.
Comportamento: loja cadastra impressoras USB/rede 58 mm ou 80 mm e associa documentos.
Critérios de aceite:
- CA1. Impressora pode ser associada a caixa, balcão ou cozinha.
- CA2. Documento só é enviado ao ponto onde foi ativado.
- CA3. Cupom fiscal usa térmica não fiscal.
- CA4. Falha avisa operador e mantém fila.
- CA5. Impressora Bluetooth do próprio aparelho (celular Android ou computador), sem app instalado: o navegador gera o ESC/POS e manda direto à impressora pareada; no iPhone e no iPad a tela avisa que não funciona e a impressão segue pelo agente da loja (D-68).
Erros: impressora indisponível não descarta documento.
Origem: descoberta.md, Impressão; CA5 por exceção aprovada pelo usuário em 2026-12-09.

### RF-07 [C] Separar comanda por estação
Objetivo: enviar itens aos setores configurados.
Perfis: P-01, P-02.
Comportamento: categorias são ligadas a estações e impressoras.
Critérios de aceite:
- CA1. Separação começa desligada por padrão.
- CA2. Categoria não ligada usa estação padrão.
- CA3. Cada estação recebe apenas seus itens.
- CA4. Comanda informa estação, pedido, mesa/comanda e observações.
- CA5. Duas estações podem compartilhar impressora.
Erros: estação sem impressora mantém item na fila configurada.
Origem: descoberta.md, Cozinha por estação.

### RF-08 [C] Reimprimir documento
Objetivo: recuperar documento impresso sem perder rastreabilidade.
Perfis: P-01, P-02, P-03 para documentos próprios permitidos.
Comportamento: usuário solicita reimpressão autorizada.
Critérios de aceite:
- CA1. Reimpressão registra usuário e data/hora.
- CA2. Documento falho pode entrar novamente na fila.
Erros: usuário sem permissão recebe recusa.
Origem: descoberta.md, Regras gerais de impressão.

### RF-09 [C] Operar caixa
Objetivo: controlar abertura, movimentação e fechamento do caixa por forma de pagamento.
Perfis: P-01, P-02, P-03.
Comportamento: usuário abre caixa, registra sangria e suprimento, recebe vendas e conferência no fechamento.
Critérios de aceite:
- CA1. Caixa só abre com usuário, data/hora e valor inicial.
- CA2. Sangria exige motivo e registra usuário.
- CA3. Suprimento exige motivo e registra usuário.
- CA4. Fechamento mostra valor registrado e valor conferido por forma de pagamento.
- CA5. Diferença é registrada como positiva ou negativa.
Erros: caixa fechado rejeita recebimento; caixa já aberto rejeita segunda abertura.
Origem: descoberta.md, Objetivo e sucesso.

### RF-10 [C] Receber venda
Objetivo: registrar formas de pagamento e troco em uma venda.
Perfis: P-01, P-02, P-03.
Comportamento: venda aceita uma ou mais formas, incluindo cartão manual e Pix pela chave (modo 1 da RN-15) no MVP.
Critérios de aceite:
- CA1. Pagamento misto soma exatamente o total da venda.
- CA2. Cartão manual registra bandeira ou tipo informado sem integração TEF.
- CA3. Troco é calculado e exibido quando pago em dinheiro acima do total.
- CA4. Venda não fecha com total pago divergente do total devido.
- CA5. [D] O Proprietário cadastra na configuração da loja a chave Pix, o tipo da chave, o nome do recebedor e a cidade. A chave é validada conforme o tipo: CPF, CNPJ, e-mail, telefone ou chave aleatória. A alteração segue a RN-16.
- CA6. [D] Ao escolher Pix na venda, o sistema gera o QR Code e o código "copia e cola" no padrão do Pix (BR Code), com a chave da loja, o valor exato da venda e um identificador único da venda. Tudo é montado no próprio sistema, sem provedor e sem chamada externa, e por isso funciona na estação de caixa sem internet.
- CA7. [D] O QR Code aparece grande na tela do caixa, com o valor e o nome do recebedor, e pode ser impresso na comanda ou no comprovante.
- CA8. [D] A tela diz com clareza que o sistema não sabe se o pagamento caiu: o operador confere no aplicativo do banco e toca em "Confirmar recebimento". A confirmação registra usuário e horário em auditoria.
- CA9. [D] Venda com Pix não confirmado fica pendente e aparece destacada no fechamento do caixa.
- CA10. [D] No fechamento, o Pix pela chave é conferido como forma de pagamento própria, separada do Pix automático (RF-11).
- CA11. [D] Se a loja não tiver chave cadastrada, o botão Pix aparece desativado com o motivo e, para o Proprietário, com o atalho para cadastrar.
- CA12. [D] Teste automático valida o código gerado com um decodificador do padrão, incluindo o dígito verificador (CRC), e confere que valor e identificador são os da venda.
Erros: pagamento parcial permanece pendente até completar ou cancelar. Chave inválida para o tipo escolhido não é salva e o erro aparece junto ao campo. Pix pela chave não confirmado não fecha a venda como paga.
Origem: descoberta.md, Objetivo e sucesso; Contradições encontradas. CA5 a CA12: pedido do usuário de 2026-12-07 (Pix em dois modos).

### RF-11 [C] Receber Pix e link por API
Objetivo: solicitar pagamentos digitais e baixar venda automaticamente. É o modo 2 da RN-15 (Pix com confirmação automática), sem mudança de critérios; alterar as credenciais segue a RN-16.
Perfis: P-01, P-02, P-03.
Comportamento: sistema cria cobrança por provedor configurado e reconcilia retorno.
Critérios de aceite:
- CA1. Venda cria cobrança Pix ou link sem compartilhar com outra loja.
- CA2. Confirmação do provedor baixa automaticamente a venda correspondente.
- CA3. Reconexão não cria segunda cobrança ou segundo pagamento.
- CA4. Falha mantém venda pendente e informa operador.
Erros: pagamento expirado ou rejeitado não baixa venda.
Origem: descoberta.md, Objetivo e sucesso; Perguntas em abertas.

### RF-12 [C] Cadastrar produtos e fornecedores
Objetivo: manter catálogo, categorias, fornecedores e compras.
Perfis: P-01, P-02.
Comportamento: usuário cadastra categoria, produto, fornecedor e compra recebida.
Critérios de aceite:
- CA1. Produto pertence a uma categoria configurada.
- CA2. Compra vincula itens ao fornecedor.
- CA3. Entrada registra custo unitário por fornecedor.
- CA4. Valor de compra atualiza custo e estoque conforme regra configurada.
Erros: compra com quantidade ou custo inválido não é confirmada.
Origem: descoberta.md, Objetivo e sucesso; Produto de lanchonete; Dados.

### RF-13 [C] Controlar estoque
Objetivo: manter quantidade disponível por ficha técnica, perdas, ajustes e inventário.
Perfis: P-01, P-02.
Comportamento: vendas baixam insumos pela ficha técnica; usuários registram perdas e ajustes.
Critérios de aceite:
- CA1. Adicionais vendidos baixam componentes correspondentes.
- CA2. Perda registra motivo, quantidade e usuário.
- CA3. Ajuste registra anterior, novo valor e usuário.
- CA4. Inventário gera diferença por item.
- CA5. Estoque mínimo gera alerta configurável.
Erros: estoque insuficiente bloqueia ou avisa conforme configuração da loja.
Origem: descoberta.md, Dados; Produto de lanchonete.

### RF-14 [C] Emitir NFC-e
Objetivo: emitir documento fiscal real por adaptador substituível.
Perfis: P-01, P-02, P-03 emite na venda; cancelamento é exclusivo de P-01 e P-02.
Comportamento: venda gera solicitação fiscal com dados da loja e tributação por produto.
Critérios de aceite:
- CA1. Certificado e dados fiscais são isolados por loja.
- CA2. Emissão aprovada guarda XML retornado.
- CA3. Rejeição mostra motivo e mantém documento pendente.
- CA4. Cancelamento registra protocolo e motivo.
- CA5. Contingência segue regra configurada.
- CA6. Inutilização registra número e justificativa.
Erros: integração indisponível não perde venda nem documento pendente.
Origem: descoberta.md, Objetivo e sucesso; Arquitetura obrigatória.

### RF-15 [C] Publicar cardápio digital
Objetivo: receber pedidos por link ou QR Code.
Perfis: P-01, P-02 publicam o cardápio; Cliente final faz o pedido.
Comportamento: loja publica cardápio e converte pedido público em pedido interno.
Critérios de aceite:
- CA1. Link ou QR representa somente uma loja.
- CA2. Cliente seleciona adicionais, complementos, combos e observações.
- CA3. Pedido confirmado entra no fluxo interno sem digitação manual.
- CA4. Opções obrigatórias impedem confirmação incompleta.
Erros: produto indisponível não pode ser escolhido ou confirmado.
Origem: descoberta.md, Objetivo e sucesso; Produto de lanchonete.

### RF-16 [C] Operar mesa opcional
Objetivo: controlar ocupação e atendimento por mesa ou comanda individual.
Perfis: P-01, P-02, P-03.
Comportamento: loja ativada usa mapa, garçom, comanda e divisão configurável.
Critérios de aceite:
- CA1. Mesa pode ficar livre ou ocupada.
- CA2. Garçom pode lançar itens na comanda da mesa.
- CA3. Comanda pode pertencer à mesa ou a pessoa.
- CA4. Conta divide igual, por item ou por pessoa.
Erros: mesa ocupada não pode ser aberta de novo sem tratamento configurado.
Origem: descoberta.md, Configuração da loja.

### RF-17 [C] Receber pedido pelo WhatsApp
Objetivo: operar modos de WhatsApp configurados pela loja.
Perfis: P-01, P-02, P-03.
Comportamento: modo pode ser desligado, manual, link, API oficial ou conexão por QR Code (não oficial). O modo por QR Code usa um serviço próprio de WhatsApp (D-17) atrás do mesmo adaptador de canal da API oficial; os dois modos são intercambiáveis.
Critérios de aceite:
- CA1. Modo desligado não recebe pedido externo.
- CA2. Modo manual permite operador lançar pedido da conversa.
- CA3. Link envia pedido criado pelo cardápio digital.
- CA4. API oficial cria pedido automático pela integração homologada.
- CA5. Antes de ativar a conexão por QR Code, a tela mostra um aviso e exige confirmação: a conexão é não oficial, pode cair ou levar ao bloqueio do número, e o cardápio por link continua funcionando sem ela. O aceite fica em auditoria.
- CA6. Só o Proprietário conecta, lendo o QR Code na tela de configuração, e pode desconectar a qualquer momento.
- CA7. Mensagem recebida de cliente aparece no sistema, vinculada ao cliente pelo telefone.
- CA8. Resposta automática com o link do cardápio digital para quem escreveu, configurável e desligável.
- CA9. Aviso de status do pedido (confirmado, saiu para entrega, pronto para retirada) somente para o cliente daquele pedido.
- CA10. Proibido por construção: envio para quem não escreveu nem tem pedido em andamento, e qualquer envio em massa. Não existe tela nem rota para isso, nem no serviço nem no backend. Leitura aplicada (D-66, a aprovar): "escreveu" é mensagem nas últimas 24 horas, e "pedido em andamento" é o que chegou pela própria conversa; o telefone digitado no cardápio não libera envio.
- CA11. Intervalo mínimo e variável entre envios automáticos e limite de mensagens por minuto por loja.
- CA12. Estado da conexão visível na configuração e no trilho da operação: conectado, reconectando, desconectado. Queda de sessão gera aviso e não trava pedido nenhum.
- CA13. Com o serviço de WhatsApp fora do ar, o sistema segue funcionando e as mensagens a enviar ficam em fila com prazo de validade.
- CA14. Sessão, credenciais e webhook separados por loja; webhook autenticado com segredo e idempotente; mensagem da loja A nunca aparece na loja B (teste de cruzamento).
- CA15. Conteúdo de mensagem guardado pelo mínimo necessário, conforme o RNF-10.
Erros: falha externa mantém conversa ou pedido pendente sem perder pedido. Queda da sessão por QR Code passa o estado a "desconectado" e avisa a loja.
Origem: descoberta.md, Configuração da loja. CA5 a CA15 e o modo por QR Code: pedido do usuário em 2026-12-07 (D-17).

### RF-18 [C] Emitir ficha e documentos por ponto
Objetivo: imprimir cada documento no ponto configurado.
Perfis: P-01, P-02.
Comportamento: sistema envia documento ativado para caixa, balcão ou cozinha.
Critérios de aceite:
- CA1. Caixa recebe fiscal, pagamento, fechamento, sangria e suprimento conforme ativação.
- CA2. Balcão recebe ficha, retirada e pré-conta conforme ativação.
- CA3. Cozinha recebe comanda inteira ou separada por estação.
- CA4. Falha entra em fila e avisa operador.
- CA5. Reimpressão registra usuário e hora.
Erros: impressora indisponível não descarta documento.
Origem: descoberta.md, Impressão.

### RF-19 [C] Convidar usuários e gerenciar perfis
Objetivo: controlar convites, perfis padrão e personalizados.
Perfis: P-01, P-02 limitada.
Comportamento: proprietário convida usuário e atribui perfil; gerente cria vendedores.
Critérios de aceite:
- CA1. Quatro perfis padrão existem em loja nova.
- CA2. Proprietário cria perfis personalizados e limita ações.
- CA3. Convite de Contador pode ser usado em várias lojas.
- CA4. Autorização sensível ocorre na hora e registra autorizador.
Erros: convite inválido ou usuário sem permissões recebe recusa.
Origem: descoberta.md, Pessoas e perfis; Acesso e permissões.

### RF-20 [C] Registrar financeiro mínimo
Objetivo: controlar contas a pagar e receber, despesas e fluxo de caixa.
Perfis: P-01, P-02.
Comportamento: usuário lança despesas e parcelas recebíveis ou pagáveis.
Critérios de aceite:
- CA1. Conta possui valor, vencimento, status e origem.
- CA2. Baixa parcial registra saldo restante.
- CA3. Cancelamento mantém histórico.
- CA4. Fluxo combina entradas e despesas registradas por período.
Erros: baixa acima do saldo é recusada.
Origem: descoberta.md, Problema; Objetivo e sucesso.

### RF-21 [C] Emitir relatórios
Objetivo: consultar vendas, caixa, CMV, margem, estoque e exportação fiscal.
Perfis: P-01, P-02, P-04 conforme matriz.
Comportamento: sistema filtra período e entidade e gera tela ou exportação.
Critérios de aceite:
- CA1. Relatório de vendas separa canais e formas de pagamento.
- CA2. Relatório de caixa mostra conferência e diferença.
- CA3. CMV e margem aparecem apenas com liberação do proprietário.
- CA4. Contador exporta dados fiscais permitidos.
Erros: usuário sem acesso recebe recusa sem vazamento de dados.
Origem: descoberta.md, Objetivo e sucesso; Dados; Acesso e permissões.

### RF-22 [C] Administrar SaaS
Objetivo: gerenciar planos, assinatura, cobrança, teste grátis, suspensão e suporte da plataforma.
Perfis: P-05.
Comportamento: administrador define plano e acompanha limite, pagamento e estado da loja.
Critérios de aceite:
- CA1. Plano define limites configuráveis.
- CA2. Assinatura pode iniciar teste grátis.
- CA3. Falta de pagamento suspende conforme política configurada.
- CA4. Reativação restaura acesso após regularização.
- CA5. Ações de suporte são auditadas.
Erros: cobrança falha mantém loja no estado definido pela regra sem perder dados.
Origem: descoberta.md, Pessoas e perfis; Perguntas em abertas (Q-05).

### RF-23 [C] Operar com internet instável
Objetivo: continuar operação segura sem perder ou duplicar pedidos.
Perfis: P-01, P-02, P-03.
Comportamento: a interface separa operações locais, filas e operações dependentes de servidor.
Critérios de aceite:
- CA1. Tela confirma toque em menos 200 ms com conexão instável.
- CA2. A operação sem internet vale somente para a estação de caixa já autenticada e com caixa aberto. Ela pode lançar pedido no PDV, imprimir comanda e ficha, receber em dinheiro e cartão manual e consultar produtos e preços já carregados.
- CA3. Entra em fila e sincroniza na reconexão: vendas, movimentos de caixa e baixa de estoque.
- CA4. Exigem conexão: ações que exigem autorização pela RN-03, incluindo desconto acima do limite, cancelamento, estorno e reabertura; abertura e fechamento de caixa; mesa; garçom no celular; cardápio digital; Pix, link de pagamento, login novo e emissão de NFC-e conforme o RF-14.
- CA5. Reconexão processa idempotentemente cada ação uma vez.
- CA6. Operador vê conflito ou pendência antes de retomar ação afetada.
Erros: dados críticos não confirmados não são apresentados como concluídos.
Origem: descoberta.md, Métricas do MVP; Experiência de uso.

### RF-24 [C] Cancelar, estornar, devolver e reabrir venda
Objetivo: corrigir venda preservando caixa, estoque, fiscal e auditoria.
Perfis: P-01, P-02; P-03 somente com autorização na hora conforme RN-03.
Comportamento: usuário cancela, estorna, devolve ou reabre venda informando motivo.
Critérios de aceite:
- CA1. Ação exige autorização conforme RN-03 para cancelamento, estorno, devolução ou reabertura.
- CA2. Motivo é obrigatório e fica registrado.
- CA3. Caixa recebe efeito da operação conforme forma de pagamento.
- CA4. Estoque é revertido ou ajustado conforme itens devolvidos.
- CA5. NFC-e segue cancelamento, devolução ou contingência configurada.
- CA6. Auditoria registra usuário, motivo, autorizador, data/hora e estado anterior.
Erros: venda já revertida não pode ser processada duas vezes.
Origem: descoberta.md, Acesso e permissões; Objetivo e sucesso.

### RF-25 [C] Cadastrar cliente
Objetivo: identificar cliente e vincular dados à venda e ao histórico.
Perfis: P-01, P-02, P-03.
Comportamento: usuário cria ou consulta cliente com dados cadastrais e endereços.
Critérios de aceite:
- CA1. Cadastro registra nome e telefone.
- CA2. CPF ou CNPJ é opcional.
- CA3. Cliente pode possuir múltiplos endereços.
- CA4. Venda registra o cliente vinculado.
- CA5. Histórico mostra compras vinculadas sem indicar fiado ativo.
Erros: telefone, CPF ou CNPJ inválido impede confirmar o campo correspondente.
Origem: descoberta.md, Dados; Cadastros e fiado.

### RN-15 [D] Pix em dois modos, escolhidos por loja
Cada loja escolhe como recebe Pix: **modo 1, Pix pela chave** (o sistema monta o QR Code com a chave da loja e o operador confirma o recebimento à mão; RF-10) ou **modo 2, Pix com confirmação automática** (a loja conecta a própria conta em um provedor e o retorno do provedor baixa a venda; RF-11). Nos dois modos o dinheiro vai direto para a conta da loja e nunca transita por conta da plataforma. A chave Pix e as credenciais são dados da loja, isolados por loja como os demais (RN-01).

### RN-16 [D] Alteração de chave Pix e de credenciais de pagamento
Cadastrar ou alterar a chave Pix ou as credenciais do provedor de pagamento é ação sensível: só o Proprietário pode; exige digitar a senha de novo; registra em auditoria o valor anterior mascarado, o novo mascarado, o usuário e o horário; e envia aviso por e-mail a todos os proprietários da loja. Gerente e demais perfis veem a chave mascarada e não podem alterar.

## Pendências
| Id | Item | Estado | Pergunta | Quem responde | Bloqueia |
|---|---|---|---|---|---|
| Q-01 | Objetivo quantitativo | [C] | Tempo de lançamento é principal; caixa e erros de lançamento são apoio. | Usuário | Nenhum |
| Q-02 | Fiado | [C] | Fiado completo fica fora; cadastro de cliente vinculado fica no MVP. | Usuário | Nenhum |
| Q-03 | Provedor fiscal | [H] | API fiscal com sandbox e cobrança por uso; candidatos: Focus NFe, Nuvem Fiscal, PlugNotas, NFE.io. | Usuário/Arquitetura | Fatia fiscal: escolha do adaptador substituível e ambiente de sandbox |
| Q-04 | Pix e link | [H] | Mesmo provedor, cada loja usa própria conta; candidatos Mercado Pago, Asaas e Efí. | Usuário/Arquitetura | Fatia de pagamentos: escolha do adaptador substituível e sandbox |
| Q-05 | Cobrança recorrente da assinatura | [H] | Asaas ou similar. | Usuário/Arquitetura | Fatia de assinatura: antes da primeira loja pagar |
| Q-06 | Volume | [H] | Piloto com 1 a 5 lojas, até 300 pedidos/dia por loja e pico de 60 pedidos/hora; meta de 500 lojas no primeiro ano. | Usuário/Arquitetura | Fatia de infraestrutura: revisão com uso real da primeira loja |
| Q-07 | Infraestrutura | [H] | Ambiente local no desenvolvimento; nuvem gerenciada no Brasil, PostgreSQL gerenciado e backup diário na arquitetura. | Arquitetura | Fatia de infraestrutura: antes da implantação além do ambiente local |
| Q-08 | Obrigações fiscais | [P] | Conversa com contador antes da fatia fiscal; até lá, dados de teste em sandbox. | Contador/Usuário | Fatia fiscal: antes de emitir com dados reais |
| Q-09 | Prazo e orçamento | [C] | Sem data-alvo; um único desenvolvedor e sem clientes; custo mensal mínimo e fatias pequenas. | Usuário | Nenhum |

## Requisitos não funcionais
| Id | Estado | Categoria | Requisito | Como medir |
|---|---|---|---|---|
| RNF-01 | [C] | Dispositivos | Todas as telas funcionam em celular, tablet e computador. | Teste manual nos três tipos em todas as telas MVP. |
| RNF-02 | [C] | Isolamento | Dados e configurações não vazam entre lojas. | 100% dos testes multi-tenant rejeitam dados de outra loja. |
| RNF-03 | [C] | Segurança | Permissões são validadas no servidor. | Nenhuma operação sensível passa sem autorização confirmada no servidor. |
| RNF-04 | [C] | Auditoria | Ações sensíveis registram usuário, hora e autorizador. | Auditoria presente em 100% dos casos sensíveis definidos. |
| RNF-05 | [C] | Desempenho | Pedido típico em até 20 s e venda simples em até 10 s, até comanda sair. | Cronometrar 30 vendas típicas e 30 vendas simples no piloto. |
| RNF-06 | [C] | Impressão | Falha não perde pedido silenciosamente. | Documento falho permanece na fila até reprocessamento ou descarte autorizado. |
| RNF-07 | [C] | Responsividade | Cada toque responde visualmente em menos de 200 ms. | Teste com rede instável verifica 100% das interações críticas. |
| RNF-08 | [C] | Métrica de caixa | Diferença de fechamento é registrada por forma de pagamento. | Relatório por fechamento mostra conferido, sistema e diferença. |
| RNF-09 | [C] | Qualidade de lançamento | Pedidos corrigidos/cancelados por erro são medidos. | Relatório diário separa correção e cancelamento por origem. |
| RNF-10 | [C] | LGPD | Dados pessoais têm finalidade, acesso limitado, exportação e exclusão controlada. | Auditoria mostra consentimento ou base definida, acesso permitido e exclusão rastreada. |
| RNF-11 | [C] | Backup e recuperação | Backups são feitos diariamente e restauração é testada. | Backup diário concluído; restauração em ambiente isolado recupera dados de teste. |
| RNF-12 | [C] | Autenticação | Sessão usa senha com hash seguro, bloqueio após tentativas, expiração e segundo fator opcional para Proprietário. | Testes cobrem hash seguro, bloqueio, expiração e segundo fator opcional. |
| RNF-13 | [C] | Funcionamento offline | Operações locais são identificadas como disponíveis ou pendentes. | Teste sem rede comprova operação local, fila, reconciliação e ausência de duplicidade. |
| RNF-14 | [C] | Tempo real | PDV, cozinha e cardápio digital recebem atualização sem recarregar a tela. | Pedido confirmado aparece na cozinha em menos de 1 s, medido no piloto. |
| RNF-15 | [C] | PWA instalável | O sistema possui manifesto, ícones e service worker; pode ser instalado em computador, tablet e celular a partir do navegador. A versão instalada abre em janela própria, mas o uso pelo navegador comum não exige instalação. | Teste instala em Chrome/Edge no computador e Android e em Safari no iPhone/iPad; auditoria PWA não apresenta erro. |
| RNF-16 | [C] | Atualização segura de versão | Nova versão nunca é aplicada no meio de uma venda ou com eventos pendentes de sincronização. O operador vê aviso de versão disponível e a atualização ocorre somente com a fila vazia. | Teste publica versão nova com PDV aberto e eventos pendentes; nenhum evento é perdido e nenhuma venda é interrompida. |

## Restrições técnicas
| Id | Estado | Restrição | Como é verificada |
|---|---|---|---|
| RT-01 | [D] | Laravel Rust full-stack, em projeto único. Exceção aprovada: serviço interno de WhatsApp em Node/TypeScript na pasta `servicos/whatsapp/` do mesmo repositório, sem regra de negócio (D-17) | Revisão do repositório e versão fixada em todas as fases |
| RT-02 | [D] | Frontend do framework: Inertia + React + TypeScript + Vite + Tailwind CSS | Revisão do repositório e testes do frontend |
| RT-03 | [D] | Regra de negócio somente em módulos Rust independentes da camada web | Dependência testada; módulos não importam framework web |
| RT-04 | [D] | Versão do framework fica fixada; atualização ocorre só em tarefa própria com todos os testes | Pipeline exige suíte completa antes e depois da atualização |
| RT-06 | [C] | Antes do núcleo, executar prova técnica curta dos maiores riscos, sem executar agora | Requisito registrado para aprovação posterior; teste não feito nesta etapa |
| RT-07 | [C] | Prova técnica cobre autenticação multi-tenant, tempo real PDV-cozinha, fiscal sandbox, Pix sandbox e fila de impressão | Plano de prova contém os cinco pontos e critérios de passagem |

## Integrações
| Id | Estado | Sistema | Direção | Quem inicia | Se falhar |
|---|---|---|---|---|---|
| INT-01 | [C] | NFC-e fiscal | Bidirecional | Venda | Mantém documento pendente conforme contingência RF-14 |
| INT-02 | [C] | Pix com confirmação automática (modo 2, RF-11) | Bidirecional | Venda | Mantém pagamento pendente e avisa operador |
| INT-07 | [D] | Pix pela chave (modo 1, RF-10): BR Code montado no próprio sistema, sem provedor | Nenhuma chamada externa; o QR Code é lido pelo aplicativo do banco do cliente | Venda | Não há falha de integração; sem confirmação do operador a venda fica pendente |
| INT-08 | [D] | E-mail de aviso aos proprietários (RN-16) | Saída | Alteração da chave Pix ou das credenciais | Alteração continua registrada em auditoria; envio fica na fila para nova tentativa |
| INT-03 | [C] | Link de pagamento | Bidirecional | Venda | Mantém pagamento pendente e avisa operador |
| INT-04 | [P] | iFood e apps futuros | Bidirecional | Canal | Mantém pedido pendente ou aplica regra homologada futura |
| INT-05 | [C] | Impressora térmica | Saída | Sistema local | Documento entra em fila e operador é avisado |
| INT-06 | [D] | WhatsApp por QR Code (não oficial, serviço próprio com Baileys, D-17) | Bidirecional | Cliente escreve ou pedido muda de status | Estado "desconectado", aviso à loja; mensagens a enviar ficam em fila com prazo de validade; pedidos seguem |

## Dependências e riscos
| Id | Descrição | Probabilidade | Impacto | Resposta |
|---|---|---|---|---|
| R-01 | Framework em beta pode mudar | Alta | Alto | Fixar versão e atualizar em tarefa própria |
| R-02 | Integração fiscal depende de provedor homologado | Média | Alto | Adaptador substituível e contingência fiscal |
| R-03 | Impressão USB/rede depende de conexão local | Média | Médio | Agente local ou equivalente decidido na arquitetura |
| R-12 | Bloqueio do número da loja pelo WhatsApp na conexão por QR Code (não oficial) | Média | Médio | Modo opcional, aviso na ativação, cardápio por link como reserva, versão do Baileys fixada; sem envio em massa nem a quem não escreveu, limites por loja |
| R-13 | Quebra da conexão por QR Code por mudança do WhatsApp | Média | Médio | Modo opcional, aviso na ativação, cardápio por link como reserva, versão do Baileys fixada |
| R-14 | Pix pela chave confirmado sem o dinheiro ter caído (erro ou fraude do operador) | Média | Médio | Tela explica que o sistema não confirma; confirmação com usuário e horário em auditoria; pendentes destacados no fechamento; Pix pela chave conferido à parte no fechamento |
| R-15 | Chave Pix trocada por alguém com acesso indevido, desviando recebimentos | Baixa | Alto | Só o Proprietário altera, com senha de novo; auditoria com valores mascarados; e-mail a todos os proprietários |

## Rastreabilidade
| Requisito | Origem | Regras | Casos de uso | Histórias |
|---|---|---|---|---|
| RF-01 | Configuração da loja | RN-01, RN-02 | UC-01 | Pendente |
| RF-02 | Produto de lanchonete; Métricas do MVP | RN-05, RN-11 | UC-08 | Pendente |
| RF-03/RF-04 | Produto de lanchonete | RN-05 | UC-08 | Pendente |
| RF-05 | Delivery próprio | RN-06 | UC-07 | Pendente |
| RF-06/RF-07/RF-08 | Impressão | RN-07, RN-08, RN-09, RN-14 | Pendente | Pendente |
| RF-09 | Objetivo e sucesso | RN-03 | UC-02, UC-03 | Pendente |
| RF-10/RF-11 | Objetivo e sucesso; Arquitetura obrigatória; pedido de 2026-12-07 (Pix em dois modos) | RN-01, RN-15, RN-16 | UC-04 | H38, H100 a H102; H75 a H77 |
| RF-12/RF-13 | Objetivo e sucesso; Produto de lanchonete; Dados | RN-05 | Pendente | Pendente |
| RF-14 | Objetivo e sucesso; Arquitetura obrigatória | RN-01 | UC-05 | Pendente |
| RF-15 | Objetivo e sucesso; Produto de lanchonete | RN-05 | UC-06 | Pendente |
| RF-16/RF-17 | Configuração da loja | RN-01 | Pendente | Pendente |
| RF-18 | Impressão | RN-07, RN-08, RN-09 | Pendente | Pendente |
| RF-19 | Pessoas e perfis; Acesso e permissões | RN-01, RN-02, RN-03, RN-04 | Pendente | Pendente |
| RF-20 | Problema; Objetivo e sucesso | RN-01 | Pendente | Pendente |
| RF-21 | Objetivo e sucesso; Acesso e permissões | RN-13 | Pendente | Pendente |
| RF-22 | Pessoas e perfis; Perguntas em abertas | RN-01 | Pendente | Pendente |
| RF-23 | Métricas do MVP; Experiência de uso | RN-09, RN-12 | Pendente | Pendente |
| RF-24 | Acesso e permissões | RN-03, RN-04 | UC-09 | Pendente |
| RF-25 | Cadastros e fiado; Dados | RN-10 | Pendente | Pendente |

## Casos de uso
### UC-01 Criar loja
Ator: P-01.
Pré-condição: proprietário autenticado.
Fluxo principal:
1. Informar dados da loja.
2. Escolher modelo pronto.
3. Criar perfis padrão.
4. Aplicar configuração inicial.
Erros: dados inválidos impedem criação sem duplicata.

### UC-02 Abrir caixa
Ator: P-01, P-02 ou P-03 atribuído.
Pré-condição: caixa fechado e usuário autorizado.
Fluxo principal:
1. Selecionar caixa.
2. Informar valor inicial.
3. Registrar abertura.
Erros: caixa já aberto recusa segunda abertura.

### UC-03 Fechar caixa
Ator: P-01, P-02 ou P-03 atribuído.
Pré-condição: caixa aberto.
Fluxo principal:
1. Informar valor conferido por forma.
2. Comparar com valor registrado.
3. Registrar diferença e justificativa.
4. Fechar caixa.
Erros: conferência incompleta impede fechamento.

### UC-04 Receber venda
Ator: P-01, P-02 ou P-03.
Pré-condição: venda com total conhecido.
Fluxo principal:
1. Selecionar formas de pagamento.
2. Informar valores e troco.
3. Confirmar recebimento.
4. Atualizar caixa e estoque.
Erros: soma diferente do total impede confirmação.

### UC-05 Emitir NFC-e
Ator: P-01, P-02 ou P-03 na venda.
Pré-condição: venda válida e dados fiscais disponíveis.
Fluxo principal:
1. Gerar dados fiscais da venda.
2. Enviar ao adaptador fiscal.
3. Guardar XML, protocolo ou rejeição.
4. Atualizar documento da venda.
Erros: rejeição mantém documento pendente; contingência segue RF-14.

### UC-06 Pedido pelo cardápio digital
Ator: Cliente final.
Pré-condição: cardápio publicado e produto disponível.
Fluxo principal:
1. Abrir loja por link ou QR Code.
2. Escolher produto e opções.
3. Informar observação e entrega ou retirada.
4. Escolher pagamento.
5. Confirmar pedido.
Erros: opção obrigatória ou pagamento inválido impede confirmação.

### UC-07 Entregar pedido próprio
Ator: P-02 ou P-03.
Pré-condição: pedido com endereço ou retirada.
Fluxo principal:
1. Calcular taxa configurada.
2. Informar tempo estimado.
3. Associar entregador.
4. Atualizar status até conclusão.
Erros: endereço incompleto impede entrega.

### UC-08 Montar pedido de lanchonete
Ator: P-02 ou P-03.
Pré-condição: produto ativo.
Fluxo principal:
1. Selecionar produto.
2. Escolher opções obrigatórias.
3. Adicionar adicionais pagos ou gratuitos.
4. Informar observação.
5. Confirmar pedido.
Erros: opção obrigatória não escolhida impede confirmação.

### UC-09 Cancelar ou estornar venda
Ator: P-01, P-02 ou P-03 com autorização.
Pré-condição: venda registrada e ainda não revertida.
Fluxo principal:
1. Selecionar a venda.
2. Informar o motivo.
3. Obter autorização de Gerente ou Proprietário quando o ator for P-03.
4. Reverter caixa e estoque e cancelar a NFC-e quando houver.
5. Registrar a ação em auditoria.
Erros: venda já revertida ou autorização recusada impede a operação.