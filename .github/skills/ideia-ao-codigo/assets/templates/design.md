# Design de interface — <nome do projeto>

Atualizado em: AAAA-MM-DD
Vale para: todas as telas do sistema e para o painel do projeto (`dashboard/index.html`).

## 1. De onde vem a identidade

- Contexto operacional real:
- Três superfícies:
  - Operação
  - Retaguarda
  - Cardápio digital

## 2. Cores

| Token | Valor | Papel |
|---|---|---|
| `--balcao` | | Fundo principal |
| `--papel` | | Superfície de conteúdo |
| `--chapa` | | Texto principal e trilho |
| `--chapa-suave` | | Texto de apoio |
| `--linha` | | Bordas e divisórias |
| `--mostarda` | | Ação principal e andamento |
| `--mostarda-escura` | | Aviso em texto |
| `--ketchup` | | Erro e bloqueio |
| `--alface` | | Concluído |
| `--azulejo` | | Foco e informação neutra |

Regras:

- Um único botão mostarda por tela.
- Estado nunca só por cor.
- Mostarda não é texto/link sobre fundo claro.

## 3. Tipografia

Fonte obrigatória: Archivo variável, empacotada no build via `@fontsource-variable/archivo`.

| Uso | Largura | Peso | Tamanho/entrelinha |
|---|---|---|---|
| Título/preço/senha | 75% | 800 | |
| Título de seção | 75% | 800 | |
| Nome de produto/botão | 100% | 700 | |
| Texto corrido | 100% | 400 | |
| Texto de apoio | 100% | 400 | |

Regras:

- Sem caixa alta para rótulos.
- Números com `font-variant-numeric: tabular-nums`.
- Português do Brasil com acentuação correta.

## 4. Espaço, toque e forma

- Escala: 4, 8, 12, 16, 24, 32, 48.
- Alvo mínimo: 44 x 44 px.
- Operação: botão de produto/pagamento >= 56 px.
- Cantos quase retos (raio de 3 px).
- Sem sombra decorativa.

## 5. Elementos exclusivos

### 5.1 Comanda

- Usar apenas para pedido e fila.
- Nunca usar em formulário/cadastro/relatório.

### 5.2 Trilho

Faixa fixa no topo da operação, sempre nesta ordem:

1. Loja e caixa em uso
2. Conexão
3. Vendas não sincronizadas
4. Operador logado

## 6. Wireframes em ASCII

### 6.1 Operação (PDV)

```text
+-----------------------------------------------+
| trilho                                        |
+-----------------------------------------------+
| busca | produtos | comanda fixa               |
+-----------------------------------------------+
| pagamentos                   | botão mostarda |
+-----------------------------------------------+
```

### 6.2 Retaguarda

```text
+-----------------------------------------------+
| menu                                           |
+-----------------------------------------------+
| formulário em coluna única                     |
+-----------------------------------------------+
| botão principal à esquerda                     |
+-----------------------------------------------+
```

### 6.3 Cardápio digital

```text
+-------------------------------+
| cabeçalho loja                |
+-------------------------------+
| lista produtos                |
+-------------------------------+
| barra fixa de pedido (mostarda)|
+-------------------------------+
```

## 7. Componentes base

- Botão principal (mostarda)
- Botão secundário
- Botão destrutivo
- Botão de produto
- Campo com rótulo e erro
- Selo de estado
- Comanda
- Trilho
- Aviso com borda lateral de estado

## 8. Estados obrigatórios

- Carregando
- Vazio
- Erro
- Sucesso
- Sem internet (operação)

## 9. Modo de trabalho

- Modo normal: apresentar paleta, tipografia e wireframes; aguardar aprovação antes de codar interface.
- Modo autônomo: gravar este documento, atualizar `dashboard/index.html` e seguir para implementação.
