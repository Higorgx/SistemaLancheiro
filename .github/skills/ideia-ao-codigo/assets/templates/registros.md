# Modelos dos registros vivos

Quatro arquivos pequenos. Copie cada bloco para o arquivo indicado.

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
