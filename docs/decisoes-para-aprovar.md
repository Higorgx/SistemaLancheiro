# Decisões para aprovar

Atualizado em: 2026-12-09

As decisões marcadas [A] em `docs/decisoes.md` foram tomadas pelo agente para não parar o trabalho. Cada uma vale até você aprovar ou mudar. Uma linha por decisão: o que foi decidido e o que muda se você discordar. Detalhes e alternativas estão na própria decisão, em `docs/decisoes.md`.

Marcas:
- **Dinheiro:** valor cobrado, pago, troco, caixa, custo ou relatório financeiro.
- **Permissão:** quem pode ver ou fazer.
- **Dados pessoais:** dados de cliente ou de pessoa da loja.
- **Isolamento:** separação entre lojas.

## Revise primeiro

As que mexem com dinheiro, permissão, dados pessoais ou isolamento entre lojas: D-25, D-26, D-29, D-35, D-36, D-37, D-39, D-41, D-42, D-44, D-45, D-48, D-49, D-55, D-56, D-60, D-62, D-64, D-66, D-90, D-91, D-92, D-94, D-95 e D-96.

## Todas

| Id | O que foi decidido | Se você discordar | Marca |
|---|---|---|---|
| D-05 | Tempo real em produção ainda sem escolha: no desenvolvimento, Reverb local; em produção, gerenciado (Laravel Cloud) ou polling de 2 a 3 s. | Nada muda até a publicação; a escolha define custo de hospedagem e o atraso da tela da cozinha. | — |
| D-11 | PostgreSQL desta máquina num container próprio (porta 55432), sem superusuário. | Só o ambiente de desenvolvimento muda; o sistema não. | — |
| D-12 | Agente de impressão no mesmo repositório do sistema. | Separar em outro repositório; sem efeito para a loja. | — |
| D-13 | Nos testes, os papéis do banco são trocados dentro da transação. | Só os testes mudam. | — |
| D-14 | Testes de navegador com o Chrome instalado na máquina. | Baixar o navegador do Playwright; só os testes mudam. | — |
| D-15 | Agente de impressão com TLS em Rust puro (`rustls` com `ring`). | Trocar a biblioteca; exige compilador C na máquina que compila o agente. | — |
| D-16 | Agente roda por `cargo run --example agente_impressao`. | Virar pacote próprio com instalador (fica melhor para distribuir às lojas). | — |
| D-20 | Bibliotecas da interface: Radix sem estilo, ícones lucide e motion. | Trocar bibliotecas; muda o código das telas, não o comportamento. | — |
| D-21 | Tema e menu recolhido guardados no aparelho, por pessoa. | Guardar no servidor: o tema seguiria a pessoa entre aparelhos. | — |
| D-22 | Pessoas de demonstração com nome de gente; cardápio de exemplo veio com o catálogo. | Só os dados de demonstração mudam. | — |
| D-24 | A fila local do aparelho separa os eventos por loja e por pessoa; nada é apagado. | Mandar tudo junto exigiria o servidor aceitar evento de outra loja; bloquear a troca de pessoa travaria o caixa. | Isolamento |
| D-25 | O papel do banco da loja lê e altera `users`, `sessions` e `cache` fora da RLS; reavaliar antes da primeira loja real. | Fechar agora com RLS em `users` ou conexão separada; mais trabalho antes da F15. | Isolamento, Permissão |
| D-26 | O cadastro de loja roda com o papel de plataforma, que só insere em perfis e configurações, sem ler. | Outro desenho do cadastro; o atual impede a plataforma de ler dados de loja. | Isolamento |
| D-27 | O que cada um dos três modelos prontos liga (mesa, delivery, cardápio, WhatsApp, link, estação). | Ajustar a lista; muda só o começo da loja, tudo é reconfigurável. | — |
| D-28 | Loja nova pelo cadastro; quem já tem conta cria pela escolha de lojas. | Outro caminho de criação. | — |
| D-29 | Perfil personalizado recebe só permissões do Gerente; limite de desconto em percentual inteiro. | Liberar mais permissões a perfis próprios (inclusive as do Proprietário). | Permissão |
| D-30 | Teste de "categoria com produtos não exclui" entrou com a tabela de produtos. | Nada muda; foi ordem de trabalho. | — |
| D-31 | "Publicar o produto" é deixá-lo disponível; indisponível pode ficar como rascunho. | Criar um estado "publicado" separado. | — |
| D-32 | Combo é um produto marcado, com itens fixos e escolhas de outros produtos; combo não entra em combo. | Outro modelo de combo; mudaria cadastro, PDV e comanda. | — |
| D-33 | A venda é conferida pela versão do catálogo que o aparelho usou (preço da época vale). | Conferir pelo catálogo atual: venda feita sem internet antes de mudar o preço seria recusada. | Dinheiro |
| D-34 | O caixa é do aparelho e abre na tela Caixa. | Cadastro de caixas numerados. | — |
| D-35 | Pagamento é evento separado da venda; a venda fica pendente até quitar; só dinheiro passa do total (troco). | Outra regra de troco ou de pagamento parcial. | Dinheiro |
| D-36 | Proprietário e Gerente operam qualquer caixa; Vendedor e perfis próprios só o que abriram. | Deixar outros perfis operarem qualquer caixa. | Permissão, Dinheiro |
| D-37 | Pix da loja: senha antes de qualquer validação, 5 tentativas por minuto, auditoria com a chave mascarada. | Outra proteção para trocar a chave Pix. | Dinheiro, Permissão |
| D-38 | O código Pix é montado pelo sistema, conferido por vetores de teste; QR com a biblioteca `uqr`. | Outra biblioteca; o código Pix não muda. | — |
| D-39 | Pix pela chave: "Confirmar recebimento" ou "Confirmar depois"; o fechamento destaca o Pix não confirmado, sem bloquear. | Bloquear o fechamento com Pix não confirmado. | Dinheiro |
| D-40 | Estações da cozinha: uma padrão; estação sem impressora segura a comanda na fila. | Mandar à impressora da cozinha quando a estação não tem impressora. | — |
| D-41 | Falha de impressão: "Tentar de novo"; descarte só com autorização de Gerente ou Proprietário e motivo. | Descarte sem autorização. | Permissão |
| D-42 | Cliente: quem vende cadastra; Contador não vê; telefone com DDD; CPF ou CNPJ opcional. | Deixar o Contador ver clientes ou exigir telefone único. | Dados pessoais, Permissão |
| D-43 | Endereço do cliente opcional no cadastro; a entrega exige endereço completo. | Exigir endereço no cadastro. | Dados pessoais |
| D-44 | Só o Proprietário exporta e exclui dados do cliente; exclusão anonimiza e mantém as vendas. | Deixar o Gerente excluir, ou apagar o cliente de vez. | Dados pessoais, Permissão |
| D-45 | Regras de cancelamento, estorno, devolução e reabertura; a saída volta pela forma em que entrou; caixa fechado não muda. | Outra regra de devolução ou corrigir caixa já fechado. | Dinheiro |
| D-46 | Insumos: saldo e custo só mudam por movimento; unidade fixa depois do cadastro. | Saldo inicial no cadastro. | — |
| D-47 | Fornecedores: só Proprietário e Gerente; contato em texto livre. | Deixar o Contador consultar fornecedores. | Permissão |
| D-48 | Compra confirmada ao gravar, sem rascunho; custo médio ponderado. | Custo do último preço pago ou compra em rascunho. | Dinheiro |
| D-49 | A venda baixa a ficha técnica; cancelamento e devolução revertem pelo que foi baixado; estorno não devolve ao estoque. | Estorno devolvendo ao estoque. | Dinheiro |
| D-50 | Perda e ajuste com motivo obrigatório; perda não passa do saldo. | Ajuste sem motivo ou perda deixando saldo negativo. | — |
| D-51 | Inventário salva a contagem aos poucos; a diferença é contra o saldo da conclusão. | Diferença contra o saldo da abertura. | — |
| D-52 | Mínimo avisa na tela e no Painel; a loja escolhe avisar ou bloquear a venda sem estoque, só com internet. | Recusar no servidor também a venda feita sem internet. | — |
| D-53 | Toque no PDV responde em menos de 200 ms com rede lenta; Pix pela chave funciona sem internet. | Outra medida de tempo ou desligar o Pix pela chave sem internet. | — |
| D-54 | Limite sem sincronizar: 500 eventos ou 12 h por aparelho, aviso em 80%. | Outros números. | — |
| D-55 | Venda com catálogo antigo é aceita e fica "Para revisar"; recusa por permissão fica em conflito, para Gerente e Proprietário. | Recusar a venda com preço antigo. | Dinheiro, Permissão |
| D-56 | Sem servidor, a comanda sai pelo agente local com um segredo por loja. | Outro caminho de impressão sem internet. | Isolamento |
| D-57 | Venda aberta no PDV segura a versão nova até ser recebida ou cancelada. | Recarregar mesmo com venda aberta (o pedido em montagem se perderia). | — |
| D-58 | Venda desfeita continua na fila da cozinha, riscada, com "não preparar". | Sumir da fila. | — |
| D-59 | Sem rede, o PDV guardado segue com a última pessoa que entrou; com rede, o login apaga a cópia. | Pedir senha local sem rede, ou fazer o PDV guardado vencer com a sessão. | Permissão |
| D-60 | Pedido do cardápio vira venda em nome do Proprietário mais antigo; limite de 10 por minuto por IP e 30 por loja. | Venda sem responsável ou outros limites. | Dinheiro |
| D-61 | Taxa por distância em linha reta, sem serviço de mapas; o servidor recalcula a taxa do cardápio. | Contratar serviço de mapas (distância pelas ruas). | Dinheiro |
| D-62 | No PDV, a taxa de entrega vem da regra ou é digitada; o servidor aceita de R$ 0 a R$ 500 sem recalcular. | Recalcular no servidor: venda feita sem internet pode ser recusada se a regra mudou. | Dinheiro |
| D-63 | Retirada sai com o pedido para retirada; pré-conta só no botão da mesa. | Pré-conta automática. | — |
| D-64 | Cada envio do garçom é uma venda ligada à comanda; dinheiro cobre a parte; mesa sem pendência libera; sem Pix na mesa por enquanto. | Uma venda só por mesa, ou liberar mesa com saldo. | Dinheiro |
| D-65 | Modos de WhatsApp; pedido da integração que não confere fica pendente; webhook limitado. | Recusar o pedido que não confere. | — |
| D-66 | WhatsApp só envia a quem escreveu à loja nas últimas 24 horas; o telefone digitado no cardápio não basta. | O cliente do cardápio que nunca escreveu passaria a receber o status, e o número da loja ficaria mais exposto a abuso e bloqueio. | Dados pessoais |
| D-67 | Cliente do serviço de WhatsApp fora da pasta dos adaptadores. | Nada muda para a loja. | — |
| D-68 | Impressora Bluetooth do celular ao lado do agente; Chrome no Android e Chrome ou Edge no computador; iPhone avisa. | Só o agente, ou app próprio no Android. | — |
| D-90 | Contas com origem em texto livre; parcelas mensais no mesmo dia; resto dos centavos na primeira. | Ligar a conta a fornecedor ou cliente; vencimento a cada 30 dias. | Dinheiro |
| D-91 | Baixa parcial com saldo; cancelamento com motivo, sem apagar baixas; conta quitada não cancela. | Cancelar conta quitada estornando as baixas. | Dinheiro |
| D-92 | Despesa com categoria livre; fluxo de caixa pelo dia em que o dinheiro entrou ou saiu. | Lista fixa de categorias, ou fluxo por competência. | Dinheiro, Permissão |
| D-93 | Relatórios sem período mostram o mês corrente; até 366 dias. | Recusar data inválida, ou outro limite. | — |
| D-94 | "Por origem" é por canal; quem não vê todas as vendas vê só as próprias nos relatórios. | Origem por aparelho, ou relatório completo para todos. | Permissão |
| D-95 | CMV pelo custo da baixa; Gerente vê margem só com liberação auditada; Contador nunca. | Contador ver margem, ou CMV pelo custo do dia. | Dinheiro, Permissão |
| D-96 | CSV para o contador com `;`, vírgula decimal e proteção contra fórmula. | Outro formato (por exemplo, o do sistema do seu contador). | Dinheiro |

## Como responder

Escreva "aprovo D-xx" ou "mudo D-xx para …". Decisão aprovada passa a [D] em `docs/decisoes.md`; mudança vira história ou correção com teste.
