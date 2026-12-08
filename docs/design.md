# Design de interface — Sistema Lancheiro
 
Atualizado em: 2026-12-07
Vale para: todas as telas do sistema e para o painel do projeto (`dashboard/index.html`).
 
## 1. De onde vem a identidade
 
O Lancheiro é usado em pé, no pico, com a mão engordurada e a fila olhando. A identidade sai do próprio balcão da lanchonete, e não de um painel administrativo:
 
- a **comanda de papel térmico**, com a borda serrilhada do picote;
- a **placa de preços**, com letra estreita e pesada, legível de longe;
- a **mostarda** e o **ketchup** como as duas cores que todo mundo ali já sabe ler;
- o **inox** e o **azulejo** do balcão como fundo frio e limpo.
 
Três superfícies usam a mesma identidade, com pesos diferentes:
 
| Superfície | Quem usa | O que precisa fazer bem |
|---|---|---|
| Operação (PDV, caixa, cozinha, garçom) | Atendente, caixa, cozinheiro, com pressa | Lançar e receber um pedido em poucos toques, sem dúvida sobre o que foi tocado |
| Retaguarda (cadastros, estoque, financeiro, relatórios) | Dono e gerente, fora do pico | Cadastrar e conferir sem errar |
| Cardápio digital | Cliente final, no celular, sem login | Escolher, personalizar e confirmar o pedido |
 
## 2. Cores
 
Cada cor tem um papel. Não use cor fora do papel dela.
 
| Token | Valor | Papel |
|---|---|---|
| `--balcao` | `#EEF1F4` | Fundo das telas. Cinza frio, de inox e azulejo. |
| `--papel` | `#FFFFFF` | Superfície de comandas, campos e áreas de conteúdo. |
| `--chapa` | `#16202A` | Texto principal, trilho superior e tela da cozinha. |
| `--chapa-suave` | `#4A5763` | Texto de apoio. Nunca mais claro que isto sobre fundo claro. |
| `--linha` | `#D5DBE1` | Divisórias e bordas de campo. |
| `--mostarda` | `#F2B705` | A ação principal da tela e o que está em andamento. Sempre com texto `--chapa` por cima. |
| `--mostarda-escura` | `#8A6200` | Avisos em texto sobre fundo claro. |
| `--ketchup` | `#C8281E` | Erro, bloqueio e ação destrutiva. Só isso. |
| `--alface` | `#1E7F4F` | Concluído e confirmado. |
| `--azulejo` | `#2F6DB5` | Informação neutra e contorno de foco do teclado. |
 
Regras:
 
- Só existe **um botão mostarda por tela**: a ação que o operador mais faz ali.
- Mostarda nunca é cor de texto nem de link sobre fundo claro (não tem contraste).
- Estado nunca é comunicado só por cor: todo selo tem a palavra escrita.
- Tela da cozinha usa o esquema invertido: fundo `--chapa`, texto `--papel`, destaque `--mostarda`. É para ler a dois metros, em ambiente com vapor e luz ruim.
 
## 3. Tipografia
 
Uma família só: **Archivo**, variável, com eixo de peso e de largura. Vai empacotada no build (pacote `@fontsource-variable/archivo`, licença OFL), sem depender de internet.
 
| Uso | Largura | Peso | Tamanho / entrelinha |
|---|---|---|---|
| Título de tela, preço, senha do pedido | 75% (estreita) | 800 | 34 a 60 / 1,05 |
| Título de seção | 75% | 800 | 26 / 1,1 |
| Nome de produto, rótulo de botão | 100% | 700 | 17 a 20 / 1,3 |
| Texto corrido | 100% | 400 | 16 / 1,5 |
| Texto de apoio | 100% | 400 | 14 a 15 / 1,45 |
 
Regras:
 
- A letra estreita e pesada é a voz da placa de preços: use em títulos, preços, totais e números de pedido. Não use em texto corrido.
- Números sempre com largura fixa (`font-variant-numeric: tabular-nums`), para valores alinharem em coluna.
- Nada em caixa alta. Nada de rótulo pequeno em cima de título.
- Linha de texto com no máximo 70 caracteres.
- Na operação, nenhum texto abaixo de 16 px. Preço e total a partir de 24 px.
 
