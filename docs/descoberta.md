# Descoberta — Sistema Lancheiro

Registro vivo da entrevista. Cada item tem um estado: `[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto.

Última atualização: 2026-12-07

## Resumo em linguagem simples
Sistema SaaS self-service para lojas independentes configurarem operação, canais e dispositivos. O lançamento começa em lanchonetes e hamburguerias. O núcleo inclui caixa, fornecedores e compras com custo, NFC-e, cardápio por link/QR Code, fichas e comandas impressas, Pix/link de pagamento e baixa automática. O MVP não inclui iFood, TEF ou totem; integração de delivery, TEF e totem entram depois. Tudo é ativável por loja.

## Problema
- [C] Comerciantes usam ferramentas desconectadas para vender, controlar estoque, registrar fiado, administrar caixa e emitir documentos fiscais.
- [C] Falta visibilidade sobre lucro real: margem por produto, CMV e fluxo de caixa não são confiáveis.
- [C] A operação perde dinheiro por estoque desatualizado, vencimento, descontos e cancelamentos sem controle e fiado esquecido.
- [C] Pedidos anotados manualmente causam atraso, erro e perda de comandas.
- [C] Emissão fiscal pode ser improvisada ou inexistente.
- [C] O sistema é SaaS self-service: cada dono cria sua própria loja independente, sem vitrine única compartilhada.
- [C] O segmento inicial é lanchonete/hamburgueria, mas todas as capacidades variam por loja.
- [C] O nome do projeto é Lancheiro.
- [C] Pedidos chegam simultaneamente por balcão, mesa, WhatsApp e apps de delivery no horário de pico.
- [C] Operadores podem anotar ou redigitar pedidos manualmente em canais separados.
- [C] Dor principal: pedido errado, atraso, comanda perdida e caixa incompatível com vendas do dia.
- [C] Ingredientes consumidos não são conhecidos com confiança ao final do dia.
- [C] Prioridade: integrar canais no mesmo fluxo operacional, com velocidade no PDV.
- [C] iFood tem peso especial no segmento inicial, mas entra depois do núcleo.
- [H] PDV, comanda, impressão por setor e estoque poderão servir como base para bar e adega.

## Objetivo e sucesso
- [C] Permitir que cada loja crie conta e configure a operação pelo próprio sistema.
- [C] Unificar pedidos vindos do PDV, mesa, balcão, WhatsApp e apps no mesmo fluxo de estoque, cozinha e impressão.
- [C] Registrar abertura, movimentações e fechamento do caixa por forma de pagamento.
- [C] Relacionar fornecedores, compras, entradas e custo dos itens no estoque.
- [C] Emitir NFC-e real por provedor fiscal substituível.
- [C] Receber pedidos de cardápio digital por link ou QR Code sem redigitação.
- [C] Emitir ficha de consumo e comanda de produção.
- [C] Receber Pix e link de pagamento por API e baixar automaticamente a venda correspondente.
- [C] Dar ao dono controle operacional e financeiro por loja.
- [C] Entregar rapidez suficiente para funcionários manterem o caixa sem atrito.
- [C] Impedir que pedidos sejam digitados novamente ao migrar de um canal para a operação interna.
- [C] Permitir identificar pedido errado, atrasado, perdido ou não reconciliado ao fechar o caixa.
- [C] Rastrear consumo de ingredientes por venda, conforme receitas configuradas pela loja.
- [C] Separar funções por perfil e exigir autorização adicional em ações sensíveis.
- [C] Metas quantitativas: pedido típico em até 20 segundos, venda simples em até 10 segundos e resposta visual em menos de 200 ms.

## Restrições (prazo, orçamento, infraestrutura, legais, volume)
- [C] País inicial confirmado: Brasil.
- [C] Prazo não definido e sem data-alvo.
- [C] Um único desenvolvedor e nenhum cliente ativo durante o desenvolvimento inicial.
- [C] MVP deve usar fatias pequenas e utilizáveis, não um bloco único.
- [C] Ordem inicial proposta no planejamento: criar loja, produtos, PDV de balcão, caixa e impressão de comanda.
- [C] Custo fixo mensal mínimo deve ser evitado; provedores com teste gratuito ou cobrança por uso são preferidos.
- [H] Volume piloto: 1 a 5 lojas, até 300 pedidos/dia por loja e pico de 60 pedidos/hora.
- [H] Meta de 500 lojas no primeiro ano.
- [H] Infraestrutura: nuvem gerenciada no Brasil, PostgreSQL gerenciado e backup diário.
- [P] Obrigações fiscais: validar regime tributário das lojas, NFC-e do estado piloto, certificado A1 e IBS/CBS com contador antes do piloto.

## Fora do escopo
- [C] iFood e outros marketplaces não são parte do núcleo do MVP.
- [C] TEF e maquininhas integradas não são parte do MVP.
- [C] Totem de autoatendimento não é parte do MVP.
- [C] Cenários específicos de bar e adega não fazem parte da primeira entrega.
- [P] Demais itens descartados ainda não definidos.
- [C] Itens fora do MVP além dos listados serão avaliados caso a caso após o piloto.

## Contradições encontradas
| O que foi dito | Onde conflita | Resolução |
|---|---|---|
| Cenário único de estabelecimento | O produto exige lojas independentes e parametrizadas | [C] Não haverá cenário fixo; cada opção varia por loja |
| Plataforma multi-segmento desejada | Especialistas tendem a vencer em um segmento | [C] Arquitetura multi-loja; lançamento inicial em lanchonete/hamburgueria |
| TEF integrado desejado | Não pode atrasar o núcleo do MVP | [C] TEF fica na arquitetura futura; cartão manual entra no MVP |

## Perguntas em abertas
| Id | Pergunta | Quem responde | Bloqueia o quê | Estado |
|---|---|---|---|---|
| Q-05 | Provedor de cobrança recorrente da assinatura | Usuário | Provedor da assinatura; Arquitetura | [H] Asaas ou similar; escolha final na arquitetura. Pesquisa de 2026-12-09 recomenda Asaas (Parte 2 de docs/pesquisa-pagamentos-fiscal-hospedagem.md) |
| Q-06 | Volume esperado | Usuário | Infraestrutura e capacidade | [H] Piloto com 1 a 5 lojas, até 300 pedidos/dia por loja e pico de 60 pedidos/hora; 500 lojas no primeiro ano |
| Q-07 | Infraestrutura inicial | Usuário | Arquitetura | [H] Nuvem gerenciada no Brasil, PostgreSQL gerenciado e backup diário; fornecedor definido na arquitetura. Pesquisa de 2026-12-09 recomenda Oracle Always Free no piloto e Magalu Cloud com lojas pagantes (Parte 5 de docs/pesquisa-pagamentos-fiscal-hospedagem.md) |
| Q-03 | Qual provedor fiscal substituível será usado no piloto? | Usuário | Validação fiscal; Arquitetura | [H] API fiscal com sandbox e cobrança por uso; candidatos Focus NFe, Nuvem Fiscal, PlugNotas, NFE.io. Pesquisa de 2026-12-09 recomenda Focus NFe e, depois, emissor próprio (Parte 3 de docs/pesquisa-pagamentos-fiscal-hospedagem.md) |
| Q-04 | Provedor Pix e link de pagamento | Usuário | Validação de pagamentos; Arquitetura | [H] Mesmo provedor para Pix e link; candidatos Mercado Pago, Asaas e Efí; [D] dinheiro da venda nunca passa por conta da plataforma. Pesquisa de 2026-12-09 recomenda Mercado Pago com OAuth (Parte 1 de docs/pesquisa-pagamentos-fiscal-hospedagem.md) |

## Histórico das rodadas
| Data | Assuntos | O que mudou no entendimento |
|---|---|---|
| 2026-12-07 | Início da descoberta | Projeto criado como repositório vazio; nenhum requisito confirmado. |
| 2026-12-07 | Problema, públicos, concorrentes e integrações | Confirmados: desorganização operacional, perfis principais, prioridade do iFood e necessidade de canais de venda comuns. |
| 2026-12-07 | Segmento inicial e dor diária | Confirmados: lanchonete/hamburgueria, canais balcão, mesa, WhatsApp e iFood, comanda, cozinha, impressão e rastreamento de estoque. |
| 2026-12-07 | Correção de escopo | Confirmado: SaaS self-service multi-loja independente; cenários são parametrizados por loja; iFood após o núcleo. |
| 2026-12-07 | Requisitos do núcleo | Confirmados: caixa, fornecedores e compras, NFC-e real, cardápio QR/link, ficha e comanda impressas, Pix/link com baixa automática. Confirmados futuros: iFood, TEF, maquininhas e totem. |
| 2026-12-07 | Usuários e permissões | Confirmados: quatro perfis padrão, permissões granulares, limites, auditoria, contador multi-loja e autorização no servidor por tenant. Confirmado também: país inicial Brasil. |
| 2026-12-07 | Impressão térmica | Adicionados requisitos de impressão térmica, incluindo suporte a impressoras não fiscais, formatos, comunicação ESC/POS, cadastro de impressoras e pontos de impressão na loja. |
| 2026-12-07 | Configuração da loja | Adicionados requisitos de configuração da loja, incluindo onboarding self-service, modelos prontos, PDV, mesa, WhatsApp e módulos ativáveis por loja. |
| 2026-12-07 | Produto de lanchonete | Adicionados requisitos para produtos de lanchonete, incluindo adicionais, complementos, opções obrigatórias, combos e observações. |
| 2026-12-07 | Delivery próprio | Adicionados requisitos para delivery próprio, incluindo registro de endereço, taxa de entrega, tempo estimado, associação a entregador e status operacional específico. |
| 2026-12-07 | Cadastros e fiado | Atualizado para: fiado completo fora do MVP, cadastro de cliente vinculado à venda no MVP, base do cliente reutilizável na fase seguinte de fiado, fiado completo na fase seguinte com limite de crédito, cobrança, baixa parcial e inadimplência. |
| 2026-12-07 | Métricas do MVP | Adicionadas métricas principais e de apoio do MVP, incluindo tempo de lançamento da venda no PDV, conclusão de pedidos típicos em até 20 segundos, venda simples em até 10 segundos, resposta da tela em menos de 200 ms, diferença entre valor conferido e registrado, percentual de pedidos corrigidos ou cancelados por erro de lançamento. Volume de vendas não será métrica do MVP. |
| 2026-12-07 | Integrações futuras e arquitetura obrigatória | Adicionadas integrações futuras (iFood, 99Food, Keeta, Rappi, aiqfome, TEF, maquininhas e totem) e arquitetura obrigatória (camadas substituíveis por adaptador de provedor ou canal). |
| 2026-12-07 | Correção pré-Gate 2 | Recriadas as seções Configuração da loja, Produto de lanchonete, Delivery próprio, Cadastros e fiado e Métricas do MVP. Incluídas Integrações futuras e Arquitetura obrigatória. Requisitos ampliados com caixa, recebimento, fiscal, estoque, cartão, mesa, WhatsApp, SaaS e operação offline. |

## Impressão
- [C] MVP suporta impressoras térmicas não fiscais por USB e rede.
- [C] Formatos suportados: 58 mm e 80 mm.
- [C] Comunicação usa padrão ESC/POS.
- [C] NFC-e e DANFE NFC-e são impressos em térmica não fiscal usada pela loja.
- [C] Impressora fiscal ECF fica fora do MVP.
- [C] Loja cadastra quantas impressoras quiser e associa cada uma a um ponto.
- [A] Solução local para USB e rede, agente ou equivalente, será decidida na arquitetura.
- [C] Navegador não acessa diretamente impressora local sem componente intermediário.

### Pontos de impressão
- [C] Caixa: cupom fiscal, comprovante de venda e pagamento, fechamento, sangria e suprimento.
- [C] Balcão: ficha de consumo, senha ou comprovante de retirada e pré-conta.
- [C] Cozinha: comanda de produção.

### Cozinha por estação
- [C] Separação por estação é opcional e desligada por padrão.
- [C] Sem separação, pedido inteiro sai em uma comanda única.
- [C] Com separação ativada, dono cria estações e liga categorias de produto.
- [C] Uma estação pode ter impressora própria; duas estações podem compartilhar impressora física.
- [C] Categoria sem estação definida usa estação padrão.
- [C] Destino é definido na configuração e não pelo operador a cada pedido.
- [C] Comanda contém estação, mesa/comanda, número do pedido, itens e observações.

### Regras gerais de impressão
- [C] Cada tipo de documento é ativável por loja e ponto de impressão.
- [C] Reimpressão existe e registra usuário responsável e data/hora.
- [C] Falha avisa operador e mantém pedido na fila.
- [C] Falha não perde pedido silenciosamente.

## Pessoas e perfis
| Perfil | Quem é | O que precisa | Estado |
|---|---|---|---|
| Proprietário | Primeiro administrador da loja | Acesso total da loja, plano, dados fiscais e usuários | [C] |
| Gerente | Operador administrativo autorizado | Operar dia a dia, caixa, estoque, fiscal e vendedores | [C] |
| Vendedor | Operador comercial | Vender, receber no próprio caixa e consultar próprias vendas | [C] |
| Contador | Profissional externo autorizado | Ler financeiro/fiscal e exportar XMLs e relatórios | [C] |
| Cliente final | Consumidor presencial ou por delivery | Pedido rápido e atendimento confiável | [C] |
| Administrador da plataforma | Operador do SaaS | Planos, assinaturas, suporte e indicadores | [C] |

## Acesso e permissões
- [C] Toda loja nova inicia com Proprietário, Gerente, Vendedor e Contador.
- [C] Toda loja possui pelo menos um Proprietário.
- [C] Proprietário não pode ser excluído enquanto existir como único proprietário.
- [C] Somente Proprietário altera plano, assinatura, dados fiscais, configuração geral e proprietários.
- [C] Proprietário pode ajustar permissões padrão e criar novos perfis.
- [C] Gerente opera vendas, caixa, produtos, estoque, compras, fiscal e relatórios operacionais.
- [C] Gerente não altera configuração geral da loja, plano, gerentes ou proprietários.
- [C] Gerente vê lucro e margem somente após liberação do Proprietário.
- [C] Gerente pode configurar impressoras e estações sem alterar configuração geral da loja.
- [C] Vendedor opera apenas próprias vendas e caixa atribuído.
- [C] Vendedor não acessa compras, financeiro geral, usuários ou configurações gerais.
- [C] Desconto acima do limite, cancelamento, estorno e reabertura exigem autorização imediata.
- [C] Contador tem somente leitura em financeiro e fiscal e pode exportar dados autorizados.
- [C] Contador nunca vê lucro ou margem.
- [C] Contador não vende, não altera dados e não acessa usuários ou configurações gerais.
- [C] Acesso sensível usa limites, auditoria e autorização no servidor dentro do tenant.
- [C] Mesmo login de Contador pode atender várias lojas com dados isolados.

## Dados
- [C] Pedido relaciona loja, canal, itens, opções, observações, status, pagamento e origem.
- [C] Cliente pode ser vinculado à venda, mesmo sem fiado no MVP.
- [C] Produto possui categoria, preço, composição e configurações opcionais.
- [C] Compra relaciona fornecedor, itens, custo e entrada no estoque.
- [C] Caixa relaciona sessão, movimentações e totais por forma de pagamento.
- [C] Venda registra pagamento, documento fiscal e impressões aplicadas.
- [C] Configuração de loja e dados operacionais são isolados por tenant.

## Experiência de uso
- [C] Toda tela funciona em celular, tablet e computador.
- [C] A interface responde visualmente em menos de 200 ms em operação crítica.
- [C] Postos podem usar tela ou impressora térmica.
- [C] Onboarding usa modelos prontos configuráveis.
- [C] Interface do MVP prioriza velocidade no PDV no horário de pico.

## Configuração da loja
- [C] Proprietário cria a loja sozinho, sem atendimento manual.
- [C] Na criação, escolhe um modelo pronto: Só delivery, Balcão + mesas ou Hamburgueria completa.
- [C] O modelo aplica a configuração inicial; tudo pode ser alterado depois.
- [C] Módulos ativáveis separadamente por loja: mesa, WhatsApp, cardápio digital, impressão térmica, Pix, link de pagamento, delivery, fiscal, perfis personalizados, cozinha por estação.
- [C] Mesa é opcional. Ligada: mapa de ocupação, garçom lançando pedido, comanda por mesa ou por pessoa, divisão de conta igual, por item ou por pessoa, cada recurso ativável separadamente. Desligada: loja opera só balcão e delivery.
- [C] WhatsApp é parametrizável: desligado; operador digitando o pedido; link do cardápio digital; API oficial com pedido automático.
- [C] Valores padrão: mesa desligada, WhatsApp com operador manual, impressora opcional, cozinha por estação desligada, TEF, totem e iFood desligados.

## Produto de lanchonete
- [C] Adicionais pagos e gratuitos por produto.
- [C] Complementos e opções obrigatórias (ex.: ponto da carne).
- [C] Combos com itens, opções e preço próprio.
- [C] Observação livre por item.
- [C] Essas configurações aparecem igual no PDV, no cardápio digital e na comanda de produção.
- [C] Ficha técnica: cada produto e adicional tem composição de ingredientes, usada para baixa de estoque e cálculo de CMV.

## Delivery próprio
- [C] Pedido registra endereço do cliente.
- [C] Taxa de entrega fixa, por bairro ou por distância, mostrada ao cliente antes da confirmação.
- [C] Tempo estimado informado ao operador e ao cliente.
- [C] Entregador associado ao pedido.
- [C] Status do pedido consultável e atualizável até a conclusão.
- [C] Retirada no local não exige endereço nem entregador.

## Cadastros e fiado
- [C] Fiado completo fica fora do MVP.
- [C] MVP tem cadastro de cliente vinculado à venda, base para o fiado depois.
- [C] Fase seguinte: limite de crédito, cobrança, baixa parcial e inadimplência.

## Métricas do MVP
- [C] Principal: tempo de lançamento da venda no PDV.
- [C] Pedido típico de balcão (2 a 3 itens, com adicional, um pagamento): até 20 segundos, do primeiro toque até a comanda sair na cozinha.
- [C] Venda simples de 1 item sem adicional: até 10 segundos.
- [C] Resposta visual a cada toque: abaixo de 200 ms, mesmo com rede instável.
- [C] Apoio: diferença entre valor conferido e valor registrado no fechamento de caixa.
- [C] Apoio: percentual de pedidos corrigidos ou cancelados por erro de lançamento.
- [C] Volume de vendas não é métrica do MVP.

## Integrações futuras
- [C] Apps de delivery: iFood, 99Food, Keeta, Rappi, aiqfome.
- [C] TEF e maquininhas integradas.
- [C] Totem de autoatendimento.

## Arquitetura obrigatória
- [C] Fiscal, pagamentos e canais de venda usam adaptadores substituíveis; trocar de provedor não reescreve o fluxo principal.
- [C] Todo pedido, de qualquer canal, entra no mesmo formato e segue o mesmo fluxo de estoque, cozinha e impressão.
- [C] Totem reutiliza pedido, pagamento e impressão do núcleo.
- [C] TEF envia o valor ao terminal e baixa a venda pelo retorno.
- [D] O dinheiro da venda nunca transita por conta da plataforma.
- [D] Stack: Laravel Rust full-stack com Inertia, React, TypeScript, Vite e Tailwind; regra de negócio somente no Rust.
- [D] Versão do framework fixada; atualização só em tarefa própria com todos os testes.
- [D] Regra de negócio em módulos Rust independentes da camada web.
- [D] Prova técnica antes do núcleo: autenticação multi-tenant, tempo real entre PDV e cozinha, API fiscal e API Pix em sandbox, fila de impressão.
