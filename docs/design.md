# Design de Interface — Sistema Lancheiro

Atualizado em: 2026-12-07
Escopo: toda tela nova das tres superficies (operacao, retaguarda, cardapio digital) deve seguir este guia.

## 1) Paleta de cores

- `#F25C2A` — Cor primaria de acao (botao principal, destaque operacional, foco de acao).
- `#1F2A2E` — Texto principal e elementos de alta legibilidade.
- `#F7F2E8` — Fundo base quente e neutro, evita visual de painel generico frio.
- `#FFFDF8` — Fundo de cartoes e blocos de conteudo.
- `#2D8A4F` — Sucesso e estado pronto/concluido.
- `#B8422E` — Erro, bloqueio e alertas criticos.

Uso rapido:
- Operacao: alto contraste entre `#1F2A2E` e fundos claros.
- Acoes principais: `#F25C2A` com texto claro.
- Estados criticos: nunca apenas cor; sempre rotulo textual.

## 2) Tipografia

- Titulos e numeros operacionais: `"Sora", "Segoe UI", sans-serif`.
- Texto de interface e formularios: `"Inter", "Segoe UI", sans-serif`.
- Dados monoespacados (atalhos, codigos, ids): `"JetBrains Mono", "Consolas", monospace`.

Papeis:
- `Sora`: hierarquia e leitura a distancia (cozinha e PDV).
- `Inter`: densidade e leitura longa na retaguarda.
- `JetBrains Mono`: comandos, ids e blocos tecnicos.

## 3) Wireframes em ASCII

### 3.1 PDV (operacao)

```text
+--------------------------------------------------------------------------------+
| LANCHEIRO | Loja X | Caixa 02 | Conexao: Online | Nao sincronizadas: 0         |
+--------------------------------------------------------------------------------+
| Busca produto [____________________] [Atalhos]                                 |
|--------------------------------------------------------------------------------|
| Categoria: Burgers | Bebidas | Combos | Sobremesas                             |
|--------------------------------------------------------------------------------|
| Itens do pedido                          | Resumo do pedido                     |
| [Produto A] [+] [obs]                    | Cliente: [opcional]                  |
| [Produto B] [+] [obs]                    | Itens:                               |
| ...                                      | - X Burger ........ R$ 32,00         |
|                                          | - Refri ........... R$ 8,00          |
|                                          | Subtotal .......... R$ 40,00         |
|                                          | Total ............. R$ 40,00         |
|--------------------------------------------------------------------------------|
| [F2 Dinheiro] [F3 Cartao] [F4 Pix] [F5 Desconto] [F9 Finalizar Pedido]        |
+--------------------------------------------------------------------------------+
```

### 3.2 Cozinha

```text
+--------------------------------------------------------------------+
| COZINHA | Painel de Producao | Atualizacao em tempo real           |
+--------------------------------------------------------------------+
| Em preparo (8)              | Prontos (3)                          |
|---------------------------------------------------------------     |
| #1023  X Burger + Bacon      [Iniciar] [Marcar pronto]             |
| #1024  Combo Familia         [Iniciar] [Marcar pronto]             |
| ...                                                              ...|
+--------------------------------------------------------------------+
```

### 3.3 Tela de cadastro (retaguarda)

```text
+--------------------------------------------------------------------+
| Retaguarda > Produtos > Novo produto                               |
+--------------------------------------------------------------------+
| Nome [_________________________]                                   |
| Categoria [__________] Preco [__________]                         |
| Adicionais [ + adicionar ]                                         |
| Complementos [ + adicionar ]                                       |
|--------------------------------------------------------------------|
| [Salvar rascunho]                              [Salvar produto]     |
+--------------------------------------------------------------------+
```

### 3.4 Cardapio digital (mobile)

```text
+------------------------------+
| Lancheiro - Loja Centro      |
| [Buscar]                     |
+------------------------------+
| Burger Classico      R$ 32,00|
| [Ver detalhes]               |
|------------------------------|
| Combo Casal          R$ 59,00|
| [Ver detalhes]               |
|------------------------------|
| Carrinho (2)         R$ 67,00|
| [Continuar pedido]           |
+------------------------------+
```

## 4) Detalhe diferenciador do Lancheiro

- "Trilho de Operacao" fixo no topo das telas operacionais: mostra em tempo real `conexao`, `fila local`, `ultimo evento sincronizado` e `caixa ativo`.
- Esse trilho evita surpresa em horario de pico e vira assinatura visual do produto.

## 5) Componentes base

- Botao primario de acao
- Botao secundario
- Campo de entrada com rotulo e erro
- Lista de produtos com estado (disponivel/indisponivel)
- Teclado numerico de toque (PDV)
- Resumo do pedido (itens, subtotal, total, status)
- Aviso de estado (carregando, vazio, erro, sucesso)
- Indicador de conexao e sincronizacao
- Tag de status (feito, em andamento, pendente, bloqueado)

## Regras obrigatorias de uso

- Alvos de toque minimos de 44 px na operacao.
- Acoes principais em posicao fixa e previsivel.
- Contraste alto; nada de texto cinza claro sobre branco.
- Sem modal no fluxo principal do PDV.
- Atalhos de teclado no PDV com foco visivel.
- Texto em portugues do Brasil; moeda em BRL e datas no formato brasileiro.
