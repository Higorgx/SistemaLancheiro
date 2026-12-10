# Execução

Começa depois do Gate 6. É o ciclo do fluxo de origem.

## O ciclo

```
para cada fase do plano:
    para cada história, na ordem:
        ler a história, os requisitos citados e docs/rotas-e-paginas.md
        planejar em poucas linhas antes de escrever
        escrever os testes dos critérios de aceite
        implementar até os testes passarem
        rodar a suíte rápida (testes da história, formatação, tipos do frontend)
        revisar (engenharia.md), commit "HXX: descrição"
        atualizar status.md e o painel
    fechamento da fase (seção abaixo): suíte completa, revisão independente,
        correções, relatório docs/relatorios/fase-N.md, tag fase-N
    disponibilizar a versão onde o usuário testa (ambiente publicado ou local)
    avisar o usuário e PARAR
    usuário testa:
        "fase X ok"  → registrar o gate de fase, seguir
        problema     → história de correção, repetir a entrega
```

Dentro da fase, trabalhe com autonomia. No fim da fase, pare sempre: o que você construiu só vira base para o resto depois de um humano ter visto funcionar.

## Modo autônomo

O usuário pode pedir que o agente siga sem parar a cada fase ("vai fazendo, eu vejo depois"). É uma escolha dele, registrada no Gate 6 com data. No piloto, o modo autônomo entregou 14 fases em dois dias, mas a validação humana nunca aconteceu: no fim, o teste manual e 63 decisões em aberto esperavam o usuário. Por isso o modo autônomo tem freios que não se negociam:

- **O fechamento de fase não é pulado.** A fase N+1 só começa com a revisão, o relatório e a tag da fase N. No piloto, três fases fechadas juntas no fim concentraram os defeitos mais graves (dinheiro e uma fila que nunca rodava).
- **Decisão de produto não para o trabalho, mas não some.** O que pediria "pare e pergunte" vira decisão `[A]` com alternativas em `docs/decisoes-para-aprovar.md`, marcada quando toca dinheiro, permissão, dado pessoal ou isolamento entre empresas. O agente segue pela opção mais conservadora e reversível.
- **Checkpoint humano a cada duas fases:** uma mensagem curta com o teste guiado de no máximo 10 minutos das duas fases e as `[A]` marcadas. Se o usuário não responder, o agente continua, mas a terceira fase sem resposta não começa: ele avisa e trabalha só em correções e pendências.
- **O que só o usuário pode fazer** (criar conta, comprar aparelho, testar impressora física) vai para `docs/pendencias-do-usuario.md` com prioridade, passo a passo e o que cada item trava. O agente segue no que não depende dela.

## Antes de escrever código em uma história

- Confirme que nenhuma dependência está pendente e que nenhum requisito citado está em `[H]`, `[P]` ou `[A]`.
- Confirme que os recursos do framework de que vai precisar estão liberados na matriz de capacidades (`laravel-rust.md`).
- Se a história cria ou altera rotas, páginas ou props, atualize `docs/rotas-e-paginas.md` primeiro e mude handler e página na mesma história.

## Decisões durante a execução

| Situação | O que fazer |
|---|---|
| Decisão técnica não prevista, sem efeito visível para o usuário | Escolha a opção mais simples que atende aos requisitos; registre em `docs/decisoes.md` com o motivo |
| Decisão que muda comportamento visível, regra de negócio, dado guardado ou custo | Pare e pergunte. Isso é decisão de produto. No modo autônomo, registre em `decisoes-para-aprovar.md` e siga pela opção reversível |
| Pedido novo do usuário no meio da execução | Classifique (requisito novo, polimento, pesquisa), siga o controle de mudança de `gates.md`, crie a história com o requisito e cite o pedido no relatório da fase. No piloto, 22% das histórias chegaram assim |
| Requisito ambíguo ou contraditório | Pare e pergunte, citando o trecho. Não escolha uma leitura |
| O requisito, como escrito, não é viável | Pare, explique, proponha alternativas; segue pelo controle de mudança |
| Ação difícil de desfazer (apagar dados, migration destrutiva, alteração em produção, gasto) | Prepare, descreva e peça confirmação antes |

Enquanto espera uma resposta, avance em histórias que não dependem dela.

## Quando algo não funciona