## 4. Espaço, toque e forma
 
- Escala de espaço: 4, 8, 12, 16, 24, 32, 48.
- Alvo de toque mínimo de 44 × 44 px. Na operação, botões de produto e de pagamento com pelo menos 56 px de altura.
- Cantos quase retos: raio de 3 px em botões, campos e selos. Comandas têm canto reto e base serrilhada.
- Sem sombra decorativa. Separação se faz com espaço, linha fina ou troca de fundo.
- Conteúdo alinhado à esquerda. Nada centralizado, exceto número dentro de botão.
- Movimento: ver a seção 15. As durações e curvas são tokens, no mesmo arquivo das cores.
 
## 5. Dois elementos que são só do Lancheiro
 
### 5.1 A comanda
 
Tudo o que é um pedido, ou está em uma fila esperando alguém, aparece como comanda: papel branco, canto reto, base serrilhada, número grande no topo e uma linha tracejada separando o cabeçalho dos itens.
 
Usa-se em: resumo do pedido no PDV, cartões da tela da cozinha, carrinho do cardápio digital, pendências do painel do projeto.
 
Não se usa em: formulários, tabelas de cadastro, relatórios. Se não é pedido nem fila, não é comanda.
 
### 5.2 O trilho
 
Faixa escura fixa no topo de toda tela de operação, sempre com as mesmas quatro informações, na mesma ordem:
 
1. loja e caixa em uso;
2. conexão (online ou sem internet);
3. vendas ainda não sincronizadas;
4. operador logado.
 
Quando há venda não sincronizada, o item 3 fica em mostarda com o número. Sem internet, o item 2 fica em ketchup com o texto "Sem internet". O operador nunca precisa procurar essa informação.
 
## 6. Wireframes
 
### 6.1 PDV (computador ou tablet deitado)
 
```text
+----------------------------------------------------------------------------------+
| Loja Centro, caixa 02 | Online | 0 vendas a sincronizar | Operador: Ana           |
+----------------------------------------------------------------------------------+
| [ Buscar produto ou código            ]            |  Pedido A-0123              |
|                                                    |  --------------------------  |
| Lanches | Porções | Bebidas | Sobremesas | Combos  |  1  X-Burger        32,00   |
|                                                    |     + bacon          4,00   |
| +-----------+ +-----------+ +-----------+          |     sem cebola              |
| | X-Burger  | | X-Salada  | | X-Bacon   |          |  1  Refri lata       7,00   |
| | 32,00     | | 34,00     | | 38,00     |          |                             |
| +-----------+ +-----------+ +-----------+          |  - - - - - - - - - - - - -  |
| +-----------+ +-----------+ +-----------+          |  Total             43,00    |
| | X-Egg     | | X-Tudo    | | Misto     |          |  /\/\/\/\/\/\/\/\/\/\/\/\/  |
| | 33,00     | | 42,00     | | 18,00     |          |                             |
| +-----------+ +-----------+ +-----------+          | [ Cliente ] [ Observação ]  |
+----------------------------------------------------+-----------------------------+
| [ F2 Dinheiro ]  [ F3 Cartão ]  [ F4 Pix ]             [ F9 RECEBER 43,00 ]      |
+----------------------------------------------------------------------------------+
```
 
- A coluna da direita é uma comanda de verdade e fica sempre visível.
- "Receber" é o único botão mostarda. Fica sempre no mesmo canto.
- Adicionais e opções obrigatórias abrem em painel ao lado do produto, não em janela por cima da tela.
 
### 6.2 Cozinha (tela escura, lida de longe)
 
```text
+----------------------------------------------------------------------------------+
| Chapa                                        4 pedidos na fila | Online          |
+----------------------------------------------------------------------------------+
| A-0121   há 6 min      | A-0122   há 4 min      | A-0123   há 1 min              |
| Mesa 4                 | Balcão                 | Delivery                       |
| - - - - - - - - - - -  | - - - - - - - - - - -  | - - - - - - - - - - -          |
| 2  X-Burger            | 1  X-Tudo              | 1  X-Burger                    |
|    + bacon             |    ponto: bem passado  |    + bacon                     |
| 1  X-Salada            |                        |    sem cebola                  |
|    sem tomate          |                        |                                |
| [ Pronto ]             | [ Pronto ]             | [ Pronto ]                     |
| /\/\/\/\/\/\/\/\/\/\/  | /\/\/\/\/\/\/\/\/\/\/  | /\/\/\/\/\/\/\/\/\/\/          |
+----------------------------------------------------------------------------------+
```
 
