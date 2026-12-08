# Pendências do usuário

Atualizado em: 2026-12-07

O que depende do usuário. O agente segue no que não depende destes itens.

## Pendências abertas

| Id | Pendência | O que bloqueia | Estado |
|---|---|---|---|
| PU-002 | Definir provedor fiscal de produção (Q-03) e conta sandbox | Fase 13 com provedor real; o adaptador e o provedor falso seguem | Pendente |
| PU-003 | Definir provedor Pix/link de produção (Q-04) e conta sandbox | Fase 12 com provedor real; o adaptador e o provedor falso seguem | Pendente |
| PU-004 | Definir provedor de cobrança da assinatura (Q-05) | Fase 15 antes da primeira loja pagante | Pendente |
| PU-005 | Validar obrigações fiscais reais com contador (Q-08) | Uso real da Fase 13 | Pendente |
| PU-007 | Validar PWA offline no Safari e no Firefox | Não bloqueia; cobertura entre navegadores da Fase 9 | Pendente |
| PU-008 | Validar troca de service worker em espera com fila vazia e com fila pendente em aparelho real | Não bloqueia; RNF-16 em uso real | Pendente |
| PU-009 | Validar o PDV real com IndexedDB em aparelho de loja | Não bloqueia; validação operacional da Fase 9 | Pendente |
| PU-010 | O papel `lancheiro_dev` com a senha informada não autenticou no PostgreSQL de 127.0.0.1:5432 desta máquina. O agente subiu um PostgreSQL 18 próprio em container (`lancheiro-pg`, porta 55432), com o mesmo papel e senha (D-11). Para usar o servidor da máquina, corrija o papel e troque as URLs no `.env` | Não bloqueia | Pendente |
| PU-011 | A pasta `laravel-rust-prova/` está versionada desde o commit `728d901` ("a"), embora o combinado fosse mantê-la fora do Git. O agente não reescreve histórico; decida se ela deve sair do repositório em um commit novo | Não bloqueia | Pendente |
| PU-012 | Impressora térmica física (58 mm USB e 80 mm rede) para a prova física do agente | Não bloqueia; o agente é testado com impressora simulada que grava ESC/POS em arquivo | Pendente |
| PU-014 | Teste da conexão de WhatsApp por QR Code com número real (H95 a H98). Depende de um celular do usuário; o agente não conecta nenhum número real sem o usuário fornecer | Não bloqueia; os testes usam conexão simulada e serviço falso | Pendente |
| PU-015 | Provedor real de e-mail (conta e credenciais) para o aviso aos proprietários quando a chave Pix ou as credenciais mudam (RN-16, H100). O agente não usa credencial que não foi fornecida | Não bloqueia; desenvolvimento grava o e-mail em log e os testes usam `mail::fake`. Transporte SMTP pronto (`MAIL_MAILER=smtp`, `src/email.rs`); Hotmail recusou em 2026-12-08 (535 5.7.139: a Microsoft desligou o login por senha no SMTP); falta uma senha de app do Gmail no `.env` e o teste com `cargo run -- email:teste <endereço>` | Parcial: em 2026-12-08 o usuário forneceu a chave do Resend (no `.env`, `MAIL_MAILER=resend`) e o teste chegou ao Gmail dele. Conta em modo de teste: remetente `onboarding@resend.dev` e só entrega ao e-mail do dono da conta. Para produção falta verificar um domínio próprio no Resend Desde 2026-12-08 o envio real só liga com `LANCHEIRO_EMAIL_REAL=sim` no `.env` (linha comentada); sem ela todo e-mail vai para o log, e destinatário de exemplo (domínio `.test`, `example.com`) nunca recebe. Os testes nunca enviam (`tests/integracao/servicos_externos.rs`). |
| PU-016 | Desconto no PDV: a matriz de permissões (requisitos, RN-03) e os perfis (H22) têm limite de desconto, mas nenhuma história do plano aplica desconto na venda. Confirmar se o desconto entra e em qual fase; até lá, o agente não cria a funcionalidade (fora de RF com história) | Não bloqueia; o PDV vende sem desconto. A autorização na hora (C-008) entra na F7 com cancelamento, estorno e reabertura | Pendente |
| PU-013 | Medição do RNF-14 (pedido na cozinha em menos de 1 s) em piloto, decisão da D-05 e hospedagem (Q-07) | Produção; desenvolvimento usa Reverb local | Adiada pelo usuário |

## Pendências fechadas

| Id | Pendência | Como fechou |
|---|---|---|
| PU-001 | Skills frontend-design e web-design-guidelines | Instaladas em 2026-12-07 em `.claude/skills/` e `.github/skills/` |
| PU-006 | D-07: prova offline com service worker | Resolvida em 2026-12-07: recarga offline 3/3 e atualização adiada 3/3 (`docs/provas/service-worker.md`) |
| PU-017 | Biblioteca para desenhar o QR Code do Pix (H101) | Resolvida em 2026-12-08: o usuário instalou `uqr` 0.1.3 com TLS ligado; o agente instalou no projeto `uqr` e `jsqr` 1.4.0 (desenvolvimento) com TLS ligado (D-38) |

## Itens adiados por decisão do usuário

- Integrações reais de NFC-e (Fase 13), Pix e link (Fase 12) e cobrança da assinatura (Fase 15): o agente implementa a interface do adaptador e um provedor falso para os testes.
- Impressora física: agente, fila e os dois caminhos de entrega, testados com impressora simulada.
- Medição do RNF-14 em piloto, decisão da D-05 e hospedagem.
- Homologação de iFood e apps externos (INT-04): fora do MVP.
