# Exemplo de plano (resumido)

Continuação do caso Agenda Fisio. Mostra a visão de fases e duas histórias por extenso.

**Atenção:** este exemplo foi escrito sem a matriz de capacidades preenchida (ver `simulacao.md`). As tarefas descrevem o que fazer, sem citar APIs do framework; em um plano real, elas são escritas depois do Gate 4, com as convenções confirmadas na documentação.

---

# Plano de desenvolvimento — Agenda Fisio

Referente ao PRD v1.0.

## Visão das fases
| Fase | Objetivo | Histórias | O que o usuário verá |
|---|---|---|---|
| F0 | Fundação e identificação do paciente | H01–H05 | Abre o site no celular, informa o telefone, recebe o código e entra |
| F1 | Agenda administrativa | H06–H11 | A administração cadastra profissionais, locais e horários; a recepção vê a agenda |
| F2 | Marcação pelo paciente | H12–H18 | O paciente marca, vê, remarca e cancela; a recepção vê tudo refletido |
| F3 | Lembretes e ajustes | H19–H22 | Lembrete na véspera (se Q-04 for viável); ajustes do uso real |

Por que essa ordem: F0 contém os dois maiores riscos técnicos (primeiro uso real de um framework em beta, do banco ao navegador, e o serviço de mensagens). Se algum deles não funcionar, é melhor saber antes de construir a agenda.

## O que o usuário precisa providenciar
| Item | Para qual fase |
|---|---|
| Conta no serviço de mensagens escolhido no Gate 4 | F0 |
| Domínio do site | F0 |
| Lista de profissionais, locais e horários de atendimento | F1 |
| Dois celulares de modelos diferentes para teste | F0 em diante |

## Fase F0 — Fundação e identificação

Objetivo: provar que o projeto funciona de ponta a ponta, do banco à tela do celular, com deploy e identificação reais.

O que o usuário verá: o site abre no celular; ao informar o telefone, chega um código; com o código, aparece "Olá, <nome>".

O que os testes automáticos não cobrem: entrega real da mensagem pela operadora; comportamento em celulares reais; tempo de chegada do código.

Riscos e resposta: se algum recurso necessário (sessão, validação, envio em segundo plano) não se comportar como a documentação descreve, registrar em `docs/erros.md`, parar e levar ao usuário as opções de `references/laravel-rust.md`, seção 5.

### Épico: Fundação
- H01 Criar o projeto com React, banco conectado, pipeline e deploy no ambiente de teste, com uma página inicial
- H02 Layout base, Tailwind com as cores da clínica, páginas de erro
- H03 Painel de progresso (`dashboard/index.html`) gerado a partir dos documentos

### Épico: Identificação do paciente

#### H04 Entrar com telefone e código
Requisitos: RF-01, RNF-02
Depende de: H01, H02; decisão de Q-03 (canal de envio)
Como paciente, quero provar que o telefone é meu sem criar senha.

Critérios de aceite:
- CA1. Telefone em formato inválido volta para a página com erro no campo.
- CA2. Telefone válido gera um código de 6 dígitos com validade de 10 minutos, aciona o envio e mostra o campo de código.
- CA3. Código correto e válido inicia a sessão e leva à página inicial com o nome do paciente.
- CA4. Código incorreto ou vencido volta com erro, sem revelar qual dos dois.
- CA5. Mais de 5 pedidos por telefone em 1 hora são recusados com mensagem clara.
- CA6. O código não aparece em logs nem nas props de nenhuma página.
- CA7. Utilizável em tela de 360 px, com teclado numérico nos dois campos.

Tarefas:
1. Rotas e páginas: página de identificação, ação de pedir código, ação de validar código, página inicial autenticada.
2. Migration para pedidos de código (guardar o código protegido, nunca em texto puro).
3. Interface própria para o serviço de mensagens, com implementação real e implementação falsa para testes.
4. Regra de geração, validade e limite de tentativas no serviço, com testes de unidade.
5. Handlers com validação de entrada; início de sessão pelo mecanismo aprovado no Gate 4.
6. Testes de integração para CA1 a CA6, usando a implementação falsa de mensagens e conferindo página e props.
7. Página de identificação com os estados: inicial, enviando, código, erro; reenvio liberado após 60 segundos.
8. Proteção das rotas autenticadas.
9. Verificação do frontend; teste ponta a ponta de CA3.

Testes automáticos: unidade (regra), integração (CA1–CA6), ponta a ponta (CA3). CA7 entra no roteiro de teste humano.
Feito quando: todos os testes passam, verificação do frontend sem erro, pipeline verde, commit "H04: entrar com telefone e código".

#### H05 Envio real do código e entrega da fase
Requisitos: RF-01, INT-01
Depende de: H04; conta no serviço de mensagens
Como paciente, quero receber o código de verdade no meu celular.

Critérios de aceite:
- CA1. Com as credenciais do ambiente de teste, o código chega ao telefone informado.
- CA2. Falha do serviço de mensagens mostra "não conseguimos enviar agora, tente em instantes" e é registrada em log, sem o código.
- CA3. As credenciais do serviço vêm de variáveis de ambiente e não estão no repositório.

Tarefas:
1. Implementação real da interface de mensagens.
2. Teste de integração de CA2 com falha simulada do serviço.
3. Deploy; verificação manual de CA1, registrada no roteiro.
4. Fechar a fase: revisão independente e `docs/relatorios/fase-0.md` com o roteiro de teste.

Feito quando: testes passam, CA1 verificado manualmente no ambiente de teste, commit "H05: envio real do código".

## Cobertura (trecho)
| Requisito | Histórias |
|---|---|
| RF-01 | H04, H05 |
| RF-03 | H13 |
| RF-07 | H17 |
| RF-12 | H19 (bloqueada por Q-04) |

---

## O que observar neste exemplo

- A fase 0 não é só "criar o projeto": inclui um fluxo real e os riscos mais altos.
- Cada história é uma fatia completa, do banco à página, em um commit.
- O que não dá para automatizar (entrega real da mensagem, uso em celular) está declarado e vai para o roteiro de teste humano.
- As tarefas não citam nenhuma API do framework, porque a matriz de capacidades não foi verificada neste exemplo.
- H19 aparece na cobertura já marcada como bloqueada por uma pendência.