- Pedido mais antigo sempre à esquerda. O tempo de espera fica em mostarda a partir do limite configurado pela loja e em ketchup quando passa do dobro.
- Quantidade e nome do item em letra grande. Observação logo abaixo, nunca escondida.
 
### 6.3 Retaguarda: cadastro de produto
 
```text
+----------------------------------------------------------------------------------+
| Lancheiro   Produtos  Estoque  Compras  Financeiro  Relatórios  Configurações    |
+----------------------------------------------------------------------------------+
| Produtos / Novo produto                                                          |
|                                                                                  |
| Nome                                   Categoria                                 |
| [ X-Burger                         ]   [ Lanches            v ]                  |
|                                                                                  |
| Preço de venda        Disponível para venda                                      |
| [ 32,00           ]   (o) Sim   ( ) Não                                          |
|                                                                                  |
| Adicionais e opções                                                              |
| Ponto da carne     obrigatório, escolher 1        [ Editar ]                     |
| Extras             opcional, até 5                [ Editar ]                     |
| [ Adicionar grupo de opções ]                                                    |
|                                                                                  |
| [ Salvar produto ]   [ Cancelar ]                                                |
+----------------------------------------------------------------------------------+
```
 
- Uma coluna de leitura, rótulo acima do campo, erro escrito embaixo do campo que errou.
- Botão principal à esquerda, junto ao fim do formulário.
 
### 6.4 Cardápio digital (celular)
 
```text
+--------------------------------+
| Lancheria do Zé                |
| Aberto agora, entrega em 40 min|
+--------------------------------+
| Lanches  Porções  Bebidas  ... |
+--------------------------------+
| X-Burger                       |
| Pão, carne 150 g, queijo       |
| 32,00              [ Adicionar]|
| ------------------------------ |
| X-Salada                       |
| Pão, carne, queijo, salada     |
| 34,00              [ Adicionar]|
| ------------------------------ |
|                                |
+--------------------------------+
| 2 itens     43,00  [ Ver pedido]|
+--------------------------------+
```
 
- A barra do pedido fica presa no rodapé e é o único elemento mostarda.
- "Ver pedido" abre o carrinho em formato de comanda.
 
## 7. Componentes base
 
| Componente | Regra |
|---|---|
| Botão principal | Fundo mostarda, texto chapa, peso 700. Um por tela. |
| Botão secundário | Fundo papel, borda chapa de 1,5 px. |
| Botão destrutivo | Texto ketchup em repouso; fundo ketchup só na confirmação. |
| Botão de produto | Nome em cima, preço embaixo em letra estreita. Mínimo de 56 px de altura. |
| Campo | Rótulo acima, borda `--linha`, foco com contorno azulejo de 3 px. Ajuda e erro embaixo. |
| Selo de estado | Palavra mais cor: Feita (alface), Em andamento (mostarda), Pendente (tracejado), Bloqueada (ketchup), Adiada (mostarda-escura). |
| Comanda | Ver 5.1. |
| Trilho | Ver 5.2. |
| Teclado numérico | Teclas de 64 px, para valor recebido e quantidade. |
| Aviso | Faixa com borda esquerda de 6 px na cor do estado, texto direto, uma ação. |
| Lista em linhas | Linhas separadas por `--linha`, sem zebra, valores alinhados à direita. |
 
Os tokens de cor, tipografia e espaço ficam em um único arquivo no código. Nenhuma tela define cor ou tamanho por conta própria.
 
## 8. Estados obrigatórios em toda tela
 
- **Carregando:** o que já existe continua na tela; só a parte que muda mostra o indicador.
- **Vazio:** dizer o que falta e oferecer a ação seguinte. Ex.: "Nenhum produto cadastrado. Cadastre o primeiro para começar a vender."
- **Erro:** dizer o que aconteceu e como resolver, sem pedir desculpa e sem culpar. Ex.: "Não foi possível imprimir na cozinha. A comanda está na fila. Tentar de novo."
- **Sucesso:** confirmar com o mesmo verbo do botão. "Receber" resulta em "Recebido".
- **Sem internet (operação):** o trilho avisa, a venda continua, e o que depende de conexão aparece desativado com o motivo escrito.
 
