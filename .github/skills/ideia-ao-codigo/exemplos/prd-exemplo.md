# Exemplo de PRD (resumido)

Continuação do caso de `entrevista-exemplo.md`. Para caber como exemplo, traz dois requisitos funcionais por extenso e os demais em lista; um PRD real traz todos por extenso. Os dados são fictícios.

---

# PRD — Agenda Fisio

Versão: 1.0 · Data: 2026-12-07 · Aprovado por: Marina e Renato (Gate 3)

Estados: `[C]` confirmado, `[D]` decisão aprovada, `[H]` hipótese, `[P]` pendência, `[A]` decisão em aberto.

## 0. Leia primeiro, agente
(Texto padrão do modelo, sem alterações.)

## 1. Visão geral
Sistema web em que os pacientes de uma clínica de fisioterapia marcam, remarcam e cancelam sessões pelo celular a qualquer hora, e em que a recepção e os fisioterapeutas administram a agenda de cada local de atendimento.

## 2. Contexto e problema
- [C] A marcação é feita por WhatsApp com a recepção, que consulta uma agenda de papel.
- [C] Fora do horário comercial ninguém responde; pedidos se perdem.
- [C] Faltas sem aviso deixam horários vazios e geram conflito sobre sessões de pacote.

## 3. Objetivos
- [C] Permitir marcação a qualquer hora, sem intervenção da recepção.
- [C] Reduzir faltas sem aviso.
- [C] Dar à recepção uma agenda única e confiável.

## 4. Público-alvo e perfis
| Id | Perfil | Precisa de |
|---|---|---|
| P-01 [C] | Paciente | Marcar, ver, remarcar e cancelar as próprias sessões |
| P-02 [C] | Recepção | Ver e administrar toda a agenda; marcar em nome de pacientes |
| P-03 [C] | Fisioterapeuta | Ver a própria agenda; bloquear horários |
| P-04 [C] | Administração | Cadastrar profissionais, locais, horários de atendimento e usuários |

## 5. Escopo
### 5.1 Primeira versão
Agenda por profissional e local; marcação, remarcação e cancelamento; regra de antecedência; identificação do paciente por código; administração; lembrete na véspera.

### 5.2 Fora do escopo
| Item | Motivo | Reavaliar quando |
|---|---|---|
| Pacotes e saldo de sessões | Decisão de focar a primeira versão na agenda [C] | Após 2 meses de uso |
| Pagamentos online | Não pedido | Junto com pacotes |
| Prontuário e evolução clínica | Dado de saúde sensível; exige tratamento próprio [C] | Sem previsão |
| Aplicativo nativo | Site responsivo atende [C] | Se houver demanda |

### 5.3 Versões futuras
Pacotes; segunda unidade com equipe própria; lista de espera.

## 7. Requisitos funcionais

### RF-03 [C] Marcar sessão
Objetivo: o paciente reserva um horário sem falar com a recepção.
Perfis: P-01; P-02 em nome de um paciente.
Comportamento: o paciente escolhe local, profissional e um horário livre nos próximos 30 dias e confirma. O horário deixa de aparecer como livre para os demais.
Regras: RN-01, RN-02.
Critérios de aceite:
- CA1. Dado um horário livre, quando o paciente confirma, então a sessão é criada e aparece em "minhas sessões" e na agenda da recepção.
- CA2. Dado que duas pessoas confirmam o mesmo horário ao mesmo tempo, então apenas uma sessão é criada e a outra pessoa recebe a mensagem "este horário acabou de ser ocupado".
- CA3. Dado um paciente com 3 sessões futuras marcadas, quando tenta marcar a quarta, então o sistema recusa e informa o limite (RN-02).
Erros: horário bloqueado pelo profissional entre a listagem e a confirmação → mesma mensagem do CA2.
Origem: descoberta, bloco "Marcação".

### RF-07 [C] Cancelar sessão
Objetivo: liberar o horário sem ligar para a clínica.
Perfis: P-01, P-02.
Comportamento: o paciente cancela sessão futura própria; a recepção cancela qualquer sessão futura.
Regras: RN-03.
Critérios de aceite:
- CA1. Dado uma sessão a mais de 24h, quando o paciente cancela, então o horário volta a ficar livre.
- CA2. Dado uma sessão a menos de 24h, quando o paciente tenta cancelar, então o sistema recusa e mostra o telefone da clínica.
- CA3. Dado qualquer sessão futura, quando a recepção cancela, então o sistema registra quem cancelou e o motivo.
Erros: sessão já cancelada → mensagem informativa, sem alteração.
Origem: descoberta, bloco "Cancelamentos".

