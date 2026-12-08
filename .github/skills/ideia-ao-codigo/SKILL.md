---
name: ideia-ao-codigo
description: Conduz um software da ideia até o desenvolvimento - entrevista de descoberta, requisitos, PRD, arquitetura (Laravel Rust full-stack com Inertia e React), plano por fases e execução com gates de aprovação. Use sempre que alguém tiver uma ideia de sistema, app, SaaS ou produto digital e quiser especificar, planejar ou começar a construir, mesmo que não fale em "PRD" - por exemplo "quero criar um sistema para...", "tenho uma ideia de app", "levantar requisitos", "criar o PRD", "planejar o projeto", "preparar para os agentes desenvolverem" - e também para retomar um projeto já iniciado com este método.
---

# Ideia ao Código

Método para levar uma ideia vaga de software até um projeto especificado, arquitetado, planejado e em desenvolvimento, de forma que outro agente de IA ou um desenvolvedor humano consiga implementar sem reinterpretar decisões.

O método nasceu de um fluxo real (um sistema operacional construído por um agente a partir de um único `prd.md`) e corrige as falhas dele. A análise completa está em `references/metodologia.md`; leia quando precisar entender o porquê de uma regra ou adaptar o método.

## Regras extras de arquitetura

- Na etapa de arquitetura, crie um projeto Laravel Rust descartável em pasta temporária antes de fechar qualquer decisão que dependa da versão do framework.
- Confirme `Cargo.toml`, `Cargo.lock`, `package.json`, estrutura gerada e recursos críticos nesse projeto. Não transforme pendência de framework em decisão `[D]` sem a prova.
- Para sistemas multi-loja, aplique `assets/templates/multi-loja.md` antes do Gate 4. O checklist cobre tenant central, RLS, jobs, webhooks, broadcasts, P-05, chaves compostas e testes de cruzamento.
- Se `frontend-design` e `web-design-guidelines` não estiverem instaladas no projeto, instale antes da etapa de arquitetura com:
  - `npx skills add anthropics/skills --skill frontend-design -a claude-code -y`
  - `npx skills add vercel-labs/agent-skills --skill web-design-guidelines -a claude-code -y`
- Na etapa de arquitetura, carregue `frontend-design` para gerar `docs/design.md` com: superfícies, público, ação principal, restrições, paleta, tipografia, wireframes ASCII, detalhe diferenciador e componentes base.
- Use `assets/templates/design.md` como modelo-base obrigatório do guia visual (paleta, tipografia Archivo empacotada no build, comanda, trilho e regras de texto em PT-BR).
- Use `assets/templates/dashboard-index.html` como modelo-base obrigatório do painel; durante a execução, atualize somente o bloco JSON `script#dados`.
- Leia `references/interface.md` antes de escrever `docs/design.md` e antes de qualquer tela: o guia visual precisa cobrir estrutura do aplicativo, os dois temas e movimento.

## Regras extras de implementação de tela

- Leitura obrigatória antes de qualquer tela: `references/interface.md`.
- Em toda história que cria ou altera tela, carregue `frontend-design` antes de codar a interface.
- Ao concluir cada tela, revise com `web-design-guidelines` e registre achados e correções no status da história.
- Em modo normal (não autônomo), apresente paleta, tipografia e wireframes, e aguarde aprovação antes de codar interface.
- Em modo normal, apresente também uma tela de exemplo já construída na estrutura do aplicativo, e aguarde aprovação antes de construir as demais telas.
- Em modo autônomo, grave `docs/design.md`, registre no dashboard e siga para implementação.
- Em modo autônomo, siga sem essa aprovação e salve as capturas de tela (dois temas, computador e celular) no relatório da fase para revisão posterior.
- Em modo autônomo, preserve o layout do dashboard e altere somente o bloco `script#dados` a cada história e a cada gate.

## A ideia central

Um agente autônomo produz bem quando três coisas existem antes da primeira linha de código:

1. **Uma única fonte de verdade** (o PRD), detalhada o bastante para dispensar interpretação.
2. **Trabalho fatiado em histórias pequenas**, cada uma com critério de aceite e teste automático.
3. **Pontos fixos em que um humano valida** antes de o trabalho seguir.

Tudo o que vem antes (entrevista, requisitos) existe para que o PRD seja verdadeiro. Tudo o que vem depois (plano, execução) existe para que o PRD seja cumprido.

## Regras que valem em todas as etapas

