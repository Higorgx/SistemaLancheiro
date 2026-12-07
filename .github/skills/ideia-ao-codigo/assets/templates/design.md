# Design de Interface - <nome-do-projeto>

Atualizado em: AAAA-MM-DD
Escopo: guia visual para telas novas e alteradas.

## 1) Base do produto

- Superficies:
  - <superficie-1>
  - <superficie-2>
  - <superficie-3>
- Publico principal:
- Acao principal por superficie:
- Restricoes de uso (ambiente, conectividade, dispositivos):

## 2) Paleta de cores (tokens)

- `--cor-primaria`:
- `--cor-texto`:
- `--cor-fundo`:
- `--cor-card`:
- `--cor-sucesso`:
- `--cor-erro`:
- `--cor-aviso`:

Regra: tokens de cor ficam centralizados em um unico arquivo ou bloco reutilizavel.

## 3) Tipografia (tokens)

- Familia de titulos:
- Familia de interface:
- Familia mono:
- Escala de tamanho:
- Peso por papel:

Regra: manter contraste e legibilidade em PT-BR.

## 4) Espaçamento e tamanho de toque

- Escala de espacamento: 4, 8, 12, 16, 24, 32
- Alvo minimo de toque: 44 px (altura e largura)
- Regras de densidade por superficie:

## 5) Wireframes em ASCII

### 5.1 <superficie-1>

```text
+--------------------------------------------------+
| topo                                             |
+--------------------------------------------------+
| area principal                                   |
|                                                  |
+--------------------------------------------------+
| acoes                                            |
+--------------------------------------------------+
```

### 5.2 <superficie-2>

```text
+--------------------------------------------------+
| topo                                             |
+--------------------------------------------------+
| lista / formulario                               |
+--------------------------------------------------+
| acoes                                            |
+--------------------------------------------------+
```

### 5.3 <superficie-3>

```text
+------------------------------+
| topo mobile                  |
+------------------------------+
| cards/lista                  |
+------------------------------+
| CTA fixa                     |
+------------------------------+
```

## 6) Detalhe diferenciador

- Elemento visual/funcional que diferencia produto:
- Como aplicar sem quebrar acessibilidade:

## 7) Componentes base

- Botao primario
- Botao secundario
- Campo de entrada com erro
- Card de resumo
- Tag de status
- Aviso de estado (carregando, vazio, erro, sucesso)

## 8) Estados obrigatorios

- Carregando:
- Vazio:
- Erro:
- Sucesso:

## 9) Modo de trabalho

- Modo normal: apresentar paleta, tipografia e wireframes; aguardar aprovacao antes de codar interface.
- Modo autonomo: gravar este documento, atualizar dashboard e seguir para implementacao.
