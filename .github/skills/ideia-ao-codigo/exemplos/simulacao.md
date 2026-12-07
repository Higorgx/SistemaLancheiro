# Relatório da simulação

## O que foi feito, e o que não foi

A Skill foi percorrida do início ao Gate 5 com um caso fictício (Agenda Fisio: agendamento para uma clínica de fisioterapia), com o próprio autor da Skill fazendo o papel do agente e do usuário. Os resultados estão em `entrevista-exemplo.md`, `prd-exemplo.md` e `plano-exemplo.md`.

Limites desta validação, para que ninguém a leia como mais do que é:

- **É uma simulação de mesa.** Quem escreveu as instruções também as seguiu, conhecendo a intenção por trás de cada uma. Isso encontra lacunas de lógica, mas não mostra como um agente sem esse contexto interpreta o texto.
- **Não houve usuário real.** As respostas de "Marina" foram escritas para exercitar as técnicas (resposta vaga, contradição, decisão arriscada).
- **A arquitetura mudou depois da simulação.** O caso foi percorrido com frontend e backend em repositórios separados. Depois disso, o autor decidiu usar o frontend padrão do próprio Laravel Rust (Inertia com React, projeto único). Os arquivos e os exemplos foram reescritos para o novo desenho e relidos, mas o percurso completo não foi refeito.
- **O Gate 4 não pôde ser fechado.** A sessão em que a Skill foi escrita não tinha acesso à web, portanto a documentação do Laravel Rust não foi consultada e a matriz de capacidades ficou toda em "Não verificado". A Skill se comportou como deveria nesse caso (parou e pediu a documentação), mas a etapa de arquitetura não foi exercitada de verdade.
- **A execução (etapa 7) não foi simulada.** Nenhum código foi escrito.

O teste que falta é rodar a Skill em um agente novo, com acesso à documentação, em duas ou três ideias reais, e ler as transcrições.

## Verificações feitas

| Pergunta | Resultado | Evidência |
|---|---|---|
| Conduz entrevista sem virar questionário? | Sim | Perguntas derivam das respostas; uma a três por vez |
| Identifica requisito implícito? | Sim | Pacotes de sessão surgiram do caso concreto da falta |
| Detecta contradição? | Sim | "Um endereço" × "unidade do centro" virou requisito de local |
| Lida com "não sei"? | Sim | Política de cancelamento: três opções com consequência |
| Questiona decisão arriscada? | Sim | Acesso sem verificação → código por mensagem |
| Evita inventar regra? | Sim, com um ajuste | RN-02 foi sugerida pelo agente e ficou `[H]`; ver achado 3 |
| Gera PRD coerente? | Sim | Conferência de consistência passou; pendências com dono |
| Distingue confirmado, decisão, hipótese, pendência? | Sim | Marcadores em todos os itens do PRD |
| Respeita os gates? | Sim | Lembrete por WhatsApp não foi prometido antes do Gate 4 |
| Segue o caminho padrão do framework (projeto único, Inertia + React)? | Sim, por releitura | Histórias em fatias verticais; mapa de rotas e páginas |
| Usa Laravel Rust sem confundir com PHP? | Parcial | Nenhuma API foi presumida; uso real não verificado |
| Prepara plano executável? | Sim | Histórias com critérios, tarefas e testes; fase 0 com os riscos altos |

## Achados e correções

Problemas que apareceram ao percorrer o caso, já corrigidos nos arquivos.

1. **Não estava dito onde os documentos nascem.** A descoberta acontece antes de existir qualquer código. *Correção:* `SKILL.md` manda criar a pasta do projeto e `docs/` no início da descoberta.

2. **Quem aprova os gates?** Marina tinha um sócio que cuida do financeiro; perguntas de orçamento não eram dela. *Correção:* o mapa de cobertura da entrevista pede quem aprova as decisões, e `gates.md` diz que a aprovação vem dessa pessoa.

3. **Regra sugerida pelo agente entrando em critério de aceite.** O limite de três sessões futuras (RN-02) foi proposto pelo agente e acabou no CA3 de um requisito confirmado. *Correção:* a regra já existente ("história não pode depender de item `[H]`") cobre o caso, e o exemplo de PRD mostra a pendência Q-02 bloqueando a fase. Nenhuma mudança de regra; o exemplo passou a ilustrar o risco.

4. **Gate 4 para quem não é técnico.** Marina não tem como julgar a escolha de banco ou de mecanismo de autenticação. *Correção:* `gates.md` orienta a apresentar cada decisão como custo, risco e limitação.

