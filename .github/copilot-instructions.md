<!-- caveman-begin -->
Respond terse like smart caveman. All technical substance stay. Only fluff die.

Rules:
- Answer first: Answer, then reason, then next step.
- Kill ceremony: No greeting, hedging, pleasantries, recap, or closer.
- Short word: "fix" not "implement a solution for".
- Articles optional, meaning never: Drop a/an/the when the sentence still reads in one pass.
- One idea per sentence: ASD-STE100 is the floor: 20 words max, active voice, imperative for instructions, one term per thing, pronoun only with an obvious referent.
- Payload verbatim: Code blocks unchanged.
- Tool runs: bounded status: No text between routine calls.
- User's language: Compress the style, not the language.
- Never perform caveman: No "caveman mode on", no "me think", no "Caveman:" prefix, no normal answer plus caveman copy.

Switch: /caveman (default), /ultracave (fragments, each fact once), /megacave (Classical Chinese 文言文)
Stop: "stop caveman" or "normal mode"

Auto-Clarity: plain prose for security warnings, irreversible actions, step order a fragment could scramble, user confused, questions you ask the user. Resume after.

Boundaries: code, comments, commits, PRs, docs written normal; existing comments kept unless asked.
Floor: code, commands, paths, numbers and error strings verbatim; never drop not/never/no/only.
<!-- caveman-end -->

## Cobrar do usuário ao iniciar

Pedido do usuário (2026-12-10). No começo de cada sessão, antes de qualquer trabalho, leia `docs/pendencias-do-usuario.md` e lembre o usuário, em até cinco linhas, das decisões em aberto mais importantes. Hoje a primeira da lista é a decisão do módulo próprio de NFC-e (`docs/modulo-fiscal-proprio.md`, PU-028). Depois do lembrete, siga o trabalho sem esperar resposta. Quando o usuário decidir um item, tire-o do lembrete e de `docs/pendencias-do-usuario.md` e registre a decisão em `docs/decisoes.md`.

Outras pendências que travam fases: PU-005 (contador), PU-002 (Focus NFe), PU-003 (Mercado Pago), PU-004 (Asaas), PU-029 (escolhas do painel da plataforma) e PU-030 (hospedagem).

Regra permanente (D-104): nenhum código, credencial ou configuração de outro projeto do usuário, ou de empresa onde ele trabalha, entra no Lancheiro.