## 9. Texto da interface
 
- Português do Brasil, com acentuação correta, moeda e data no formato brasileiro.
- Nomear pelo que o operador conhece: "Fechar caixa", "Sangria", "Comanda", "Mesa 4". Nunca termos internos como tenant, sincronizar eventos ou payload.
- Botão diz o que acontece: "Receber 43,00", "Salvar produto", "Imprimir de novo".
- Frases curtas, sem ponto de exclamação.
 
## 10. O que não fazer
 
- Fundo creme com laranja ou terracota; gradiente; sombra em tudo.
- Grade de cartões idênticos para conteúdos diferentes.
- Texto cinza claro sobre branco.
- Janela modal no fluxo do PDV.
- Ícone sozinho em ação crítica.
- Mais de um botão mostarda na mesma tela.
- Comanda serrilhada em algo que não é pedido nem fila.
- Texto sem acento ou em caixa alta.
 
## 11. Acessibilidade mínima
 
- Contraste de texto de pelo menos 4,5:1.
- Foco de teclado sempre visível; PDV inteiro operável por teclado, com os atalhos escritos nos botões.
- Toda imagem informativa com texto alternativo; todo campo com rótulo.
- Nada depende só de cor, de animação ou de som.
 
## 12. Estrutura do aplicativo

Toda tela logada nasce dentro de uma de duas molduras. Nenhuma tela monta a própria barra ou o próprio menu.

### 12.1 Retaguarda (Painel, cadastros, relatórios, configurações)

- **Barra superior fixa**, da esquerda para a direita: botão de recolher o menu; marca "Lancheiro"; loja ativa com a troca de loja (lista suspensa, só quando a pessoa tem mais de uma); indicador de conexão e de vendas a sincronizar; escolha de tema; menu da pessoa (nome, perfil nesta loja, Sair).
- **Menu lateral** à esquerda, recolhível até ficar só com os ícones (com o nome em dica ao passar o mouse ou focar). O estado aberto ou recolhido é lembrado por pessoa, no aparelho.
- **Grupos do menu**, nesta ordem: Operação, Catálogo, Estoque, Clientes, Financeiro, Relatórios, Configurações. O Painel fica acima dos grupos, sozinho.
- **Sem link morto:** só aparece item de tela que já existe. Grupo sem item visível não aparece. Os itens são filtrados pelo perfil da pessoa nesta loja (matriz de permissões em `docs/requisitos.md`) e pelos módulos ativos da loja.
- **Item ativo** com fundo de superfície, texto forte e uma barra mostarda à esquerda que desliza de um item para o outro.
- **Cabeçalho de página:** caminho (quando a tela não é de primeiro nível), título em letra de placa e, à direita, a ação principal da tela (o único botão mostarda).
- **Conteúdo** ocupa a largura disponível, com respiro lateral de 24 a 32 px. Texto corrido continua limitado a 70 caracteres por linha; tabelas e grades usam a largura toda.
- **Celular:** o menu vira gaveta que desliza da esquerda com o fundo escurecido; fecha com Esc, no botão Fechar, tocando fora ou ao escolher um item. A barra mostra só o botão do menu, a marca, a conexão e o menu da pessoa; a loja e o tema passam para dentro do menu da pessoa.

