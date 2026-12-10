# Planejamento do desenvolvimento

Transforma PRD e arquitetura aprovados em um plano que um agente executa história por história. Produz `docs/plano.md` (modelo em `assets/templates/plano.md`; exemplo em `exemplos/plano-exemplo.md`).

## Estrutura

```
Fase (F0, F1...)        entrega algo que o usuário consegue testar; termina em validação humana
  Épico                 agrupa histórias de uma funcionalidade ou módulo
    História (H01...)   um comportamento de ponta a ponta, com critérios de aceite e testes
      Tarefas           passos técnicos, na ordem
```

Os números de história são globais e não são reaproveitados. Histórias de correção recebem o sufixo `-fix` (`H12-fix1`).

## Como montar as fases

1. **Fase 0 é fundação.** Conferência do ambiente de desenvolvimento, criação do projeto, pipeline, ambiente em que o usuário testa (publicado ou local, conforme combinado no Gate 6), banco conectado, Tailwind configurado com os tokens de `docs/design.md`, as molduras das telas, um comando que sobe todos os processos, e login funcionando de ponta a ponta. Ela prova, antes de qualquer funcionalidade, que todas as peças do framework se falam, e é onde uma surpresa com o Laravel Rust aparece mais barato.
2. **Fatias verticais.** Cada história entrega um comportamento completo: banco, regra, handler, página e testes. Não planeje "todos os handlers" seguidos de "todas as telas": o usuário só consegue validar o que vê funcionando.
3. **Risco primeiro.** O que depende de recurso "Documentado com ressalva" na matriz de capacidades, de integração externa ou de regra complexa entra nas primeiras fases. Descobrir tarde que o ponto mais difícil não funciona custa o projeto.
4. **Valor cedo.** Entre histórias de risco parecido, a que mais importa para o usuário vem antes.
5. **Tamanho.** Uma fase tem o tamanho que o usuário consegue testar em uma sessão (em geral 4 a 10 histórias). Fase grande demais acumula erro antes da validação.

## Ordem das tarefas dentro de uma história

1. Atualizar `docs/rotas-e-paginas.md` com as rotas, páginas e props da história.
2. Banco: migration (e seeder, se precisar de dados para testar).
3. Regra de negócio em serviço, com testes de unidade.
4. Handler: validação de entrada, autorização, chamada ao serviço, props da página.
5. Testes de integração da rota: sucesso (com a página e as props), entrada inválida, sem permissão, regra violada.
6. Página React e componentes, com os tipos das props.
7. Verificação do frontend e, se definido no Gate 4, teste ponta a ponta do fluxo.

Histórias sem tela (job, integração, tarefa agendada) pulam os passos de página.

## Formato de uma história

```
### H17 Cancelar sessão
Requisitos: RF-07, RN-03
Depende de: H14 (marcar sessão)
Como paciente, quero cancelar uma sessão futura para liberar o horário.

Critérios de aceite:
  CA1. (RF-07 CA1) cancelamento a mais de 24h libera o horário; a página
       "minhas sessões" volta sem a sessão e com a mensagem de confirmação.
  CA2. (RF-07 CA2) cancelamento a menos de 24h é recusado; a página mostra
       o telefone da clínica.
  CA3. (RF-07 CA3) cancelamento pela recepção registra autor e motivo.
  CA4. paciente não consegue cancelar sessão de outro paciente.

Tarefas:
  1. Rotas e páginas: ação de cancelar; prop "pode_cancelar" na lista de sessões.
  2. Migration: campos de cancelamento (quando, quem, motivo).
  3. Regra de antecedência (RN-03) no serviço, com teste de unidade.
  4. Handler da ação: validação, autorização, retorno com mensagem.
  5. Testes de integração para CA1 a CA4.
  6. Página: botão de cancelar com confirmação; estados de envio e de erro.
  7. Verificação do frontend; teste ponta a ponta de CA1.

Testes automáticos: unidade (RN-03), integração (CA1–CA4), ponta a ponta (CA1).
Feito quando: todos os testes passam, verificação do frontend sem erro,
  pipeline verde, commit "H17: cancelar sessão".
```

Uma tarefa está no tamanho certo quando um agente consegue executá-la lendo a história, o trecho do PRD citado e `docs/rotas-e-paginas.md`, sem precisar decidir nada sobre o produto. Se a tarefa pede uma decisão de produto, falta requisito: volte ao PRD.

As tarefas dizem o que fazer. Como fazer com o framework (atributos, macros, comandos) vem das convenções confirmadas em `docs/arquitetura.md`; não escreva no plano nomes de API que não estejam lá.

## O que cada fase declara

- Objetivo, em uma frase que o usuário entende.
- Histórias, na ordem.
- **O que o usuário verá funcionando** ao final.
- **O que os testes automáticos não cobrem** nesta fase e precisa de validação humana ou em ambiente real (integração com serviço externo de verdade, comportamento em celular, envio real de mensagem, desempenho com dados reais). No fluxo de origem, os dois defeitos sérios estavam exatamente no que o ambiente de teste não reproduzia.
- Riscos da fase e o que fazer se ocorrerem.
- Critério de conclusão.

## Trilhas além das funcionalidades

O plano trata explicitamente de:

- **Integrações externas:** contas, credenciais e ambientes de teste que o usuário precisa providenciar, com antecedência. O provedor falso entra antes da integração real; a homologação que depende de cliente real (nota fiscal, por exemplo) espera o cliente piloto (`integracoes.md`).
- **Testes:** dados de teste, ambiente, o que é automatizado.
- **Infraestrutura e deploy:** ambientes, domínio, banco, backup, monitoramento.
- **Dados iniciais e migração** de sistema anterior, se houver.
- **Atualização do framework:** história própria sempre que a versão subir, com regressão completa.
- **API JSON para consumidores externos**, se o Gate 4 aprovou uma.
- **Dados de demonstração:** comando que gera meses de dados realistas e os apaga depois, para testar relatórios e mostrar o sistema.
- **Polimento:** uma fase, antes de declarar a versão pronta, para os atritos achados usando o sistema como cada perfil e na pesquisa de concorrentes.
- **Itens de `produto-profissional.md`:** cada um vira história ou fica registrado como "Não se aplica".

## Definição de feito

**História:** critérios de aceite com teste automático; `cargo test` passando por inteiro; verificação e compilação do frontend sem erro; pipeline verde; revisão de `engenharia.md` feita; `docs/rotas-e-paginas.md` e `docs/status.md` atualizados; painel regenerado; um commit `HXX: descrição`.

**Fase:** todas as histórias feitas; regressão completa; fluxos principais da fase testados de ponta a ponta; versão disponível onde o usuário testa; roteiro de teste humano escrito; usuário validou e respondeu "fase X ok".

## Conferência antes do Gate 5

- Todo RF `[C]` da primeira versão está em ao menos uma história (confira pela tabela de rastreabilidade).
- Toda história aponta para ao menos um requisito, ou é de fundação e está marcada assim.
- Nenhuma história depende de item `[H]`, `[P]` ou `[A]`.
- Nenhuma história depende de recurso "Anunciado", "Não confirmado" ou "Não verificado" na matriz de capacidades.
- Não há dependência circular.
- A fase 0 existe e termina com a aplicação acessível ao usuário e o login funcionando.