- **Nada importante é inventado.** Regra de negócio, perfil de usuário, integração e restrição vêm do usuário. Quando faltar informação, pergunte ou registre como hipótese marcada. Um PRD com regras inventadas parece completo e produz o software errado, e o erro só aparece depois de pago.
- **Sobre o framework, nada é presumido.** Antes de decidir ou implementar qualquer coisa que dependa do Laravel Rust, confirme na documentação oficial da versão em uso e no código real do projeto. Resumos, exemplos de terceiros, conhecimento geral e os próprios arquivos desta Skill são mapa de navegação, não confirmação. O que não for encontrado é "não confirmado", não "inexistente". A regra completa está no início de `references/laravel-rust.md`.
- **Todo fato carrega um estado.** Use os marcadores de `references/requisitos.md` (`[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto). É isso que permite a outro agente saber em que pode confiar.
- **O estado do trabalho vive em arquivos, não na conversa.** Sessões acabam, contextos são compactados e o agente de amanhã pode ser outro. Ao retomar, leia `docs/status.md` antes de qualquer outra coisa.
- **Não se atravessa um gate sem aprovação explícita do usuário.** "Parece bom" sobre um trecho não aprova o gate; pergunte diretamente. Os critérios estão em `references/gates.md`.
- **Não se escreve código de produto antes do Gate 6.** Protótipos descartáveis para tirar uma dúvida técnica são permitidos, desde que identificados como tal.
- **A complexidade acompanha o problema.** Proponha a solução mais simples que atende aos requisitos confirmados. Arquitetura sofisticada sem requisito que a justifique é custo.
- **Mudou depois de aprovado, reabre.** Alteração em item aprovado sobe a versão do PRD e reabre os gates afetados (ver "Controle de mudança" em `references/gates.md`).

## O fluxo

| Etapa | O que acontece | Leia | Produz | Gate |
|---|---|---|---|---|
| 1. Descoberta | Entrevista adaptativa sobre problema, usuários, funcionalidades, regras, restrições | `references/entrevista.md` | `docs/descoberta.md` | 1 |
| 2. Requisitos | Organiza o que foi dito em requisitos rastreáveis com critérios de aceite | `references/requisitos.md` | `docs/requisitos.md` | 2 |
| 3. PRD | Consolida a fonte de verdade | `references/prd.md` | `docs/prd.md` | 3 |
| 4. Arquitetura | Verificação do Laravel Rust, banco, autenticação, mapa de rotas e páginas | `references/arquitetura.md`, `references/laravel-rust.md`, `references/react-frontend.md`, `references/engenharia.md`, `references/interface.md`, `frontend-design` | `docs/arquitetura.md`, `docs/design.md`, `docs/rotas-e-paginas.md`, `docs/laravel-rust-capacidades.md` | 4 |
| 5. Planejamento | Fases, épicos, histórias, tarefas, dependências | `references/planejamento.md` | `docs/plano.md` | 5 |
| 6. Autorização | Usuário libera o início | `references/gates.md` | registro em `docs/gates.md` | 6 |
| 7. Execução | Ciclo fase → testes → validação humana → próxima fase | `references/execucao.md`, `references/interface.md`, `frontend-design`, `web-design-guidelines` | código, `status.md`, `decisoes.md`, `erros.md`, painel | um por fase |

Leia o arquivo de referência da etapa quando entrar nela, não todos de uma vez. Os modelos de cada documento estão em `assets/templates/` (os de `status.md`, `gates.md`, `decisoes.md` e `erros.md` estão juntos em `registros.md`); copie e preencha, sem remover seções (seção que não se aplica recebe "Não se aplica" e o motivo).

## Onde os documentos ficam

O projeto é um repositório só: aplicação Laravel Rust com o frontend dentro, e a documentação em `docs/`.

```
<projeto>/
  docs/
    descoberta.md        # registro da entrevista, com estado de cada fato
    requisitos.md
    prd.md               # fonte de verdade
    arquitetura.md
    design.md            # identidade visual e wireframes
    laravel-rust-capacidades.md
    rotas-e-paginas.md   # o que cada handler entrega a cada página
    plano.md
    gates.md             # registro de aprovações
    status.md            # onde o projeto está agora
    decisoes.md
    erros.md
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
- **Frontend:** o padrão do próprio framework: Inertia com React, TypeScript, Vite e Tailwind CSS, dentro de `resources/`.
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
- `references/entrevista.md`, `requisitos.md`, `prd.md`, `arquitetura.md`, `laravel-rust.md`, `react-frontend.md`, `engenharia.md`, `planejamento.md`, `gates.md`, `execucao.md`: uma por responsabilidade.
- `references/interface.md`: padrão de interface (estrutura do aplicativo, temas, acabamento, movimento, bibliotecas, dados de exemplo).
- `assets/templates/`: modelos de todos os documentos.
- `exemplos/`: entrevista, PRD e plano de um caso simulado, mais o relatório da simulação.
- `README.md`: instalação, uso em outros agentes, manutenção.
