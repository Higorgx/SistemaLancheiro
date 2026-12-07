# PRD — <nome do projeto>

Versão: 0.1 (rascunho) · Data: AAAA-MM-DD · Aprovado por: —

Estados: `[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto.

## 0. Leia primeiro, agente

1. Leia este documento inteiro antes de começar. Ele é a fonte de verdade; se outro documento discordar, este vence e a divergência deve ser relatada.
2. Siga a ordem de fases e histórias de `plano.md`.
3. Uma história só está feita quando seus critérios de aceite têm teste automático e todos os testes passam.
4. Não implemente itens marcados `[H]`, `[P]` ou `[A]`. Pare e pergunte.
5. Em decisão técnica não prevista, escolha a opção mais simples que atende aos requisitos e registre o motivo em `docs/decisoes.md`. Se a decisão muda comportamento visível, regra de negócio, dado guardado ou custo, pare e pergunte.
6. Pare ao fim de cada fase e aguarde a validação humana.
7. Mantenha `status.md` atualizado; ao retomar, comece por ele.
8. Laravel Rust full-stack, com páginas React entregues por Inertia, em projeto único. Antes de implementar, confirme cada recurso na documentação oficial da versão instalada (https://laravel.com/rust/docs) e no código do projeto; resumos e conhecimento geral não valem como confirmação. O que não encontrar é "não confirmado", não "inexistente". Não use sintaxe de Laravel PHP.
9. Regra de negócio e autorização ficam no Rust. A página apresenta o que recebe. Ao mudar rotas, páginas ou props, atualize `docs/rotas-e-paginas.md` e os dois lados na mesma história.

## 1. Visão geral
<o produto em um parágrafo, em linguagem simples>

## 2. Contexto e problema

## 3. Objetivos

## 4. Público-alvo, personas e perfis

## 5. Escopo
### 5.1 Dentro do escopo da primeira versão
### 5.2 Fora do escopo (com motivo)
| Item | Motivo | Reavaliar quando |
|---|---|---|
### 5.3 Versões futuras

## 6. Funcionalidades
<uma subseção por funcionalidade: objetivo, perfis, comportamento, RFs relacionados>

## 7. Requisitos funcionais
<RF-xx completos, como em requisitos.md>

## 8. Regras de negócio

## 9. Fluxos de usuário e casos de uso

## 10. Requisitos não funcionais
### 10.1 Desempenho
### 10.2 Segurança e privacidade
### 10.3 Disponibilidade, backup e recuperação
### 10.4 Acessibilidade e dispositivos
### 10.5 Auditoria

## 11. Integrações

## 12. Restrições técnicas
| Id | Restrição | Como é verificada |
|---|---|---|

## 13. Riscos e dependências

## 14. Critérios de sucesso
| Critério | Medida | Quando medir |
|---|---|---|

## 15. Pendências e decisões em aberto
| Id | Item | Estado | O que falta | Bloqueia qual fase |
|---|---|---|---|---|

## 16. Histórico de versões
| Versão | Data | Mudança | Gates reabertos | Aprovado por |
|---|---|---|---|---|
