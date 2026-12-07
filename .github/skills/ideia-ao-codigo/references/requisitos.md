# Engenharia de requisitos

Transforma o que foi dito na entrevista em requisitos numerados, verificáveis e rastreáveis. Nada novo nasce aqui: se ao escrever um requisito você precisar de uma informação que o usuário não deu, volte a perguntar.

## Estados

Todo item de `descoberta.md`, `requisitos.md` e `prd.md` carrega um marcador.

| Marcador | Significado | Pode ser implementado? |
|---|---|---|
| `[C]` | Confirmado pelo usuário | Sim |
| `[D]` | Decisão técnica aprovada pelo usuário | Sim |
| `[H]` | Hipótese: sugerida ou deduzida, ainda não confirmada | Não |
| `[P]` | Pendência: informação que falta e alguém precisa trazer | Não |
| `[A]` | Decisão em aberto: as opções são conhecidas, falta escolher | Não |

Um requisito só fica `[C]` quando o usuário confirma o texto do requisito, não apenas o assunto.

## Identificadores

| Prefixo | Item |
|---|---|
| `P-01` | Perfil de usuário |
| `RF-01` | Requisito funcional |
| `RNF-01` | Requisito não funcional |
| `RN-01` | Regra de negócio |
| `UC-01` | Caso de uso |
| `INT-01` | Integração |
| `RT-01` | Restrição técnica |
| `R-01` | Risco |
| `Q-01` | Pergunta em aberto |

Os números não são reaproveitados. Item removido fica riscado, com o motivo.

## O que documentar

- **Perfis e permissões:** uma matriz perfil × ação (ver, criar, editar, excluir, aprovar) para cada entidade relevante.
- **Requisitos funcionais:** um por comportamento observável.
- **Regras de negócio:** separadas dos requisitos funcionais, porque uma regra costuma valer para vários deles.
- **Casos de uso e jornadas:** fluxo principal, fluxos alternativos e o que acontece em cada erro.
- **Requisitos não funcionais:** com número e forma de medir.
- **Integrações:** o quê, em que direção, quem inicia, o que acontece se o outro lado falhar.
- **Restrições técnicas, dependências e riscos.**

## Formato de um requisito funcional

```
### RF-07 [C] Cancelar agendamento
Objetivo: permitir que o paciente libere o horário sem ligar para a clínica.
Perfis: P-01 Paciente, P-02 Recepção.
Comportamento: o paciente cancela um agendamento futuro pela própria conta;
  a recepção cancela qualquer agendamento futuro.
Regras: RN-03 (antecedência mínima), RN-04 (limite de cancelamentos).
Critérios de aceite:
  CA1. Dado um agendamento a mais de 24h, quando o paciente cancela, então o
       horário volta a ficar disponível e o paciente recebe confirmação.
  CA2. Dado um agendamento a menos de 24h, quando o paciente tenta cancelar,
       então o sistema recusa e mostra o telefone da clínica.
  CA3. Dado qualquer agendamento futuro, quando a recepção cancela, então o
       sistema registra quem cancelou e o motivo informado.
Erros: agendamento já cancelado → mensagem informativa, sem alteração.
Origem: descoberta.md, bloco "Cancelamentos".
```

## Teste de qualidade

Antes de marcar um requisito como pronto para o gate, confira:

- **É verificável?** Dá para escrever um teste que passa ou falha. "O sistema deve ser rápido" não passa; "a lista de horários carrega em até 2 s com 500 agendamentos no dia" passa.
- **É único?** Descreve um comportamento. Se tem "e" ligando duas ações independentes, divida.
- **É completo?** Diz quem, o quê, em que condição, e o que acontece quando a condição não vale.
- **Não prescreve implementação?** Diz o que o sistema faz, não como (exceto restrições técnicas declaradas).
- **Tem origem?** Aponta para o trecho da descoberta de onde veio.
- **Tem critério de aceite?** Pelo menos um para o caminho principal e um para cada regra que o afeta.

Palavras que indicam requisito vago: "fácil", "rápido", "intuitivo", "flexível", "robusto", "quando necessário", "etc.", "entre outros". Troque por um número, uma lista fechada ou um exemplo, ou marque `[P]` com a pergunta que resolve.

## Requisitos não funcionais

Pergunte por número em cada categoria relevante. Se o usuário não tiver número, proponha um valor realista para o porte declarado e marque `[H]`.

- Desempenho (tempo de resposta, volume)
- Disponibilidade (janela aceitável de indisponibilidade)
- Segurança e privacidade (dados sensíveis, obrigações legais como LGPD, retenção)
- Escalabilidade (quantos usuários no lançamento e em um ano)
- Acessibilidade e dispositivos
- Auditoria (o que precisa de histórico de quem fez o quê)
- Backup e recuperação
- Custo de infraestrutura

## Rastreabilidade

Mantenha no fim de `requisitos.md` a tabela:

| Requisito | Origem (descoberta) | Regras | Casos de uso | Histórias (preenchido no plano) |
|---|---|---|---|---|

Ela responde duas perguntas nos gates seguintes: "todo requisito tem quem o implemente?" e "toda história implementa algo pedido?".

## Fechamento da etapa

Apresente ao usuário: contagem de itens por estado, a lista completa de `[H]`, `[P]` e `[A]`, e os requisitos que você considera de maior risco. Resolva o que der na conversa. Depois peça a aprovação do Gate 2.