```text
Computador
+--------------------------------------------------------------------------------------------+
| [<<] Lancheiro   Lancheria do Zé v        (o) Online · 0 a sincronizar   [Tema v] [Ana v]   |
+-------------------+------------------------------------------------------------------------+
| > Painel          |  Painel                                              [ Abrir o PDV ]     |
|                   |                                                                        |
| Operação          |  Vendas hoje     Pedidos hoje     Ticket médio     Caixa              |
|   PDV             |  R$ 0,00         0                —                Fechado            |
|                   |                                                                        |
| (Catálogo, Esto-  |  Primeiros passos  1 de 4  [====------]      Avisos                    |
|  que... aparecem  |  [x] Configurar impressora                   Nenhum aviso agora.        |
|  quando a tela    |  [ ] Cadastrar produto                                                 |
|  existir)         |  [ ] Abrir caixa                             Últimos pedidos            |
|                   |  [ ] Primeira venda                          Nenhum pedido hoje.        |
+-------------------+------------------------------------------------------------------------+

Menu recolhido: a coluna da esquerda fica com 64 px, só ícones; o nome aparece em dica.

Celular
+------------------------------------+      +----------------------+-------------+
| [=] Lancheiro        (o)   [Ana v]  |      | Fechar               |/////////////|
+------------------------------------+      | > Painel             |/ fundo ////|
| Painel                              |      | Operação             |/ escurecido/|
| [ Abrir o PDV ]                     |      |   PDV                |/////////////|
| Vendas hoje      R$ 0,00            |      |                      |/////////////|
| Pedidos hoje     0                  |      +----------------------+-------------+
| ...                                 |        gaveta aberta
+------------------------------------+
```

### 12.2 Operação em tela cheia (PDV; depois cozinha e garçom)

- Sem barra superior da retaguarda e sem menu lateral aberto: a tela inteira é do pedido.
- O **trilho** (5.2) é a única faixa fixa. Ele ganha, à esquerda, o botão Menu, que abre **a mesma navegação** da retaguarda como gaveta, com o menu da pessoa (tema e Sair) no rodapé da gaveta.
- A cozinha abre no tema escuro por padrão, mesmo quando a pessoa usa o claro na retaguarda.

```text
+--------------------------------------------------------------------------------------------+
| [= Menu] | Lancheria do Zé, caixa 02 | Online | 0 vendas a sincronizar | Operador: Ana Souza |
+--------------------------------------------------------------------------------------------+
| [ Buscar produto ou código ............ ]                  |  Pedido                       |
| Lanches | Porções | Bebidas | Combos                       |  ...                          |
| (grade de produtos, botões de 56 px ou mais)               |  Total             R$ 43,00   |
+------------------------------------------------------------+-------------------------------+
| [ F2 Dinheiro ] [ F3 Cartão ] [ F4 Pix ]  [ Cancelar pedido ]         [ F9 Receber 43,00 ] |
+--------------------------------------------------------------------------------------------+
```

## 13. Temas

Dois temas completos, claro e escuro, mais a opção "Seguir o sistema". A escolha fica guardada por pessoa no aparelho e é aplicada por um script curto no `<head>` antes da primeira pintura, sem piscar. Ao trocar, as cores fazem uma transição curta (seção 15).

Os nomes dos tokens são os da seção 2 e não mudam entre os temas; muda só o valor. Tudo fica em `resources/css/app.css`.

| Token | Papel | Claro | Escuro |
|---|---|---|---|
| `--balcao` | Fundo | `#EEF1F4` | `#0F161D` |
| `--papel` | Superfície | `#FFFFFF` | `#18222C` |
| `--elevada` | Superfície elevada (menus suspensos, diálogos, gaveta) | `#FFFFFF` | `#1F2B37` |
| `--chapa` | Texto | `#16202A` | `#E8EDF2` |
| `--chapa-suave` | Texto de apoio e borda de campo | `#4A5763` | `#A7B4C0` |
| `--linha` | Divisórias | `#D5DBE1` | `#2B3947` |
| `--mostarda` | Ação principal | `#F2B705` | `#F2B705` |
| `--sobre-mostarda` | Texto sobre mostarda (sempre escuro) | `#16202A` | `#16202A` |
| `--mostarda-escura` | Aviso em texto | `#8A6200` | `#F2B705` |
| `--ketchup` | Erro, destrutivo | `#C8281E` | `#FF8A80` |
| `--sobre-ketchup` | Texto sobre ketchup | `#FFFFFF` | `#0F161D` |
| `--alface` | Concluído | `#1B7A4B` | `#5CC995` |
| `--azulejo` | Informação, foco | `#2F6DB5` | `#7DB0F0` |
| `--trilho` / `--trilho-texto` | Trilho da operação | `#16202A` / `#FFFFFF` | `#080D12` / `#E8EDF2` |

