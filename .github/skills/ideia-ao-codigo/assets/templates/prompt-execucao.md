# Prompt de partida da execução

Para o usuário colar no agente que vai desenvolver, depois do Gate 6. Funciona em qualquer agente que leia arquivos e execute comandos. Abra o agente na pasta do projeto.

```
Os documentos do projeto estão na pasta docs deste repositório.

Leia docs/status.md, depois docs/prd.md (comece pela seção 0), docs/arquitetura.md,
docs/laravel-rust-capacidades.md, docs/rotas-e-paginas.md e docs/plano.md.

Execute o plano a partir de onde o status indica, seguindo a ordem das histórias.
Trabalhe sozinho dentro da fase e só me chame quando terminar a fase ou quando
precisar de uma decisão que não é técnica. Uma história só está feita com os
testes passando. Faça um commit por história ("HXX: descrição"). Mantenha
status.md, decisoes.md, erros.md e o painel em dashboard/index.html atualizados.

Ao terminar a fase: faça o fechamento de execucao.md (suíte completa, revisão
independente, correções, docs/relatorios/fase-N.md com o roteiro de teste, tag),
deixe a versão disponível onde eu testo e me envie a mensagem de entrega dizendo
o que foi feito, o que devo ver, problemas conhecidos e as decisões que você tomou
sem me consultar. Depois pare e espere eu responder "fase X ok".
```

## Para seguir em modo autônomo

```
Modo autônomo a partir da fase X: não pare no fim de cada fase. Siga os freios
de execucao.md: feche cada fase antes da próxima, decisões de produto em
docs/decisoes-para-aprovar.md, o que depende de mim em
docs/pendencias-do-usuario.md, e um checkpoint para mim a cada duas fases.
```

## Para liberar a fase seguinte

```
Fase X ok. Pode fazer commit, push e começar a fase Y. Só pare quando terminar.
```

## Para relatar um problema

```
Na fase X: fiz <passos>, esperava <resultado>, aconteceu <o que viu>.
<captura de tela ou mensagem de erro>
Corrija antes de seguir.
```

## Para retomar depois de uma interrupção

```
Continue o projeto. Leia docs/status.md primeiro.
```

## Execução longa sem supervisão (opcional, Claude Code)

Rode o agente dentro de uma sessão `tmux` em uma máquina que fique ligada, para que o trabalho continue com o terminal fechado. Se a versão do agente tiver um comando de repetição (como `/loop`), use-o com o prompt de partida. Ao atingir o limite de uso, o agente retoma por `status.md`.
