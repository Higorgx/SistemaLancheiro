# Geração do PRD

O PRD é a fonte de verdade do projeto. Depois de aprovado, quando outro documento discordar dele, o PRD vence, e a discordância é um defeito a corrigir.

Use `assets/templates/prd.md`. Há um exemplo preenchido em `exemplos/prd-exemplo.md`.

## Para quem o PRD é escrito

Dois leitores, ao mesmo tempo:

- **O usuário**, que precisa reconhecer nele o que pediu. Por isso as seções iniciais são em linguagem simples.
- **Um agente ou desenvolvedor que não participou da conversa** e vai implementar. Por isso cada funcionalidade tem comportamento, regras e critérios de aceite sem ambiguidade.

Teste: alguém que leia só o PRD consegue implementar sem perguntar "mas e se...?" sobre os casos comuns? Se não, falta alguma coisa.

## Regras de escrita

- **Só entra o que está em `requisitos.md`.** O PRD consolida e ordena; não cria.
- **Os estados continuam visíveis.** Itens `[H]`, `[P]` e `[A]` aparecem no corpo com o marcador e são repetidos na seção "Pendências e decisões em aberto". Um PRD pode ser aprovado com pendências, desde que nenhuma afete o que será construído na primeira fase (critério do Gate 3).
- **Escopo negativo com motivo.** "Fora do escopo" lista o que não será feito e por quê. Isso evita que o agente "ajude" implementando o que ninguém pediu, e evita a mesma discussão duas vezes.
- **Cada restrição declara como é verificada.** Exemplo: "Sem dependências de frontend além das listadas: verificado pela revisão do `package.json` em cada fase". Se não for verificável, escreva "não verificável; depende de disciplina" para que ninguém conte com uma garantia que não existe.
- **Critérios de sucesso mensuráveis.** O que precisa ser verdade, depois do lançamento, para o produto ter valido a pena.
- **Sem detalhes de implementação** além das decisões `[D]`. Estrutura de tabelas, nomes de tipos e rotas pertencem à arquitetura e ao mapa de rotas e páginas.

## Seção 0: instruções ao agente executor

O PRD abre com uma seção curta dirigida a quem vai implementar. Ela vem do fluxo original e é o que permite execução autônoma. O modelo já a contém; ajuste ao projeto, sem remover estas regras:

1. Leia este documento inteiro antes de começar. Ele é a fonte de verdade.
2. Siga a ordem de fases e histórias de `plano.md`.
3. Uma história só está feita quando os critérios de aceite têm teste automático e todos os testes passam.
4. Não implemente itens marcados `[H]`, `[P]` ou `[A]`. Pare e pergunte.
5. Em decisão técnica não prevista, escolha a opção mais simples que atende aos requisitos e registre o motivo em `docs/decisoes.md`. Decisão que altera comportamento visível ao usuário não é técnica: pare e pergunte.
6. Pare ao fim de cada fase e aguarde a validação humana.
7. Mantenha `status.md` atualizado; ao retomar, comece por ele.

## Versão e histórico

O PRD tem número de versão e tabela de alterações. A primeira versão aprovada no Gate 3 é a 1.0. Mudanças posteriores seguem o controle de mudança de `gates.md`.

## Conferência de entendimento

Antes de pedir o Gate 3, escreva para o usuário uma explicação do PRD em linguagem simples, com no máximo uma página: o que será construído, para quem, em quantas partes, o que fica de fora, e o que ele verá funcionando ao fim de cada parte. Peça que ele diga se é isso. Divergência aqui custa uma conversa; divergência descoberta na fase 3 custa a fase 3.

## Conferência de consistência

Confira antes do gate:

- Todo RF de `requisitos.md` com estado `[C]` aparece no PRD, e nenhum RF do PRD está ausente de `requisitos.md`.
- Todo perfil citado em um requisito existe na seção de perfis.
- Toda regra de negócio citada existe e não contradiz outra.
- Nenhum item aparece ao mesmo tempo no escopo e fora dele.
- Os requisitos não funcionais têm número e forma de medição.
- A seção de pendências lista todos os itens não confirmados do corpo.