### Demais requisitos (por extenso no documento real)
RF-01 [C] Identificar paciente por código enviado ao telefone · RF-02 [C] Listar horários livres · RF-04 [C] Ver minhas sessões · RF-05 [C] Remarcar · RF-06 [C] Marcar em nome do paciente · RF-08 [C] Agenda do dia e da semana · RF-09 [C] Bloquear horários · RF-10 [C] Cadastrar profissionais, locais e horários de atendimento · RF-11 [C] Gerir usuários internos · RF-12 [P] Lembrete na véspera por WhatsApp

## 8. Regras de negócio
- RN-01 [C] Cada sessão pertence a um profissional e a um local; um profissional não tem duas sessões no mesmo horário.
- RN-02 [H] Um paciente pode ter no máximo 3 sessões futuras marcadas. *Sugerido pelo agente para evitar reserva em massa; Marina ainda não confirmou.*
- RN-03 [C] O paciente só cancela ou remarca com 24 horas de antecedência; a recepção, a qualquer momento.
- RN-04 [C] Sessões duram 50 minutos, com início em horários fixos definidos por profissional.

## 10. Requisitos não funcionais
| Id | Requisito | Como medir |
|---|---|---|
| RNF-01 [H] | Lista de horários carrega em até 2 s em rede móvel 4G | Teste ponta a ponta com limitação de rede |
| RNF-02 [C] | Uso principal em celular; telas a partir de 360 px | Teste em dois aparelhos reais por fase |
| RNF-03 [C] | Dados pessoais limitados a nome e telefone; sem dado clínico | Revisão do modelo de dados no Gate 4 |
| RNF-04 [C] | Registro de quem criou, alterou e cancelou cada sessão | Teste de integração |
| RNF-05 [P] | Backup diário com retenção a definir | Depende do orçamento (Q-01) |

## 11. Integrações
- INT-01 [A] Envio do código de identificação: SMS ou WhatsApp. Decidir no Gate 4 com custos.
- INT-02 [P] Lembrete por WhatsApp (RF-12): viabilidade e custo a verificar.

## 12. Restrições técnicas
| Id | Restrição | Como é verificada |
|---|---|---|
| RT-01 [D] | Laravel Rust full-stack, em projeto único | Revisão do repositório por fase |
| RT-02 [D] | Frontend do framework: Inertia + React + TypeScript + Vite, com Tailwind CSS | Revisão do repositório por fase |
| RT-03 [D] | Regra de negócio somente no Rust | Revisão de código por história |

## 13. Riscos
| Id | Risco | Resposta |
|---|---|---|
| R-01 | Framework de backend em beta | Versão fixada; atualização como história própria; aceite no Gate 4 |
| R-02 | Custo de mensagens maior que o orçamento | Decidir INT-01 e INT-02 com valores; alternativa: lembrete por e-mail |
| R-03 | Pacientes continuam usando o WhatsApp | Recepção marca em nome do paciente (RF-06) durante a transição |

## 14. Critérios de sucesso
| Critério | Medida | Quando |
|---|---|---|
| Marcações feitas sem a recepção | ≥ 50% do total | 60 dias após o lançamento |
| Faltas sem aviso | Queda de 30% em relação à média atual (a medir antes do lançamento) | 90 dias |

## 15. Pendências e decisões em aberto
| Id | Item | Estado | O que falta | Bloqueia |
|---|---|---|---|---|
| Q-01 | Orçamento mensal | [P] | Renato informar | Gate 4 |
| Q-02 | RN-02, limite de 3 sessões | [H] | Marina confirmar | F2 |
| Q-03 | INT-01, canal do código | [A] | Custos, no Gate 4 | F0 |
| Q-04 | RF-12 / INT-02, lembrete | [P] | Verificação técnica e de custo | F3 |
| Q-05 | RNF-01, tempo de carga | [H] | Marina confirmar | F1 |

Nenhuma pendência afeta comportamento da fase 0 além de Q-03, que é decisão do Gate 4 e precisa estar fechada antes do Gate 6.

## 16. Histórico de versões
| Versão | Data | Mudança | Gates reabertos | Aprovado por |
|---|---|---|---|---|
| 1.0 | 2026-12-07 | Primeira versão aprovada | — | Marina, Renato |

---

## O que observar neste exemplo

- A regra RN-02 foi sugerida pelo agente e está como `[H]`, com a origem declarada. O critério CA3 do RF-03 depende dela, então a história correspondente não pode ser implementada antes de Q-02 ser resolvida.
- O lembrete por WhatsApp entrou como `[P]`, não como requisito confirmado: depende de verificação que só acontece na arquitetura.
- "Fora do escopo" tem motivo e gatilho de reavaliação.
- O PRD foi aprovado com pendências porque cada uma tem dono e fase que bloqueia.
