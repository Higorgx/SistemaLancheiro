# Design de Interface - Sistema Lancheiro

Atualizado em: 2026-12-07
Escopo: guia visual para telas novas e alteradas.

## 1) Base do produto

- Superficies:
	- Operacao rapida (PDV e cozinha)
	- Retaguarda de gestao (cadastros, estoque, relatorios)
	- Cardapio digital (cliente final no celular)
- Publico principal:
	- Operacao: atendente, operador de caixa, cozinha
	- Retaguarda: dono e gerente da loja
	- Cardapio digital: cliente final
- Acao principal por superficie:
	- Operacao: fechar pedido com poucos toques e sem ambiguidade
	- Retaguarda: cadastrar e ajustar dados sem erro operacional
	- Cardapio digital: montar pedido e concluir compra
- Restricoes:
	- Pico de uso com pressa e ruido operacional
	- Conectividade instavel em algumas lojas
	- Uso frequente em celular

## 2) Paleta de cores (tokens)

- `--cor-primaria: #E4572E` (acao principal)
- `--cor-texto: #142026` (texto forte)
- `--cor-fundo: #F6F1E6` (fundo base)
- `--cor-card: #FFFDF8` (blocos de conteudo)
- `--cor-sucesso: #2B8A57` (sucesso)
- `--cor-erro: #B73A2A` (erro)
- `--cor-aviso: #A86A00` (aviso)
- `--cor-info: #1F5F8B` (informacao)

Regra: tokens de cor, tipografia e espacamento ficam em um unico lugar por interface.

## 3) Tipografia (tokens)

- Titulo e destaque: `"Space Grotesk", "Avenir Next", "Segoe UI", sans-serif`
- Corpo de interface: `"IBM Plex Sans", "Segoe UI", sans-serif`
- Dados tecnicos: `"JetBrains Mono", "Consolas", monospace`

Escala recomendada:

- H1: 32/38
- H2: 24/30
- H3: 18/24
- Corpo: 16/24
- Legenda: 14/20

## 4) Espacamento e toque

- Escala de espacamento: 4, 8, 12, 16, 24, 32
- Alvo minimo de toque: 44 px x 44 px
- Botoes de acao primaria sempre com altura minima de 48 px
- Contraste minimo recomendado: texto comum >= 4.5:1

## 5) Wireframes em ASCII

### 5.1 Operacao rapida (PDV)

```text
+--------------------------------------------------------------------------------+
| LANCHEIRO | Loja Centro | Caixa 02 | Conexao: Online | Fila local: 00         |
+--------------------------------------------------------------------------------+
| Buscar item [___________________________] [Atalhos] [Historico]                |
|--------------------------------------------------------------------------------|
| Itens do pedido                            | Resumo e pagamento                 |
| [X-Burger] [+] [obs]                       | Cliente: [opcional]                |
| [Refri]    [+] [obs]                       | Itens: 2                           |
|                                            | Subtotal: R$ 40,00                 |
|                                            | Total: R$ 40,00                    |
|--------------------------------------------------------------------------------|
| [F2 Dinheiro] [F3 Cartao] [F4 Pix] [F9 Finalizar pedido]                      |
+--------------------------------------------------------------------------------+
```

### 5.2 Retaguarda de gestao

```text
+----------------------------------------------------------------------------+
| Retaguarda > Produtos > Novo produto                                       |
+----------------------------------------------------------------------------+
| Nome [______________________________]  SKU [______________]                |
| Categoria [___________]  Preco [___________]  Status [ativo v]             |
| Descricao [______________________________________________________________]  |
|----------------------------------------------------------------------------|
| [Cancelar]                                   [Salvar rascunho] [Salvar]    |
+----------------------------------------------------------------------------+
```

### 5.3 Cardapio digital (mobile)

```text
+------------------------------+
| Lancheiro - Loja Centro      |
| [Buscar no cardapio]         |
+------------------------------+
| X-Burger             R$ 32,00|
| [Adicionar]                  |
|------------------------------|
| Combo Casal         R$ 59,00 |
| [Adicionar]                  |
|------------------------------|
| Carrinho (2)        R$ 91,00 |
| [Continuar pedido]           |
+------------------------------+
```

## 6) Detalhe diferenciador

- Trilho de operacao fixo no topo das telas operacionais com quatro sinais:
	- conexao atual
	- fila local pendente
	- ultimo evento sincronizado
	- caixa ativo
- O trilho funciona como linguagem da marca e como alerta precoce de risco operacional.

## 7) Componentes base

- Botao primario (acao principal)
- Botao secundario
- Campo com rotulo, ajuda e erro
- Card de resumo
- Tag de status
- Lista de itens com disponibilidade
- Aviso de estado: carregando, vazio, erro, sucesso
- Indicador de conexao/sincronizacao

## 8) Estados obrigatorios

- Carregando: texto curto, indicador visual e bloqueio de acao destrutiva.
- Vazio: explicar o motivo e oferecer acao de proximo passo.
- Erro: mensagem clara em PT-BR, acao para tentar novamente, sem culpar usuario.
- Sucesso: confirmar resultado com impacto visivel (ex.: pedido fechado, cadastro salvo).

## 9) Regras obrigatorias

- Tudo em portugues do Brasil.
- Nada de texto cinza claro sobre branco.
- Botoes de toque e controles de lista respeitam 44 px minimos.
- Acoes principais ficam previsiveis por tela e por fluxo.
- Dashboard e telas do produto usam os mesmos tokens.