- O verde claro passou de `#1E7F4F` para `#1B7A4B`: o anterior dava 4,41:1 sobre o fundo.
- Mostarda é a mesma nos dois temas e sempre leva texto escuro por cima.
- Todo par de texto e fundo usado tem contraste de pelo menos 4,5:1 nos dois temas. Um teste de navegador lê os tokens de cada tema e confere.
- Borda de campo usa `--chapa-suave` (3:1 ou mais contra a superfície), para o campo ser visto sem foco.

## 14. Padrões de listagem, formulário e retorno

**Listagem** (cadastros, vendas, estoque):
- cabeçalho de página com a ação principal ("Novo produto");
- busca com borda visível; filtros ao lado, como listas suspensas com rótulo;
- tabela em linhas (componente "Lista em linhas"), colunas ordenáveis com seta e `aria-sort`;
- ações por linha à direita, com texto ("Editar"), e a destrutiva pedindo confirmação;
- paginação no rodapé com "1–20 de 134";
- vazio: o que falta e o botão do próximo passo, só se o perfil puder fazê-lo;
- carregando: esqueleto com a forma das linhas, nunca tela em branco.

**Formulário**:
- seções com título, uma coluna de leitura, rótulo acima do campo;
- erro escrito embaixo do campo que errou, e o foco vai para o primeiro campo com erro;
- barra de salvar presa no rodapé quando o formulário é maior que a tela;
- sair com alteração não salva pede confirmação.

**Retorno**:
- aviso rápido (canto inferior) para sucesso e erro, com o mesmo verbo do botão ("Loja trocada", "Produto salvo"); some sozinho e pode ser dispensado; erro fica até ser dispensado;
- ação destrutiva abre diálogo de confirmação com o botão destrutivo nomeando a ação ("Sair mesmo assim"), e o foco começa no botão seguro;
- esqueleto pulsando (só opacidade) no lugar do que ainda carrega.

**Formatos**: moeda sempre com "R$" (`R$ 1.234,50`), data `07/12/2026`, hora `14:05`, fuso da loja.

## 15. Movimento

O movimento mostra o que mudou e de onde veio. Nunca segura a próxima ação: um toque no PDV responde na hora, e a animação acontece depois.

**Tokens** (em `resources/css/app.css`, junto das cores):

| Token | Retaguarda | Operação (`data-modo="operacao"`) | Uso |
|---|---|---|---|
| `--duracao-toque` | 120 ms | 80 ms | Cursor, pressionar, foco, campo |
| `--duracao-entra` | 200 ms | 140 ms | Menus suspensos, avisos, diálogos, gaveta, linhas |
| `--duracao-tela` | 280 ms | 160 ms | Troca de página, menu recolhendo, troca de tema |
| `--ease-toque` | `cubic-bezier(0.2, 0, 0, 1)` | igual | Entradas e respostas (desacelera no fim) |
| `--ease-sai` | `cubic-bezier(0.4, 0, 1, 1)` | igual | Saídas (acelera para fora) |

Regras:
- Só opacidade e transformação. A única exceção é a largura do menu lateral ao recolher, que acontece só no clique da pessoa.
- Nada linear; nada acima de 300 ms.
- `prefers-reduced-motion: reduce`: toda animação vira esmaecimento curto ou troca direta; nenhum deslocamento, escala ou largura. Um teste confere.

Onde se aplica:
- **Navegação:** menu recolhendo e abrindo (largura); grupo abrindo com a seta girando; barra do item ativo deslizando até o novo item; gaveta deslizando com o fundo escurecendo; menus suspensos surgindo a partir do botão; conteúdo novo esmaecendo ao trocar de página enquanto barra e menu ficam parados.
- **Controles:** cor no cursor; compressão leve ao pressionar (escala 0,97); borda e foco do campo em transição; indicador deslizante na escolha de tema; troca de tema com transição das cores.
- **Retorno:** avisos entram de baixo e saem esmaecendo; diálogo com escala curta e fundo escurecendo; esqueleto pulsando; linha nova com destaque que se apaga, linha removida recolhendo; indicadores do Painel subindo até o valor uma única vez, na primeira visita.
- **Operação:** item que entra no pedido desliza e pisca em mostarda; o total troca de número com transição; item removido recolhe; ao receber, a comanda confirma com um sinal claro; ao perder a conexão, o trilho dá um único pulso de cor.
