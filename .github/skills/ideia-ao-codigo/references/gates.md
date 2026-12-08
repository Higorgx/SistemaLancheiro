# Gates de validação

Um gate é um ponto em que o trabalho para até o usuário aprovar. Existe porque corrigir um mal-entendido em um documento custa minutos, e corrigi-lo em código custa dias.

## Como um gate funciona

1. Você confere os critérios objetivos do gate e marca cada um como atendido ou não, com evidência (onde está no documento).
2. Se houver critério não atendido, apresente as pendências e ajude a resolvê-las. Não peça aprovação com critério bloqueante em aberto.
3. Apresente ao usuário, na linguagem dele: resumo curto do que será aprovado, o que ficou em aberto e a consequência de cada item em aberto. No Gate 4, quem aprova muitas vezes não é técnico: traduza cada decisão em custo, risco e limitação ("o framework do servidor ainda está em beta; isso significa que uma atualização pode exigir retrabalho"), e não em nomes de tecnologia.
4. Pergunte de forma direta: "Aprova o Gate N?".
5. Registre em `docs/gates.md`: data, resultado, quem aprovou, ressalvas, versão dos documentos.

Quem aprova é a pessoa identificada na descoberta como responsável pelas decisões. Aprovação é uma afirmação explícita dela sobre o gate. Silêncio, elogio ou resposta sobre outro assunto não contam. Se o usuário não estiver disponível, prepare tudo o que for possível sem atravessar o gate e pare.

**Projetos pequenos.** Para um sistema de poucas telas, etapas vizinhas podem ser apresentadas e aprovadas na mesma conversa (por exemplo, descoberta com requisitos, ou arquitetura com planejamento). Os critérios de cada gate continuam sendo conferidos e registrados um a um; o que se economiza é a ida e volta, não a verificação.

Aprovação com ressalva é permitida quando a ressalva não afeta a etapa seguinte; a ressalva é registrada com o gate em que precisa estar resolvida.

## Gate 1 — Descoberta

A ideia foi compreendida e validada?

- [ ] O problema, quem o enfrenta e como é resolvido hoje estão registrados.
- [ ] Os perfis de usuário estão identificados.
- [ ] As funcionalidades estão listadas e separadas em primeira versão e depois.
- [ ] Todas as áreas do mapa de cobertura têm conteúdo ou estão marcadas `[P]` com responsável.
- [ ] Não há contradição não resolvida em `descoberta.md`.
- [ ] O usuário leu o resumo em linguagem simples e confirmou que é a ideia dele.
- [ ] As hipóteses `[H]` foram apresentadas uma a uma.

## Gate 2 — Requisitos

Requisitos, funcionalidades e regras foram estruturados e aprovados?

- [ ] Cada funcionalidade da primeira versão tem ao menos um RF com objetivo, comportamento, regras e critérios de aceite.
- [ ] Todos os RF passam no teste de qualidade de `requisitos.md` (nenhum termo vago).
- [ ] A matriz de perfis e permissões está completa.
- [ ] As regras de negócio estão numeradas e não se contradizem.
- [ ] Os requisitos não funcionais relevantes têm número e forma de medir.
- [ ] Fluxos principais, alternativos e de erro estão descritos para os casos de uso centrais.
- [ ] Itens da primeira versão ainda em `[H]`, `[P]` ou `[A]` estão listados, cada um com dono e com o gate ou a fase até onde precisa estar resolvido. As hipóteses de regra de negócio foram apresentadas ao usuário uma a uma.
- [ ] A tabela de rastreabilidade liga cada RF à sua origem.

## Gate 3 — PRD

O PRD está completo, consistente e aprovado?

- [ ] Todas as seções do modelo estão preenchidas ou marcadas "Não se aplica" com motivo.
- [ ] A conferência de consistência de `prd.md` não encontrou divergência.
- [ ] O escopo negativo está escrito, com motivos.
- [ ] Os critérios de sucesso são mensuráveis.
- [ ] Cada restrição declara como é verificada.
- [ ] As pendências restantes estão listadas, cada uma com dono e com a fase ou gate que bloqueia. Nenhuma afeta a primeira fase de desenvolvimento, exceto decisões técnicas `[A]` que pertencem ao Gate 4 e serão fechadas nele.
- [ ] O usuário leu a explicação em linguagem simples e confirmou.
- [ ] O PRD está na versão 1.0.

## Gate 4 — Arquitetura

Arquitetura, tecnologias e banco foram definidos e aprovados?

