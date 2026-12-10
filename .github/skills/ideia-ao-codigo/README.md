# Ideia ao Código

Skill que conduz um software da ideia até o desenvolvimento: entrevista de descoberta, requisitos, PRD, arquitetura, plano por fases e execução com gates de aprovação.

Stack fixa: Laravel Rust full-stack em projeto único, com o frontend do próprio framework (Inertia + React + TypeScript + Vite) e Tailwind CSS.

Este arquivo é para pessoas. O agente começa por `SKILL.md`.

## Estrutura

```
ideia-ao-codigo/
├── SKILL.md                      instruções principais: regras, fluxo, índice
├── README.md                     este arquivo
├── references/                   lidas pelo agente conforme a etapa
│   ├── metodologia.md            origem do método, diagnóstico, melhorias
│   ├── entrevista.md             etapa 1
│   ├── requisitos.md             etapa 2 (estados e identificadores)
│   ├── prd.md                    etapa 3
│   ├── arquitetura.md            etapa 4 (camadas, rotas e páginas, banco)
│   ├── laravel-rust.md           etapa 4 e execução
│   ├── react-frontend.md         etapa 4 e execução
│   ├── engenharia.md             princípios de código
│   ├── produto-profissional.md   o que o usuário espera sem pedir
│   ├── integracoes.md            etapas 1 e 4: WhatsApp, impressão, Pix, fiscal, e-mail, hospedagem...
│   ├── design-de-interface.md    etapa 4 e execução: tokens, temas, estados, telas
│   ├── planejamento.md           etapa 5
│   ├── gates.md                  critérios dos gates e controle de mudança
│   └── execucao.md               etapa 7
├── assets/ui/                    componentes de partida da fase 0 (ver assets/ui/README.md)
├── assets/scripts/               rapido.sh (por história) e suite.sh (por fase)
├── assets/templates/             modelos dos documentos que a Skill produz
│   ├── descoberta.md  requisitos.md  prd.md  arquitetura.md
│   ├── laravel-rust-capacidades.md  rotas-e-paginas.md  plano.md
│   ├── registros.md              status, gates, decisões, erros, pendências, decisões para aprovar
│   ├── relatorio-fase.md         fechamento de fase: revisão independente, testes, roteiro
│   └── prompt-execucao.md        prompts para disparar e conduzir a execução
└── exemplos/
    ├── entrevista-exemplo.md  prd-exemplo.md  plano-exemplo.md
    └── simulacao.md              o que foi validado e o que não foi
```

## Instalação

| Ambiente | Como instalar |
|---|---|
| Claude (aplicativo) | Envie o arquivo `ideia-ao-codigo.skill` na área de Skills, se a sua organização permitir |
| Claude Code, por usuário | Copie a pasta para `~/.claude/skills/ideia-ao-codigo/` |
| Claude Code, por projeto | Copie a pasta para `.claude/skills/ideia-ao-codigo/` no repositório |
| Outros agentes com suporte ao formato de Skills (pasta com `SKILL.md`) | Copie a pasta para o diretório de Skills do agente, conforme a documentação dele |
| Agentes sem suporte a Skills, que leem um arquivo de instruções (`AGENTS.md` ou equivalente) | Copie a pasta para o projeto e acrescente ao arquivo de instruções: "Para especificar, planejar ou desenvolver software a partir de uma ideia, leia e siga `ideia-ao-codigo/SKILL.md`." |
| Chat sem acesso a arquivos | Cole `SKILL.md` e o arquivo de referência da etapa atual; guarde você mesmo os documentos produzidos |

O arquivo `.skill` é um zip da pasta. Os caminhos de instalação variam entre versões dos agentes; confirme na documentação do seu.

## Uso

Diga ao agente a sua ideia ("quero criar um sistema para...") ou peça a etapa ("levantar os requisitos", "criar o PRD"). O agente explica o processo, entrevista você e pede a sua aprovação ao fim de cada etapa:

1. Descoberta → 2. Requisitos → 3. PRD → 4. Arquitetura → 5. Planejamento → 6. Autorização → 7. Execução por fases

Para retomar em outra sessão ou em outro agente: "continue o projeto; leia `docs/status.md` primeiro".

Para a execução, use os prompts de `assets/templates/prompt-execucao.md`.

## O que você precisa saber antes de usar

