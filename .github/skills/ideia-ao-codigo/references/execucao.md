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
        rodar todos os testes e a verificação do frontend
        revisar (engenharia.md), commit "HXX: descrição"
        atualizar status.md e o painel
    regressão completa + fluxos principais de ponta a ponta
    disponibilizar a versão onde o usuário testa (ambiente publicado ou local)
    escrever o roteiro de teste da fase
    avisar o usuário e PARAR
    usuário testa:
        "fase X ok"  → registrar o gate de fase, seguir
        problema     → história de correção, repetir a entrega
```

Dentro da fase, trabalhe com autonomia. No fim da fase, pare sempre: o que você construiu só vira base para o resto depois de um humano ter visto funcionar.

## Antes de escrever código em uma história

- Confirme que nenhuma dependência está pendente e que nenhum requisito citado está em `[H]`, `[P]` ou `[A]`.
- Confirme que os recursos do framework de que vai precisar estão liberados na matriz de capacidades (`laravel-rust.md`).
- Se a história cria ou altera rotas, páginas ou props, atualize `docs/rotas-e-paginas.md` primeiro e mude handler e página na mesma história.

## Decisões durante a execução

| Situação | O que fazer |
|---|---|
| Decisão técnica não prevista, sem efeito visível para o usuário | Escolha a opção mais simples que atende aos requisitos; registre em `docs/decisoes.md` com o motivo |
| Decisão que muda comportamento visível, regra de negócio, dado guardado ou custo | Pare e pergunte. Isso é decisão de produto |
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

## Entrega de fase

Antes de entregar, use o que a fase fez como cada perfil, com dados de demonstração, e confira a lista de `produto-profissional.md` que se aplica à fase (listas com busca, ligações entre telas, nada fixo na tela, rotas públicas). Confira as telas novas contra `docs/design.md`, nos dois temas.

Escreva `docs/teste-faseX.md`: passos numerados que o usuário executa, cada um com o resultado esperado e o requisito que valida, incluindo o que os testes automáticos não cobrem.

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

Atualize `docs/status.md` ao concluir cada história e sempre que parar. Ele responde, sem depender de mais nada: fase atual, última história concluída, história em andamento e em que ponto, o que está bloqueado e por quê, o que se espera do usuário, próximos passos.

Ao iniciar ou retomar uma sessão: leia `status.md`, depois `gates.md`, depois a história atual. Não releia o projeto inteiro; leia o que a história pede.

## Commits

- Um commit por história, `HXX: descrição`, contendo Rust, React, migration, testes e documentação daquela história.
- Não misture duas histórias em um commit nem deixe meia história commitada: o histórico é o que permite voltar a um estado que funcionava.

## Economia

- Planeje antes de escrever.
- Leia os trechos de arquivo necessários, não arquivos inteiros por hábito.
- Rode primeiro os testes da história; a suíte completa antes do commit.
- Mantenha os documentos de estado curtos e atuais.
- Compilação de Rust é lenta: compile e teste de forma incremental, e não apague o cache de compilação sem motivo.

## Painel de progresso

Mantenha `dashboard/index.html` no repositório: uma página HTML estática, sem dependências externas, que o usuário abre no navegador para ver o andamento sem ler Markdown. No fluxo de origem, era por ela que o autor acompanhava o trabalho.

Conteúdo: fase atual e percentual de histórias concluídas; lista de fases e histórias com estado (feita, em andamento, por fazer, bloqueada) e os critérios de aceite de cada uma ao expandir; estado dos gates; últimas ações; erros e correções (de `erros.md`); decisões tomadas sem consulta; o que se espera do usuário, em destaque (por exemplo, "Aguardando seu teste da fase 2").

Regras:

- A fonte de verdade são `status.md`, `plano.md`, `gates.md` e `erros.md`. O painel é gerado a partir deles e nunca é editado à mão; se divergir, regenere.
- Regenere ao concluir cada história e ao parar.
- Crie o painel na fase 0. Um script pequeno que lê os Markdown e escreve o HTML evita reescrever a página inteira a cada vez.
- O painel é um arquivo de acompanhamento, não uma tela do produto: não o sirva pela aplicação nem o publique junto com ela.
- Se o usuário disser que não quer o painel, não o mantenha.

## Execução prolongada sem supervisão

Em agentes que suportam sessões longas (por exemplo, Claude Code dentro de `tmux` em um servidor, com um comando de repetição como `/loop`), o ciclo acima funciona sem alteração: o agente trabalha a fase inteira e para na entrega. Esses recursos são conveniência e não fazem parte do método. Em um agente sem eles, o usuário pede "continue" e o agente retoma por `status.md`. O prompt de partida está em `assets/templates/prompt-execucao.md`.
