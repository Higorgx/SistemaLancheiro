# Status — Sistema Lancheiro
Atualizado em: 2026-12-10 08:40

Etapa atual: execução; Fases 16 a 22 fechadas (a 22 sem a H159, que espera a PU-004)
Último gate aprovado: Gate 6 em 2026-12-07; execução em modo autônomo desde então
Última história concluída: H158 (comunicados), commit 6b3f167; fechamento das Fases 16 a 21 com a revisão (D-117) e as tags fase-16 a fase-21
Em andamento: lacunas que não dependem do usuário (segundo fator na hora das ações da equipe, testes antigos em loja própria, C-011)
Fases: 0 a 11, 14 e 16 a 22 fechadas (tag e relatório; a 22 sem a H159); 12 e 13 adiadas; 15 absorvida pela 22; 23 (iFood) planejada, depende de CNPJ
Parciais: H42 (cupom fiscal, F13), H59 (C-013), H103 (CA3 e CA4, impressora real)
Bloqueios: nenhum no código. F12 e F13 esperam PU-003, PU-005, PU-002 e PU-026; H159 espera a PU-004; F23 espera o CNPJ (sem iFood simulado, pedido do usuário em 10/12)
Aguardando do usuário: `docs/pendencias-do-usuario.md` (cobrar PU-005, PU-002, PU-003 e PU-004); D-43 sem resposta; decisões técnicas em `docs/decisoes-para-aprovar.md`
Próximos passos:
  1. Lojas que já existiam passam a restrita em 24/12 sem plano pago (D-110): estender o teste pela ficha até o Asaas (PU-004).
  2. Sem depender do usuário: testes de navegador antigos em loja própria (C-011) e o que sobrar da D-112.
Versões: PRD 1.3 · arquitetura 0.4 · Laravel for Rust 0.2.0 · ambiente e mapa do código no `README.md`