- **O Laravel Rust está em beta.** A documentação avisa que pode haver mudanças incompatíveis antes da versão 1.0. A Skill trata isso como risco que você aceita explicitamente no Gate 4.
- **A Skill segue o caminho padrão do framework:** um projeto só, com páginas React entregues por Inertia. Não há repositório de frontend separado nem API intermediária; uma API JSON só é criada se houver consumidor externo.
- **O que a Skill sabe sobre o Laravel Rust é de segunda mão.** A seção 3 de `references/laravel-rust.md` vem de um resumo da documentação, não conferido página a página. O agente é instruído a confirmar tudo em https://laravel.com/rust/docs antes de usar, e precisa de acesso à web ou das páginas coladas por você.
- **A validação feita até aqui é uma simulação de mesa.** Leia `exemplos/simulacao.md`.

## Compatibilidade

A Skill é feita de arquivos Markdown e não depende de ferramenta exclusiva de um agente.

| O método precisa de | Se o agente não tiver |
|---|---|
| Ler e escrever arquivos | Você guarda os documentos e os cola quando pedido |
| Executar comandos (a partir da etapa 7) | A Skill serve até o Gate 5; a execução é feita por outro agente ou por pessoas, a partir dos mesmos documentos |
| Acesso à web (verificação do Laravel Rust, no Gate 4) | Você fornece as páginas da documentação |
| Memória entre sessões | Não é necessária: o estado está em `docs/status.md` |
| Perguntas interativas com opções | Não são necessárias: as perguntas são feitas em texto |
| Sessões longas (`tmux`, `/loop` no Claude Code) | Opcionais: sem elas, você pede "continue" a cada retomada |
| Rust, Node e a ferramenta de linha de comando do framework instalados (etapa 7) | A execução não começa; a Skill confere isso no Gate 6 |
| Subagentes | Não são usados |

Coisas específicas de plataforma mencionadas na Skill: `tmux` e `/loop` (Claude Code), descritos como opcionais em `execucao.md` e `prompt-execucao.md`.

## Manutenção

**Quando atualizar**

| Gatilho | O que revisar |
|---|---|
| Nova versão do Laravel Rust, e sobretudo a 1.0 | `references/laravel-rust.md`: seção 3 inteira, estados da matriz, aviso de beta; `gates.md` (critério de aceite do beta) |
| A Laravel publicar Skills oficiais para agentes | `laravel-rust.md`: apontar para elas e reduzir a seção 3 |
| Confirmado como criar o projeto com React e como a autenticação funciona | `laravel-rust.md` seção 2, `react-frontend.md`, `arquitetura.md` (autenticação) |
| Mudança nas ferramentas de frontend | `references/react-frontend.md` |
| Provedor mudou de preço, limite ou regra; nova integração comum | `references/integracoes.md`, com a data da conferência |
| Um projeto real revelar etapa confusa ou regra ignorada | O arquivo da etapa; registre o caso em `exemplos/simulacao.md` |

**Como alterar sem quebrar**

- Uma responsabilidade por arquivo. Regra nova vai para o arquivo da etapa; `SKILL.md` só ganha o que vale para todas as etapas.
- Mantenha `SKILL.md` curto: é o único arquivo sempre carregado.
- Ao mudar um estado, identificador ou nome de arquivo, procure o termo em toda a pasta: referências, modelos e exemplos precisam concordar.
- Explique o motivo de cada regra nova. Regra sem motivo é seguida ao pé da letra onde não cabe e ignorada onde cabe.
- Ao mudar um critério de gate, confira se o modelo correspondente tem onde registrar a evidência.
- Não escreva em `laravel-rust.md` nada que você não tenha visto na documentação oficial; se vier de outra fonte, marque a origem.

**Como testar uma alteração**

Rode a Skill em um agente novo, com duas ou três ideias diferentes (uma vaga, uma com material pronto, uma com requisito que o framework talvez não atenda), e leia a transcrição: o agente inventou alguma regra? Atravessou algum gate sem aprovação? Citou API do framework sem consultar a documentação? Usou sintaxe de Laravel PHP?

**Para trocar a stack**

A stack está concentrada em `laravel-rust.md`, `react-frontend.md`, `arquitetura.md`, nas restrições RT-01 a RT-03 dos modelos, na ordem de tarefas de `planejamento.md` e no Gate 4. Para separar frontend e backend em repositórios distintos, esses são os arquivos a reescrever, acrescentando um contrato de API versionado entre os dois. O restante do método não depende dela.
