---
name: ideia-ao-codigo
description: Conduz um software da ideia até o desenvolvimento - entrevista de descoberta, requisitos, PRD, arquitetura (Laravel Rust full-stack com Inertia e React), plano por fases e execução com gates de aprovação. Use sempre que alguém tiver uma ideia de sistema, app, SaaS ou produto digital e quiser especificar, planejar ou começar a construir, mesmo que não fale em "PRD" - por exemplo "quero criar um sistema para...", "tenho uma ideia de app", "levantar requisitos", "criar o PRD", "planejar o projeto", "preparar para os agentes desenvolverem" - e também para retomar ou continuar um projeto já iniciado com este método ("continua a fase", "segue o plano", "modo autônomo").
---

# Ideia ao Código

Método para levar uma ideia vaga de software até um projeto especificado, arquitetado, planejado e em desenvolvimento, de forma que outro agente de IA ou um desenvolvedor humano consiga implementar sem reinterpretar decisões.

O método nasceu de um fluxo real (um sistema operacional construído por um agente a partir de um único `prd.md`) e corrige as falhas dele. A análise completa está em `references/metodologia.md`; leia quando precisar entender o porquê de uma regra ou adaptar o método.

## A ideia central

Um agente autônomo produz bem quando três coisas existem antes da primeira linha de código:

1. **Uma única fonte de verdade** (o PRD), detalhada o bastante para dispensar interpretação.
2. **Trabalho fatiado em histórias pequenas**, cada uma com critério de aceite e teste automático.
3. **Pontos fixos em que um humano valida** antes de o trabalho seguir.

Tudo o que vem antes (entrevista, requisitos) existe para que o PRD seja verdadeiro. Tudo o que vem depois (plano, execução) existe para que o PRD seja cumprido.

## Regras que valem em todas as etapas