- Leia a mensagem de erro inteira e a documentação do ponto que falhou antes de tentar de novo.
- **Se o mesmo erro se repetir três vezes, mude de estratégia.** Volte ao último estado que funcionava, reduza o problema ao menor caso que falha, releia a documentação. Na quarta tentativa do mesmo caminho você está gastando recursos sem aprender nada.
- Antes de mudança grande ou arriscada, crie uma tag no Git para ter para onde voltar.
- Registre em `docs/erros.md` todo problema que custou mais de uma tentativa: sintoma, causa, correção. O próximo agente vai encontrar o mesmo problema.
- Não faça o teste passar enfraquecendo o teste. Se o teste está errado, corrija-o e explique no commit.
- Antes de depurar o código, confira se fila, agendador, websocket e serviços auxiliares estão rodando com o código atual. Processo parado parece defeito do produto ("mandei mensagem e não respondeu").
- Valor fixo deixado como atalho (contador, painel, estado) entra em `docs/status.md` como pendência no mesmo commit. Se chegar ao usuário, vira relato de defeito.

## Fechamento de fase

1. **Suíte completa** (Rust, frontend, navegador) com o tempo de cada etapa. Tempo acima da meta da definição de feito, ou 30% acima da fase anterior, vira item de correção.
2. **Revisão independente.** Um subagente que não escreveu o código revisa o diff da fase (`git diff fase-(N-1)..HEAD`) e responde, com arquivo e linha:
   - Algum critério de aceite não tem teste, ou está feito pela metade?
   - Algum teste passaria pelo motivo errado (com erro 500, com lista vazia, conferindo o que o banco já garante)? Os padrões estão em `engenharia.md`.
   - Alguma função, job, fila ou agendamento novo não tem chamador real em produção? No piloto, a fila de WhatsApp nunca foi agendada e os testes passavam.
   - Alguma tabela ou consulta escapa do isolamento entre empresas?
   - `status.md`, `plano.md` e as decisões batem com o código e com o `git log`?
   - As telas novas seguem `docs/design.md` e passam na revisão de interface, nos dois temas, no computador e no celular? A revisão lista os achados; seção vazia reprova o fechamento. No piloto, essa revisão parou depois da fase 1 e 20 problemas de tela só apareceram no fim.
3. **Atalhos deliberados.** Liste todo atalho marcado no código (valor fixo, limite ingênuo, provedor falso) com a fase em que sai. Atalho sem fase vira história.
4. **Uso real.** Use o que a fase fez como cada perfil, com dados de demonstração, e confira a lista de `produto-profissional.md` que se aplica (listas com busca, ligações entre telas, nada fixo na tela, rotas públicas).
5. **Correções** dos achados, cada uma com teste, e só então o relatório `docs/relatorios/fase-N.md` (modelo em `assets/templates/relatorio-fase.md`) e a tag `fase-N`.

O relatório traz o roteiro de teste para o usuário: passos numerados, cada um com o resultado esperado e o requisito que valida, incluindo o que os testes automáticos não cobrem.

## Entrega de fase

Depois envie a mensagem de entrega, neste formato:

```
Terminei a fase X: <nome>. Pode testar.

O que foi feito
- <em linguagem do usuário, sem jargão>

Onde testar
- <endereço do ambiente de teste, usuários de teste>

O que você deve ver
1. <passo> → <resultado esperado>
2. ...

Preste atenção especial em
- <o que os testes automáticos não cobrem>

Problemas conhecidos
- <ou "nenhum">

Decisões que tomei sem consultar
- <resumo e onde estão em decisoes.md, ou "nenhuma">

Quando testar, responda "fase X ok" ou descreva o que encontrou
(o que fez, o que esperava, o que aconteceu; captura de tela ajuda).
```

A seção "decisões que tomei sem consultar" existe para que a autonomia não esconda nada do usuário.

## Quando o usuário relata um problema

1. Reproduza. Se não conseguir, peça o que falta (passos, tela, dados).
2. Crie a história `HXX-fixN` com o sintoma relatado.
3. Escreva um teste que falha por causa do defeito. Se o defeito só aparece no ambiente real e não pode ser reproduzido em teste, registre isso e descreva como foi verificado.
4. Corrija, rode a regressão completa, registre em `docs/erros.md`.
5. Reentregue só o que mudou, com a mesma mensagem de entrega.

Defeito pequeno que o usuário aceita deixar para depois vira história registrada no plano antes de a fase seguinte começar. "Depois eu corrijo" que só existe na conversa se perde.

Se o problema relatado for, na verdade, um pedido novo ou uma mudança de requisito, diga isso e siga o controle de mudança de `gates.md`.

## Estado e retomada

