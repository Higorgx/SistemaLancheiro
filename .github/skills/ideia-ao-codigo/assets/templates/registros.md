# Modelos dos registros vivos

Seis arquivos pequenos. Copie cada bloco para o arquivo indicado. O relatório de cada fase tem modelo próprio em `relatorio-fase.md`.

---

## docs/status.md

```markdown
# Status — <nome do projeto>
Atualizado em: AAAA-MM-DD HH:MM

Etapa atual: <descoberta | requisitos | PRD | arquitetura | planejamento | execução: fase X>
Último gate aprovado: <n> em AAAA-MM-DD
Última história concluída:
Em andamento: <história e em que ponto parou>
Bloqueios: <o quê e por quê>
Aguardando do usuário:
Próximos passos:
  1.
Versões: PRD v · framework v
```

Até 15 linhas. Ambiente, mapa do código e usuários de teste ficam no `README.md` ou no `AGENTS.md` do projeto.

---

## docs/gates.md

```markdown
# Registro de gates — <nome do projeto>

## Gate N — <nome>
Data:
Resultado: aprovado | aprovado com ressalva | não aprovado
Aprovado por:
Documentos: <arquivo e versão ou commit>
Critérios não atendidos:
Ressalvas e prazo:

## Mudanças
| Data | Mudança | Tipo | Gates reabertos | PRD de → para | Aprovado por |
|---|---|---|---|---|---|
```

---

## docs/decisoes.md

```markdown
# Decisões

## AAAA-MM-DD — <título> (HXX)
Contexto:
Decisão:
Motivo (por que é a opção mais simples que atende):
Alternativas:
Afeta comportamento visível? não (se sim, não é decisão do agente: perguntar)
```

---

## docs/erros.md

```markdown
# Erros e correções

## AAAA-MM-DD — <título> (HXX ou HXX-fixN)
Sintoma:
Onde apareceu: testes automáticos | validação humana | produção
Causa:
Correção:
Teste que reproduz:
Por que os testes não pegaram antes:
```

---

## docs/pendencias-do-usuario.md

O que só o usuário pode fazer. O agente segue no que não depende destes itens.

```markdown
# Pendências do usuário

## PU-01 — <o que fazer> · prioridade: alta | média | baixa
Trava: <histórias ou fases que esperam isto>
Passo a passo:
  1.
Custo: <grátis, valor, prazo>
Situação: aberta | feita em AAAA-MM-DD
```

---

## docs/decisoes-para-aprovar.md

Decisões de produto tomadas pelo agente sem consulta (modo autônomo ou espera de resposta). Ficam aqui até o usuário aprovar ou trocar; depois viram `[D]` em `decisoes.md`.

```markdown
# Decisões para aprovar

## D-xx — <título> · fase N · marcas: dinheiro | permissão | dado pessoal | isolamento
O que escolhi:
Alternativas:
Como desfazer:
Resposta do usuário: <aprovada | trocar por ... | pendente>
```