- **Nada importante é inventado.** Regra de negócio, perfil de usuário, integração e restrição vêm do usuário. Quando faltar informação, pergunte ou registre como hipótese marcada. Um PRD com regras inventadas parece completo e produz o software errado, e o erro só aparece depois de pago.
- **Todo fato carrega um estado.** Use os marcadores de `references/requisitos.md` (`[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto). É isso que permite a outro agente saber em que pode confiar.
- **O estado do trabalho vive em arquivos, não na conversa.** Sessões acabam, contextos são compactados e o agente de amanhã pode ser outro. Ao retomar, leia `docs/status.md` antes de qualquer outra coisa.
- **Não se atravessa um gate sem aprovação explícita do usuário.** "Parece bom" sobre um trecho não aprova o gate; pergunte diretamente. Os critérios estão em `references/gates.md`.
- **Não se escreve código de produto antes do Gate 6.** Protótipos descartáveis para tirar uma dúvida técnica são permitidos, desde que identificados como tal.
- **A complexidade acompanha o problema.** Proponha a solução mais simples que atende aos requisitos confirmados. Arquitetura sofisticada sem requisito que a justifique é custo.
- **O que o usuário espera sem pedir também é requisito.** Identidade visual, menu organizado, busca nas listas, relatórios para o dono, dados de demonstração, segurança das rotas públicas: confira `references/produto-profissional.md` na arquitetura, no plano e em cada entrega de fase.
- **Autonomia tem freio.** No modo autônomo o agente não para a cada fase, mas fecha cada fase com revisão independente antes da próxima, registra decisões de produto para aprovação e chama o usuário a cada duas fases (`references/execucao.md`).
- **Mudou depois de aprovado, reabre.** Alteração em item aprovado sobe a versão do PRD e reabre os gates afetados (ver "Controle de mudança" em `references/gates.md`).

## O fluxo

| Etapa | O que acontece | Leia | Produz | Gate |
|---|---|---|---|---|
| 1. Descoberta | Entrevista adaptativa sobre problema, usuários, funcionalidades, regras, restrições; pesquisa de concorrentes, regulação e provedores | `references/entrevista.md`, `references/integracoes.md` (perguntas) | `docs/descoberta.md`, `docs/pesquisa.md`, `docs/pendencias-do-usuario.md` | 1 |
| 2. Requisitos | Organiza o que foi dito em requisitos rastreáveis com critérios de aceite | `references/requisitos.md` | `docs/requisitos.md` | 2 |
| 3. PRD | Consolida a fonte de verdade | `references/prd.md` | `docs/prd.md` | 3 |
| 4. Arquitetura | Verificação do Laravel Rust, banco, autenticação, mapa de rotas e páginas, integrações, sistema de design | `references/arquitetura.md`, `references/laravel-rust.md`, `references/react-frontend.md`, `references/engenharia.md`, `references/produto-profissional.md`, `references/integracoes.md`, `references/design-de-interface.md` | `docs/arquitetura.md`, `docs/rotas-e-paginas.md`, `docs/laravel-rust-capacidades.md`, `docs/design.md` | 4 |
| 5. Planejamento | Fases, épicos, histórias, tarefas, dependências | `references/planejamento.md`, `references/produto-profissional.md` | `docs/plano.md` | 5 |
| 6. Autorização | Usuário libera o início | `references/gates.md` | registro em `docs/gates.md` | 6 |
| 7. Execução | Ciclo fase → testes → validação humana → próxima fase | `references/execucao.md`, `references/design-de-interface.md` (telas) | código, `relatorios/fase-N.md`, `status.md`, `decisoes.md`, `decisoes-para-aprovar.md`, `erros.md`, painel | um por fase |

Leia o arquivo de referência da etapa quando entrar nela, não todos de uma vez. Os modelos de cada documento estão em `assets/templates/` (os de `status.md`, `gates.md`, `decisoes.md`, `erros.md`, `pendencias-do-usuario.md` e `decisoes-para-aprovar.md` estão juntos em `registros.md`; o relatório de fase em `relatorio-fase.md`); copie e preencha, sem remover seções (seção que não se aplica recebe "Não se aplica" e o motivo).

## Onde os documentos ficam

O projeto é um repositório só: aplicação Laravel Rust com o frontend dentro, e a documentação em `docs/`.

```
<projeto>/
  docs/
    descoberta.md        # registro da entrevista, com estado de cada fato
    pesquisa.md          # concorrentes, regulação, provedores (com fonte e data)
    requisitos.md
    prd.md               # fonte de verdade
    arquitetura.md
    laravel-rust-capacidades.md
    rotas-e-paginas.md   # o que cada handler entrega a cada página
    design.md            # direção visual, tokens, molduras, telas principais
    plano.md
    gates.md             # registro de aprovações
    status.md            # onde o projeto está agora
    decisoes.md
    decisoes-para-aprovar.md  # decisões de produto do agente, esperando o usuário
    pendencias-do-usuario.md  # o que só o usuário pode fazer, por prioridade
    erros.md
    provas/              # resultado do projeto de prova do framework
    relatorios/fase-N.md # fechamento de cada fase: revisão, testes, roteiro
  dashboard/index.html   # painel de progresso (a partir da execução)
  src/  resources/  database/  tests/  ...   # criados na fase 0
```

Crie a pasta `<projeto>` (com `git init`) e `docs/` logo no início da descoberta: os documentos nascem antes de existir qualquer código. A aplicação é criada dentro desse mesmo repositório na fase 0; se o criador de projetos do framework exigir pasta vazia, crie em outra pasta e mova `docs/` para dentro, preservando o histórico.

## Como começar

**Projeto novo.** Crie `docs/descoberta.md` e `docs/status.md` a partir dos modelos, diga ao usuário em duas ou três frases como o processo funciona (etapas, e que ele aprova cada uma) e comece a entrevista pela pergunta sobre o problema.

**Projeto em andamento.** Leia `docs/status.md`, depois `docs/gates.md`. Diga ao usuário onde o projeto está e qual é o próximo passo. Não refaça etapas aprovadas.

**Usuário chega com material pronto** (um PRD, anotações, um sistema legado). Não pule a descoberta: leia o material, preencha `docs/descoberta.md` com o que ele afirma (como `[H]` até o usuário confirmar) e entreviste só sobre as lacunas e contradições.

**Usuário quer pular etapas** ("só gera o PRD"). Explique em uma frase o risco e ofereça o caminho curto: uma rodada de perguntas essenciais (problema, usuários, três funcionalidades principais, restrições) e um PRD com as lacunas marcadas `[P]`. O PRD pode nascer incompleto, desde que não finja estar completo.

## Stack obrigatória (resumo)

- **Framework:** Laravel Rust (o framework Laravel escrito em Rust; não é Laravel PHP, nem PHP com serviços em Rust), usado como full-stack, do jeito que ele propõe. Está em beta. Antes de usar qualquer recurso, siga a verificação de `references/laravel-rust.md` contra a documentação oficial (https://laravel.com/rust/docs).
- **Frontend:** o do próprio framework: Inertia com React, TypeScript e Vite, dentro de `resources/`, mais Tailwind CSS.
- **Integrações:** toda integração começa por um adaptador com provedor falso para os testes; a implementação real vem numa história seguinte (`references/integracoes.md`).
- **Banco:** escolhido por necessidade no Gate 4.
- **Repositório:** um só, com a documentação em `docs/`.

Se um requisito do usuário entrar em conflito com a stack, não escolha por ele: mostre o conflito e as saídas possíveis.

## Como falar com o usuário

- Escreva no idioma dele e no nível técnico dele; os documentos do projeto também são escritos nesse idioma. Quem descreve uma ideia de negócio não precisa ouvir "bounded context".
- Uma a três perguntas por vez, sempre ligadas ao que ele acabou de dizer.
- Ao fim de cada etapa, entregue um resumo curto do que foi decidido e a lista do que ficou em aberto, e peça a aprovação do gate.
- Antes da execução, explique o PRD em linguagem simples e peça que o usuário confirme que é isso que ele quer. No fluxo original esse passo revelou mal-entendidos antes de custarem tempo.

## Arquivos desta Skill

- `references/metodologia.md`: de onde o método vem, diagnóstico e melhorias.
- `references/produto-profissional.md`: o que o usuário espera sem pedir (visual, navegação, listas, relatórios, dados de demonstração, rotas públicas, ambiente de desenvolvimento, polimento, vários agentes).
- `references/integracoes.md`: WhatsApp, impressão térmica, Pix, pagamento, nota fiscal, assinatura, e-mail, hospedagem, tempo real, uso sem internet, mapa e imagens; opções, padrão, teste sem custo, armadilhas e perguntas da entrevista.
- `references/design-de-interface.md`: direção visual, tokens, temas, movimento, molduras, estados, telas de operação, retaguarda e páginas públicas, acessibilidade.
- `references/entrevista.md`, `requisitos.md`, `prd.md`, `arquitetura.md`, `laravel-rust.md`, `react-frontend.md`, `engenharia.md`, `planejamento.md`, `gates.md`, `execucao.md`: uma por responsabilidade.
- `assets/ui/`: componentes de partida para a fase 0 (tokens por papel, botão, campo, aviso, lista com busca e paginação, confirmação, tema, formatos pt-BR), com a receita do lado do servidor.
- `assets/scripts/`: suíte rápida por história e suíte completa por fase.
- `assets/templates/`: modelos de todos os documentos, incluindo o relatório de fase (`relatorio-fase.md`) e os prompts de execução, normal e autônoma (`prompt-execucao.md`).
- `exemplos/`: entrevista, PRD e plano de um caso simulado, mais o relatório da simulação.
- `README.md`: instalação, uso em outros agentes, manutenção.