Atualize `docs/status.md` ao concluir cada história e sempre que parar. Ele responde, sem depender de mais nada: fase atual, última história concluída, história em andamento e em que ponto, o que está bloqueado e por quê, o que se espera do usuário, próximos passos. Até 15 linhas: ambiente, mapa do código e usuários de teste vão para o `README.md` ou o `AGENTS.md` do projeto. No piloto, o status cresceu, virou base de conhecimento e ficou defasado ("última história H98" com a H113 feita).

## Tempo e progresso

- Horários vêm do relógio (`date`) ou do `git log`, nunca de estimativa. No piloto, horários escritos de cabeça foram corrigidos depois.
- Progresso é contado em histórias feitas e no ritmo medido da última fase. Não estime horas: o painel do piloto revisou a estimativa sete vezes.

## Suíte de testes

- Desde a fase 0 existem dois comandos (modelos em `assets/scripts/rapido.sh` e `suite.sh`): a **suíte rápida** por história (testes filtrados, formatação, tipos do frontend; no piloto, cerca de 30 s) e a **suíte completa** no fechamento de fase, com o tempo de cada etapa. Sem isso, cada história esperou a suíte inteira e levou 11 minutos em vez de 3.
- A definição de feito registra a meta de tempo da suíte completa. Receitas que funcionaram no piloto (de 523 s para 152 s): dependências compiladas com otimização leve no perfil de desenvolvimento, um único binário de testes de integração, compilar os testes antes de rodar, custo de senha baixo no teste, testes de navegador em paralelo com um banco por processo criado a partir de um banco modelo, animações desligadas nos testes de navegador.
- Teste de navegador cria a própria empresa e os próprios dados; nenhum depende da ordem dos outros.

Ao iniciar ou retomar uma sessão: leia `status.md`, depois `gates.md`, depois a história atual. Não releia o projeto inteiro; leia o que a história pede.

## Commits

- Um commit por história, `HXX: descrição`, contendo Rust, React, migration, testes e documentação daquela história.
- Não misture duas histórias em um commit nem deixe meia história commitada: o histórico é o que permite voltar a um estado que funcionava.

## Economia

- Planeje antes de escrever.
- Leia os trechos de arquivo necessários, não arquivos inteiros por hábito.
- Rode a suíte rápida em cada história; a completa no fechamento de fase.
- Mantenha os documentos de estado curtos e atuais.
- Compilação de Rust é lenta: compile e teste de forma incremental, e não apague o cache de compilação sem motivo.

## Painel de progresso

Mantenha `dashboard/index.html` no repositório: uma página HTML estática, sem dependências externas, que o usuário abre no navegador para ver o andamento sem ler Markdown. No fluxo de origem, era por ela que o autor acompanhava o trabalho.

Conteúdo: no topo, uma barra grande de 0 a 100% com o número de histórias feitas sobre as planejadas (e, se houver fases esperando o usuário, o percentual sem elas), calculada pelo script a partir do `plano.md` e do `git log` (commits `HXX:`), nunca escrita à mão: no piloto, o percentual escrito no título sumiu quando o título mudou; fase atual; lista de fases e histórias com estado (feita, em andamento, por fazer, bloqueada) e os critérios de aceite de cada uma ao expandir; estado dos gates; últimas ações; erros e correções (de `erros.md`); decisões tomadas sem consulta; o que se espera do usuário, em destaque (por exemplo, "Aguardando seu teste da fase 2"). Os pendentes do painel são o que falta no produto: cada item é uma funcionalidade que ainda não existe ou não foi validada, com o que falta e do que depende (história, conta, decisão, aparelho). Arrumação de máquina e de repositório ("liberar memória", "tirar pasta do Git") não entra no painel; fica em `pendencias-do-usuario.md`.

Regras:

- A fonte de verdade são `status.md`, `plano.md`, `gates.md` e `erros.md`. O painel é gerado a partir deles e nunca é editado à mão; se divergir, regenere.
- Regenere ao concluir cada história e ao parar.
- Crie o painel na fase 0. Um script pequeno que lê os Markdown e escreve o HTML evita reescrever a página inteira a cada vez.
- O painel é um arquivo de acompanhamento, não uma tela do produto: não o sirva pela aplicação nem o publique junto com ela.
- Se o usuário disser que não quer o painel, não o mantenha.

## Execução prolongada sem supervisão

Em agentes que suportam sessões longas (por exemplo, Claude Code dentro de `tmux` em um servidor, com um comando de repetição como `/loop`), o ciclo acima funciona sem alteração: o agente trabalha a fase inteira e para na entrega. Esses recursos são conveniência e não fazem parte do método. Em um agente sem eles, o usuário pede "continue" e o agente retoma por `status.md`. O prompt de partida está em `assets/templates/prompt-execucao.md`.