- [ ] A documentação oficial do Laravel Rust foi consultada; versão e data registradas.
- [ ] Antes do fechamento, um projeto Laravel Rust descartável foi criado em pasta temporária com `laravel new`; `Cargo.toml`, `Cargo.lock`, `package.json` e estrutura gerada foram registrados.
- [ ] Recursos críticos da arquitetura foram provados no projeto descartável e no banco, não apenas inferidos pela documentação.
- [ ] Se RLS por tenant for adotada, a prova mostrou models, query builder e SQL direto funcionando com `set_config('app.current_tenant_id', $1, true)` dentro de transação.
- [ ] A matriz de capacidades cobre todos os recursos de que os requisitos dependem; nenhum está como "Não verificado" sem decisão `[D]` explícita.
- [ ] Todo requisito que dependia de recurso não confirmado, anunciado ou documentado com ressalva tem decisão `[D]` do usuário.
- [ ] O usuário foi informado de que o Laravel Rust está em beta e aceitou o risco; a versão está fixada no projeto real planejado.
- [ ] O projeto segue o caminho padrão do framework: um repositório, Inertia com React, TypeScript, Vite e Tailwind CSS, sem troca das peças que o projeto gerado traz.
- [ ] `docs/design.md` existe e segue a skill `frontend-design`.
- [ ] Tokens de cor, tipografia e espacamento ficam em um unico lugar e sao reutilizados pelas telas.
- [ ] `docs/design.md` contém a estrutura do aplicativo, os dois temas (claro e escuro) e a seção de movimento, conforme `references/interface.md`; os tokens de cor, tema e movimento ficam em um único arquivo.
- [ ] O banco foi escolhido com os critérios de `arquitetura.md` respondidos e os requisitos de integridade verificados.
- [ ] Autenticação, autorização, troca de loja e o comportamento de P-05 em várias lojas estão definidos com base na documentação.
- [ ] A lista `multi-loja.md` passou por completo: tenant em cada entidade, chave composta ou equivalente, RLS, jobs, webhooks, broadcast, admin cross-loja e teste de cruzamento.
- [ ] Offline não contradiz Inertia. Se houver cliente offline, o navegador mantém apenas estado local permitido e as regras autoritativas continuam no Rust; caso contrário, RF-23 foi reduzido ou adiado explicitamente.
- [ ] Consumidores externos, como agente de impressão e sincronização, têm autenticação de dispositivo, rotas próprias e decisão de hospedagem do código.
- [ ] `docs/rotas-e-paginas.md` cobre a fase 0 e a fase 1, com props nomeadas e tipadas.
- [ ] Rotas públicas recebem identificador seguro da loja; não são inferidas por enumeração de login ou ID sequencial.
- [ ] Webhooks não dependem de CSRF e usam autenticação própria, segredo por loja e idempotência externa.
- [ ] Canais de tempo real têm canal, autorização por loja e teste negativo com duas lojas.
- [ ] Se existe API JSON, há consumidor externo identificado que a justifica.
- [ ] Cada decisão registra alternativas, motivo, aprovador e data.
- [ ] Cada elemento de arquitetura aponta para o requisito que o justifica.
- [ ] Custos de infraestrutura estimados cabem na restrição de orçamento do PRD.

## Gate 5 — Planejamento

O desenvolvimento foi dividido em tarefas claras, priorizadas e com critérios de conclusão?

- [ ] A conferência de `planejamento.md` passou por inteiro.
- [ ] Cada história tem requisitos, dependências, critérios de aceite, tarefas, testes e definição de feito.
- [ ] Cada fase declara o que o usuário verá e o que os testes automáticos não cobrem.
- [ ] O que o usuário precisa providenciar (contas, credenciais, acessos, domínios) está listado com a fase em que será necessário.
- [ ] O usuário viu a ordem das fases e concorda com as prioridades.
- [ ] A primeira história de implementação é a estrutura do aplicativo com os dois temas, antes de qualquer tela de funcionalidade.

## Gate 6 — Autorização

O usuário autorizou o início do desenvolvimento?

- [ ] Os Gates 1 a 5 estão aprovados e registrados, sem ressalva vencida.
- [ ] Os itens que o usuário precisava providenciar para a fase 0 estão disponíveis.
- [ ] O modo de execução está combinado: quem executa, com que autonomia, como o usuário será avisado ao fim de cada fase, como relatar problemas.
- [ ] Está combinado onde o usuário testa cada fase: ambiente de teste publicado ou execução local.
- [ ] O ambiente de desenvolvimento tem o que a documentação do framework exige (Rust na versão mínima, Node, a ferramenta de linha de comando do framework, o banco escolhido).
- [ ] O usuário disse explicitamente que o desenvolvimento pode começar.

## Gates de fase (durante a execução)

Ao fim de cada fase, o critério é a definição de feito de fase em `planejamento.md`. A aprovação é a resposta "fase X ok" do usuário depois de testar. Ver `execucao.md`.

Checklist minimo de cada fase:

- [ ] Telas criadas ou alteradas foram revisadas com `web-design-guidelines`.
- [ ] `dashboard/index.html` foi atualizado mantendo a mesma identidade visual definida em `docs/design.md`.
- [ ] Tela nova usa a estrutura do aplicativo, funciona nos dois temas, segue a seção de movimento e foi revisada com a `web-design-guidelines`.
- [ ] Capturas de tela nos dois temas, em computador e celular, salvas no relatório da fase.

## Controle de mudança

Mudanças vão acontecer. O que não pode acontecer é mudança sem registro, porque então o PRD deixa de ser verdade e ninguém percebe.

Quando o usuário pedir algo que altera item aprovado, ou a execução revelar que um requisito não se sustenta:

1. Descreva a mudança e o que ela afeta: requisitos, rotas e páginas, arquitetura, histórias feitas e por fazer.
2. Classifique:
   - **Esclarecimento** (não muda comportamento aprovado): atualize o documento e registre no histórico.
   - **Mudança de escopo** (acrescenta, remove ou altera comportamento): suba a versão do PRD, atualize requisitos e plano, e reabra o gate mais antigo afetado e os seguintes, só para a parte afetada.
   - **Mudança de arquitetura:** reabra o Gate 4 para a parte afetada.
3. Peça aprovação da mudança antes de implementá-la.
4. Registre em `docs/gates.md` e no histórico do PRD.

Item cancelado continua no PRD, riscado, com motivo e data. Pedido novo feito no meio de uma fase entra, por padrão, em fase posterior; antecipar é decisão do usuário, sabendo o que será adiado.

## Formato do registro

```
## Gate 3 — PRD
Data: AAAA-MM-DD
Resultado: aprovado com ressalva
Aprovado por: <nome>
Documentos: prd.md v1.0, requisitos.md (commit abc123)
Ressalvas: Q-04 (política de reembolso) precisa estar resolvida até o Gate 5.
Critérios não atendidos: nenhum bloqueante.
```
