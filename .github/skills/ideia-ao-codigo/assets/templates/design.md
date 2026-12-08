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

## 9. Estrutura do aplicativo

Ver `references/interface.md`, seção 3. Preencher:
- barra superior fixa: o que aparece, em que ordem;
- menu lateral: grupos e itens, recolhido só com ícones, estado lembrado por usuário, filtrado por perfil e módulo, sem link morto;
- cabeçalho de página: título, caminho, ação principal;
- modo de operação em tela cheia (quais telas) e a gaveta de navegação dele;
- wireframes em ASCII no computador e no celular.

## 10. Temas

- Tokens semânticos (fundo, superfície, superfície elevada, texto, texto de apoio, linha, ação principal, erro, sucesso, informação) com valor no tema claro e no escuro, em um único arquivo.
- Opções: claro, escuro, seguir o sistema; escolha guardada por usuário e aplicada antes de a página aparecer.
- Telas que abrem num tema por padrão (ex.: cozinha no escuro).
- Contraste mínimo de 4,5:1 em cada par usado, conferido por teste.

## 11. Padrões de listagem, formulário e retorno

- Listagem: busca, filtros, ordenação por coluna, paginação, ações por linha, estado vazio com o próximo passo.
- Formulário: seções, erro junto ao campo, barra de salvar visível, aviso ao sair com alteração não salva.
- Retorno: aviso rápido de sucesso e erro, confirmação de ação destrutiva, esqueleto de carregamento.
- Formatos locais de moeda, data e hora.

## 12. Movimento

Ver `references/interface.md`, seção 6. Preencher: durações e curvas (como tokens), o que acontece com `prefers-reduced-motion` e a lista de onde o movimento é aplicado em navegação, controles, retorno e telas de operação.

## 13. Modo de trabalho

- Modo normal: apresentar paleta, tipografia e wireframes; aguardar aprovação antes de codar interface.
- Modo autônomo: gravar este documento, atualizar `dashboard/index.html` e seguir para implementação.
- Modo normal: apresentar também uma tela de exemplo construída na estrutura do aplicativo e aguardar aprovação antes de construir as demais telas.
- Modo autônomo: seguir sem essa aprovação e salvar as capturas (dois temas, computador e celular) no relatório da fase.
