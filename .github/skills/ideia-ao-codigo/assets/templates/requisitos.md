# Requisitos — <nome do projeto>

Estados: `[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto.

## Perfis
### P-01 [ ] <nome>
Quem é: · Objetivo: · Frequência de uso:

## Matriz de permissões
| Entidade / ação | P-01 | P-02 | P-03 |
|---|---|---|---|
| <entidade>: ver | | | |
| <entidade>: criar | | | |
| <entidade>: editar | | | |
| <entidade>: excluir | | | |

## Regras de negócio
### RN-01 [ ] <nome>
Regra: · Exemplo: · Exceções: · Origem:

## Requisitos funcionais
### RF-01 [ ] <nome>
Objetivo:
Perfis:
Comportamento:
Regras:
Critérios de aceite:
  CA1. Dado ..., quando ..., então ...
Erros:
Origem:

## Casos de uso
### UC-01 <nome>
Ator: · Pré-condição: · Resultado:
Fluxo principal:
  1.
Fluxos alternativos:
  A1.
Erros:
  E1.

## Requisitos não funcionais
| Id | Estado | Categoria | Requisito | Como medir |
|---|---|---|---|---|
| RNF-01 | | Desempenho | | |

## Integrações
| Id | Estado | Sistema | Direção | Quem inicia | Se falhar |
|---|---|---|---|---|---|
| INT-01 | | | | | |

## Restrições técnicas
| Id | Estado | Restrição | Como é verificada |
|---|---|---|---|
| RT-01 | [D] | Laravel Rust full-stack, em projeto único | Revisão do repositório a cada fase |
| RT-02 | [D] | Frontend do framework: Inertia + React + TypeScript + Vite, com Tailwind CSS | Revisão do repositório a cada fase |
| RT-03 | [D] | Regra de negócio somente no Rust | Revisão de código a cada história |

## Dependências e riscos
| Id | Descrição | Probabilidade | Impacto | Resposta |
|---|---|---|---|---|
| R-01 | Framework de backend em beta: mudanças incompatíveis antes da 1.0 | | | Versão fixada; atualização como história própria |

## Pendências
| Id | Item | Estado | Pergunta | Quem responde | Bloqueia |
|---|---|---|---|---|---|

## Rastreabilidade
| Requisito | Origem | Regras | Casos de uso | Histórias |
|---|---|---|---|---|
