# Metodologia: origem, diagnóstico e melhorias

Este arquivo registra de onde o método vem e por que cada peça existe. Consulte ao adaptar a Skill ou quando uma regra parecer arbitrária.

## 1. O fluxo original

O caso de origem: um agente (Claude Code) escreveu um sistema operacional de 32 bits (bootloader, kernel, drivers, interface gráfica, programas) a partir de um único `prd.md`, em seis fases e 34 histórias, com um humano testando em hardware real ao fim de cada fase. Fontes: a transcrição do vídeo do autor e o repositório público do projeto.

### Como o processo começou

- O autor passou horas conversando com uma IA para montar o PRD: projeto, regras, fases e o que cada fase entrega. Essa conversa não tinha estrutura registrada.
- Antes de executar, pediu a uma IA que explicasse o PRD em linguagem simples. Serviu de conferência de entendimento.

### Como o PRD foi estruturado

- **Seção "leia primeiro, agente"**: siga a ordem das fases e histórias; só marque uma história como feita quando os testes automáticos passarem; registre tudo; pare ao fim de cada fase; em decisão não prevista, escolha a opção mais simples e anote o motivo em `docs/decisoes.md`.
- **Regras e restrições fixadas antes**: o que era proibido (copiar código, usar bibliotecas prontas) e o que era permitido (manuais, especificações).
- **Arquitetura fixada antes**: plataforma, linguagens, modelo de execução.
- **Fases e histórias numeradas** (H01 a H34), cada história com critérios de aceite e um teste automático.
- **Escopo negativo explícito**: sem rede, sem Wi-Fi, sem som, com a justificativa.

### Como a execução foi conduzida

- Um prompt curto disparou tudo: leia o PRD, execute, só me chame ao fim de cada etapa, documente, mantenha um painel de progresso.
- Autonomia total dentro da fase; parada obrigatória no fim.
- Ao fim de cada fase: roda todos os testes anteriores (regressão), gera o artefato testável, escreve o roteiro de teste e avisa o humano com uma mensagem padrão: o que foi feito, o que você deve ver, problemas conhecidos.
- O humano testa no ambiente real e responde "fase X ok" ou descreve o sintoma (com foto).
- Problema relatado vira uma história de correção, com um teste que reproduz o defeito, e a fase é reentregue.
- Documentação viva: `status.md`, painel HTML, diário, `erros.md` (sintoma, causa, correção), um commit por história no formato `H0X: descrição`.
- Economia: planejar antes de escrever, não ler arquivos inteiros sem necessidade, mudar de estratégia se o mesmo erro se repetir mais de três vezes, criar tag no git antes de mudanças grandes, retomar lendo `status.md`.

### O que determinava "concluído"

- História: testes automáticos passando e commit feito.
- Fase: regressão completa passando, artefato gerado, humano confirmou no ambiente real.

## 2. Diagnóstico

### O que funcionou e foi preservado

| Prática | Por que funciona |
|---|---|
| PRD único como fonte de verdade | O agente não precisa adivinhar nem conciliar documentos |
| Instruções ao agente dentro do próprio PRD | As regras de trabalho viajam com a especificação |
| Histórias pequenas com teste automático | "Feito" deixa de ser opinião |
| Parada humana ao fim de cada fase | Erros são pegos antes de virar base para a fase seguinte |
| Mensagem de entrega com "o que você deve ver" | O humano sabe o que conferir sem ler o código |
| Bug vira história com teste que o reproduz | O defeito não volta |
| Registro de decisões e de erros | Outro agente (ou outra sessão) entende o porquê |
| "Opção mais simples + anotar" para o imprevisto | Mantém o agente andando sem inventar escopo |
| Retomada por `status.md` | Sobrevive a limite de uso e troca de sessão |
| Troca de estratégia após três falhas iguais | Evita gastar recursos em um beco |

### Falhas e lacunas

1. **Descoberta sem método.** O PRD saiu de uma conversa longa e livre. Para um projeto pessoal com requisitos na cabeça do autor, bastou. Para um produto com usuários, perfis e regras de negócio, perguntas esquecidas viram retrabalho.
2. **Sem distinção entre fato, hipótese e pendência.** Tudo no PRD tinha o mesmo peso. O agente não sabia o que era decisão firme.
3. **Um único gate (por fase de execução).** Não houve aprovação formal de requisitos, arquitetura ou plano. O erro de especificação só aparece no teste.
4. **Ambiente de teste diferente do real.** Os dois defeitos sérios (teclado travado pelo touchpad, pendrive não enumerado) passavam no emulador e falhavam no hardware. O plano não listava de antemão o que o teste automático não conseguia cobrir.
5. **Defeitos pequenos levados adiante informalmente.** "Corrige no começo da próxima fase" foi combinado na conversa, sem registro.
6. **Mudança de escopo sem controle.** No fim, itens foram cancelados e um novo foi pedido por prompt avulso. Houve também divergência entre o PRD e o ambiente de fato usado (versão do sistema da VPS).
7. **Sem fronteira interna documentada.** O caso não tinha backend e frontend web, então não há nada nele sobre o que um lado entrega ao outro nem sobre como evitar que uma mudança em um quebre o outro.
8. **Aceite humano só visual.** Sem roteiro que ligasse cada teste manual a um requisito.
9. **Restrições não verificáveis.** "Não copie código" dependia da palavra do agente. Regras que não podem ser conferidas devem ser declaradas como tal.
10. **Progresso medido por histórias concluídas**, não por valor entregue ou risco eliminado.

## 3. O que este método acrescenta

| Falha | Resposta no método |
|---|---|
| 1 | Entrevista adaptativa com mapa de cobertura (`entrevista.md`) |
| 2 | Estado em todo fato: `[C] [D] [H] [P] [A]` (`requisitos.md`) |
| 3 | Seis gates antes do código, com critérios objetivos (`gates.md`) |
| 4 | Seção "o que os testes automáticos não cobrem" no plano de cada fase (`planejamento.md`) |
| 5 | Toda pendência aceita vira história registrada antes de a fase seguinte começar (`execucao.md`) |
| 6 | Controle de mudança com versão do PRD e reabertura de gates (`gates.md`) |
| 7 | Mapa de rotas e páginas com props tipadas e testadas; fatias verticais (`arquitetura.md`, `planejamento.md`) |
| 8 | Roteiro de teste humano por fase, cada passo ligado a um requisito (`execucao.md`) |
| 9 | Cada restrição do PRD declara como é verificada, ou que não é verificável (`prd.md`) |
| 10 | Fases ordenadas por risco e por valor, cada uma entregando algo utilizável (`planejamento.md`) |

Também foi acrescentada a verificação de maturidade da stack (`laravel-rust.md`): o caso original usava ferramentas estáveis há décadas; esta Skill fixa um framework novo, e presumir recursos é o risco técnico mais provável.

## 4. O método em uma página

```
Ideia
  └─ Entrevista ─────────────► descoberta.md      Gate 1: entendi certo?
       └─ Requisitos ────────► requisitos.md      Gate 2: é isso e só isso?
            └─ PRD ──────────► prd.md             Gate 3: fonte de verdade aprovada?
                 └─ Arquitetura ► arquitetura.md, rotas-e-paginas.md   Gate 4: como será construído?
                      └─ Plano ─► plano.md        Gate 5: em que ordem, com que testes?
                           └─ Autorização          Gate 6: pode começar?
                                └─ Execução: fase → histórias → testes → validação humana → próxima fase
```

Dentro da execução vale o ciclo do fluxo original. Antes dela, vale a ideia de que cada documento só é escrito a partir do anterior aprovado.