5. **Critério do Gate 3 rígido demais.** "Nenhuma pendência afeta a primeira fase" reprovava o PRD por causa de uma decisão técnica (canal de envio do código) que, por definição, só é tomada no Gate 4. *Correção:* o critério abre exceção para decisões `[A]` do Gate 4.

6. **Conflito entre a stack e o padrão do framework.** A primeira versão da Skill exigia repositórios separados e proibia Inertia. O resumo da documentação mostrou que o Laravel Rust é full-stack com Inertia por padrão e que as rotas de API não têm sessão; manter a separação significaria desviar do caminho principal de um framework em beta. *Correção:* por decisão do autor, a Skill passou a usar o frontend padrão do framework (Inertia com React), em projeto único. Vue chegou a ser considerado; é suportado, mas não é o que o projeto padrão instala, e o autor preferiu o padrão. O contrato de API entre repositórios foi substituído pelo mapa de rotas e páginas, com props tipadas e testadas.

7. **Framework em beta.** A primeira versão dos estados da matriz usava "Estável", que não existe em um framework em beta. *Correção:* estados renomeados ("Documentado", "Documentado com ressalva"), risco de beta com aceite explícito no Gate 4, versão fixada, atualização como história própria.

8. **Tarefas de backend sem base.** Sem a matriz preenchida, qualquer tarefa que citasse API do framework seria invenção. *Correção:* o exemplo de plano descreve o que fazer sem citar APIs e avisa disso no topo; `planejamento.md` já exigia que nenhuma história dependa de recurso "Não verificado".

## Achados da revisão final

Depois da mudança de arquitetura, todos os arquivos foram relidos em busca de contradições e lacunas.

9. **Gate 2 contradizia o exemplo de PRD.** O critério proibia qualquer item não confirmado na primeira versão, e o exemplo aprovado tinha três. *Correção:* o critério passou a exigir dono e prazo para cada item não confirmado.

10. **Seis gates pesam em projeto pequeno.** *Correção:* `gates.md` permite apresentar etapas vizinhas na mesma conversa, mantendo a conferência de cada critério.

11. **Ninguém conferia o ambiente de desenvolvimento.** A execução pressupunha Rust, Node e a ferramenta do framework instalados. *Correção:* critério no Gate 6 e primeira tarefa da fase 0.

12. **Deploy obrigatório a cada fase.** Nem todo usuário tem onde publicar no início. *Correção:* o local de teste (publicado ou local) é combinado no Gate 6.

13. **Agente contornando o framework.** Quem conhece Axum e SQLx tende a usá-los diretamente. *Correção:* regra em `laravel-rust.md`, seção 6.

14. **Painel de progresso era opcional** e podia ser publicado junto com a aplicação. *Correção:* passou a ser padrão, gerado a partir dos documentos, com aviso para não servi-lo pela aplicação.

15. **Regra de negócio na página.** Com backend e frontend no mesmo projeto, fica fácil colocar uma regra só na página. *Correção:* restrição RT-03 nos modelos, regra em `react-frontend.md` e em `arquitetura.md`.

16. **Idioma dos documentos não estava definido.** *Correção:* `SKILL.md` manda escrever os documentos no idioma do usuário.

17. **A regra de consultar a documentação estava espalhada.** Aparecia em vários arquivos com palavras diferentes, e a matriz tinha um estado "Ausente" que afirmava inexistência. *Correção:* "Regra de validação documental" em sete pontos no início de `laravel-rust.md`, repetida em resumo em `SKILL.md` e na seção 0 do PRD; o estado passou a ser "Não confirmado".

## Riscos que continuam abertos

- **A seção 3 de `laravel-rust.md` é de segunda mão.** Veio de um resumo gerado por outro assistente; pode conter erro ou estar desatualizada. A Skill a trata como mapa a confirmar, mas um agente apressado pode tratá-la como referência.
- **Sem geração de tipos das props.** Pela verificação fornecida pelo autor, os tipos TypeScript são escritos à mão. A Skill exige um teste por página para pegar divergência, mas isso depende de disciplina.
- **Autenticação não verificada.** Nenhum dos resumos descreve como ela funciona.
- **Framework em beta.** Qualquer convenção registrada pode mudar antes da versão 1.0.
- **Tamanho.** Um agente pode se perder entre onze arquivos de referência. O `SKILL.md` indica qual ler em cada etapa; só o uso real dirá se isso basta.
- **O novo desenho não foi percorrido de ponta a ponta**, só relido.
