# Pendências do usuário

Atualizado em: 2026-12-10

O que depende do usuário, em ordem de prioridade. O agente segue no que não depende destes itens. O painel (`dashboard/index.html`, "O que falta no sistema") mostra o que falta no produto e cita as pendências de que cada item depende; arrumação de máquina e de repositório fica só aqui.

Estados: **pendente** (falta o usuário agir), **parcial** (parte feita), **adiada** (o usuário adiou).

## Pendências abertas

### 1. PU-028 — Decidir sobre o módulo próprio de NFC-e

- **Estado:** pendente. **Primeira do lembrete.**
- **O que você faz:** decide se o Lancheiro terá emissão própria de NFC-e direto na SEFAZ-SP (`docs/modulo-fiscal-proprio.md`). Enquanto isso, vale a D-97: intermediário.
- **O que falta você responder:** (1) se tem experiência com emissão fiscal para assumir a manutenção; (2) quando terá CNPJ com certificado A1 para testar.
- **O que trava:** só a evolução do fiscal. A F13 com intermediário não espera isto.

### 2. PU-029 — Revisar as escolhas do painel da plataforma

- **Estado:** pendente.
- **O que você faz:** revisa a D-103 (`docs/decisoes.md`) e a seção 13 de `docs/pesquisa-painel-da-plataforma.md`: preços e conteúdo dos planos, teste grátis, régua da inadimplência, faturamento no painel, escrita do suporte e revenda.
- **O que trava:** nada. O painel (F22) é feito com as recomendações, e tudo é configuração que muda sem código.

### 3. PU-030 — Aprovar a hospedagem

- **Estado:** pendente.
- **O que você faz:** aprova ou muda a D-102 (`docs/custo-e-preco.md`, seção 5): Oracle grátis no piloto, Hostinger em São Paulo nas primeiras lojas, backup diário no Cloudflare R2.
- **O que trava:** a publicação para a primeira loja de verdade.

### 4. PU-018 — Tornar privado o repositório do GitHub

- **Estado:** pendente.
- **O que você faz:** muda a visibilidade do repositório para privado.
- **O que trava:** nada no desenvolvimento. Enquanto público, qualquer pessoa lê o código, as decisões e os dados de demonstração.
- **Passo a passo:**
  1. Abra o repositório no GitHub.
  2. Vá em Settings, no fim da página, "Danger Zone".
  3. Clique em "Change visibility", escolha "Make private" e confirme.

### 5. PU-019 — Teste manual do caixa e do cardápio

- **Estado:** pendente.
- **O que você faz:** usa o sistema como um operador, uma vez, do começo ao fim.
- **O que trava:** a confiança para a loja piloto. Os testes automáticos passam; falta o olho de quem vende.
- **Passo a passo** (servidor em `http://localhost:8000`; no celular, `http://192.168.15.25:8000`, na mesma rede Wi-Fi):
  1. Entre como `proprietario@lancheriadoze.test`, senha `lancheiro123`.
  2. Em Caixa, abra o caixa com um troco inicial.
  3. No PDV, venda um lanche com adicional e receba em dinheiro, com troco.
  4. Faça outra venda em Pix. Leia o QR Code com o app do banco, confira o nome e o valor, e **não pague**. Use "Confirmar depois".
  5. Feche o caixa. Confira a diferença e o Pix não confirmado em destaque.
  6. Em Cardápio digital, copie o link da loja. No celular, abra o link (troque `localhost` pelo IP acima) e faça um pedido.
  7. Anote o que estranhou e mande ao agente.

### 6. PU-020 — Revisar as decisões tomadas pelo agente

- **Estado:** parcial. As 26 sensíveis foram respondidas em 2026-12-10 (21 aprovadas; 5 mudanças viraram a F21, H145 a H149). Restam 37 técnicas, sem marca, sem pressa.
- **O que você faz:** lê `docs/decisoes-para-aprovar.md` e aprova ou muda cada decisão.
- **O que trava:** nada agora. Mudar depois custa mais, principalmente nas que mexem com dinheiro, permissão, dados pessoais ou isolamento entre lojas.
- **Passo a passo:**
  1. Leia primeiro as 25 da seção "Revise primeiro".
  2. Responda "aprovo D-xx" ou "mudo D-xx para …".
  3. O agente passa as aprovadas a [D] e transforma as mudanças em história com teste.

### 7. PU-021 — Confirmar a impressão de teste na impressora Bluetooth

- **Estado:** pendente.
- **O que você faz:** imprime o cupom de teste numa impressora Bluetooth real e diz qual página de código saiu com acento.
- **O que trava:** a H103 CA3 e CA4 (impressora "Bluetooth deste aparelho" no PDV).
- **Passo a passo:**
  1. Pareie a impressora com o celular Android (ou o computador), pelas configurações de Bluetooth do aparelho.
  2. O navegador só libera o Bluetooth em HTTPS ou `localhost`. No computador, use `http://localhost:8000`. No Android, abra `chrome://flags`, procure "Insecure origins treated as secure", inclua `http://192.168.15.25:8000`, ative e reinicie o Chrome.
  3. Entre como Proprietário e abra `/impressoras/teste-bluetooth`.
  4. Conecte pela serial (Bluetooth clássico) ou pelo BLE e imprima nas três páginas de código.
  5. Diga ao agente: qual conexão funcionou, qual página saiu com acento certo, se o QR Code e o corte saíram.

### 8. PU-003 — Conta de teste de Pix (Fase 12)

- **Estado:** pendente.
- **O que você faz:** cria a aplicação de teste no Mercado Pago (recomendação da P-02 em `docs/pesquisa-pagamentos-fiscal-hospedagem.md`).
- **O que trava:** a Fase 12 com provedor real. O adaptador e o provedor falso seguem. Atenção: o Pix pela chave (D-23) não atende RS, MT e GO, nem o CE a partir de 05/04/2027; nesses estados a loja precisa do Pix integrado.
- **Passo a passo:**
  1. Entre em mercadopago.com.br/developers com a sua conta.
  2. Em "Suas integrações", crie uma aplicação (pagamentos online, Checkout API) com OAuth.
  3. Gere as credenciais de teste e as contas de teste (vendedor e comprador).
  4. Grave as credenciais no `.env` (nunca no Git) e avise o agente.

### 9. PU-005 — Conversa com o contador

- **Estado:** pendente.
- **O que você faz:** leva ao contador as perguntas da Parte 4E de `docs/pesquisa-pagamentos-fiscal-hospedagem.md`.
- **O que trava:** o uso real da Fase 13 (NFC-e) e o formato do arquivo para o contador (o CSV atual é genérico).
- **Passo a passo:**
  1. Imprima ou envie a Parte 4E ao contador.
  2. Confirme o regime da loja piloto (MEI ou Simples), as regras de NFC-e do estado e o certificado A1.
  3. Pergunte em que formato ele quer receber vendas e caixa.
  4. Mande as respostas ao agente.

### 10. PU-026 — Abrir a empresa antes da primeira loja pagante

- **Estado:** pendente.
- **O que você faz:** abre a empresa dona do Lancheiro e contrata um contador.
- **O que trava:** cobrar a assinatura e emitir a NFS-e da mensalidade (Fase 15 em produção). O MEI não pode vender software.
- **Passo a passo** (Parte 4C e passo P-09 de `docs/pesquisa-pagamentos-fiscal-hospedagem.md`):
  1. Contrate uma contabilidade online que inclua pró-labore e fator R (Parte 4D, R$ 130 a R$ 260 por mês).
  2. Abra uma SLU no Simples, em Araras, pela VRE da JUCESP: cerca de R$ 219, CNAE 6203-1/00 e 6311-9/00.
  3. Com o CNPJ, abra a conta Asaas de produção e ligue a NFS-e automática (P-12).

### 11. PU-002 — Conta de teste no provedor fiscal (Fase 13)

- **Estado:** pendente.
- **O que você faz:** abre conta de teste na Focus NFe (recomendação da P-11 da pesquisa).
- **O que trava:** a Fase 13 com provedor real. O adaptador e o provedor falso seguem.
- **Passo a passo:**
  1. Cadastre-se em focusnfe.com.br e peça o ambiente de homologação.
  2. Abra a conta só com a loja piloto.
  3. Grave o token de homologação no `.env` e avise o agente.

### 12. PU-004 — Provedor de cobrança da assinatura (Fase 15)

- **Estado:** pendente.
- **O que você faz:** abre conta sandbox no Asaas (recomendação da P-03 da pesquisa).
- **O que trava:** a Fase 15, antes da primeira loja pagar.
- **Passo a passo:**
  1. Crie a conta em sandbox.asaas.com.
  2. Gere a chave de API em Integrações.
  3. Grave no `.env` e avise o agente.

### 13. PU-012 — Impressora térmica para teste

- **Estado:** pendente.
- **O que você faz:** consegue uma impressora ESC/POS de 58 ou 80 mm, USB ou rede.
- **O que trava:** só a prova física do agente de impressão. A fila e o agente são testados com impressora simulada.
- **Passo a passo:**
  1. Ligue a impressora no computador (USB) ou na rede.
  2. Rode o agente (`cargo run --example agente_impressao`) com o código de pareamento da tela Impressoras.
  3. Imprima uma comanda e diga ao agente o resultado.

### 14. PU-014 — Celular com número de teste para o WhatsApp

- **Estado:** pendente.
- **O que você faz:** fornece um celular com um número que pode ser usado em teste.
- **O que trava:** só o teste real das H95 a H98. Os testes automáticos usam conexão simulada.
- **Passo a passo:**
  1. Em WhatsApp, no sistema, escolha a conexão por QR Code.
  2. Leia o QR com o celular de teste (WhatsApp, Aparelhos conectados).
  3. Mande uma mensagem para o número e faça um pedido pelo cardápio.

### 15. PU-015 — E-mail de produção

- **Estado:** parcial. A chave do Resend fica no `.env`, fora do Git (decisão de 2026-12-09). A conta está em modo de teste: só entrega ao seu e-mail. O envio real só liga com `LANCHEIRO_EMAIL_REAL=sim`.
- **O que você faz:** escolhe entre verificar um domínio no Resend ou usar o Gmail com senha de app. O Hotmail não serve (a Microsoft desligou o login por senha no SMTP).
- **O que trava:** só o e-mail a outras pessoas (aviso aos proprietários, RN-16).
- **Passo a passo:**
  1. Resend: em Domains, adicione o domínio e crie os registros DNS indicados.
  2. Ou Gmail: ative a verificação em duas etapas e crie uma senha de app.
  3. Grave no `.env` e teste com `cargo run -- email:teste <endereço>`.

### 16. PU-022 — Máquina livre durante a suíte

- **Estado:** pendente.
- **O que você faz:** reduz a carga da máquina enquanto a suíte roda.
- **O que trava:** só a meta de cerca de 2 minutos. Hoje a suíte leva 283 s, com a máquina em carga 33 a 46 (`docs/relatorios/tempo-da-suite.md`).
- **Passo a passo:**
  1. No Bitdefender, exclua da varredura a pasta do projeto e `~/.cargo`.
  2. Pare os servidores NestJS em `--watch` que não estiver usando.
  3. Avise o agente para medir de novo.

### 17. PU-016 — Desconto no PDV

- **Estado:** pendente.
- **O que você faz:** decide se o desconto na venda entra e em qual fase.
- **O que trava:** nada. Os perfis já têm limite de desconto, mas o PDV vende sem desconto.
- **Passo a passo:** responda "desconto entra na fase X" ou "desconto fica fora do MVP".

### 18. PU-011 — Pasta `laravel-rust-prova/` no Git

- **Estado:** pendente.
- **O que você faz:** decide se a pasta sai do repositório.
- **O que trava:** nada. Ela está versionada desde o commit `728d901`, embora o combinado fosse mantê-la fora.
- **Passo a passo:** responda "tira" (o agente remove num commit novo, sem reescrever histórico) ou "deixa".

### 19. PU-010 — Papel `lancheiro_dev` no PostgreSQL da máquina

- **Estado:** pendente.
- **O que você faz:** nada, se o PostgreSQL em container serve.
- **O que trava:** nada. O sistema usa o container `lancheiro-pg`, porta 55432 (D-11).
- **Passo a passo** (só se quiser o servidor da máquina):
  1. Corrija a senha do papel: `ALTER ROLE lancheiro_dev PASSWORD '…';`.
  2. Troque as URLs do banco no `.env` para a porta 5432.

### 20. PU-007, PU-008 e PU-009 — Sem internet em aparelho real

- **Estado:** pendente.
- **O que você faz:** testa o PDV sem internet num aparelho da loja.
- **O que trava:** nada. Validação de uso real da Fase 9.
- **Passo a passo:**
  1. PU-007: abra o PDV no Safari e no Firefox, desligue a internet e recarregue a página.
  2. PU-008: com uma versão nova publicada, confira o aviso de atualização com a fila vazia e com venda pendente.
  3. PU-009: venda sem internet no aparelho da loja, religue e confira a sincronização.

### 21. PU-013 — Tempo real em produção e hospedagem

- **Estado:** adiada pelo usuário.
- **O que você faz:** decide a D-05 (tempo real) e a hospedagem (Q-07).
- **O que trava:** a produção. O desenvolvimento usa Reverb local.
- **Passo a passo:**
  1. Piloto na Oracle Always Free, de graça, em São Paulo (P-07), com backup diário.
  2. Com a loja piloto rodando, medir o RNF-14 (pedido na cozinha em menos de 1 s).
  3. Com lojas pagantes, migrar para a Magalu Cloud, cerca de R$ 225 por mês (P-14, Parte 5 da pesquisa).

### 22. PU-031 — Cozinha e Entregas com um status só

- **Estado:** pendente.
- **Contexto:** o "Pronto" da cozinha grava `pronta_em`, mas Entregas tem o próprio "Começar preparo / Em preparo". O pedido pronto na cozinha continua "Recebido" em Entregas, e o dono marca duas vezes (`docs/relatorios/usabilidade.md`, revisão de sentido, nota 3).
- **O que falta você responder:** o "Pronto" da cozinha avança a entrega para "Pronto", e Entregas perde o "Começar preparo"? Recomendação: sim, a cozinha manda no preparo e Entregas começa em "Pronto para sair".
- **O que trava:** nada. Hoje funciona, só com retrabalho.

### 23. PU-032 — Compra paga na hora no Fluxo de caixa

- **Estado:** pendente.
- **Contexto:** compra "Pago agora" não vira conta nem baixa; só a compra a prazo entra no Fluxo de caixa. O saldo aparece maior do que o dinheiro que sobrou.
- **O que falta você responder:** a compra paga na hora entra como saída no Fluxo de caixa, na data da compra? Recomendação: sim, como conta já paga.
- **O que trava:** nada, mas o saldo do Fluxo de caixa fica errado para quem compra à vista.

### 24. PU-033 — Um controle só para Entrega e Cardápio digital

- **Estado:** pendente.
- **Contexto:** o módulo Entrega fica ligado em Configurações enquanto a tela Entrega diz "Não faço entrega". O mesmo vale para o módulo Cardápio digital com o cardápio fora do ar. Também: "Modelo da loja", no fim de Configurações, desfaz os módulos do topo.
- **O que falta você responder:** fica um controle só? Se sim, qual manda: o módulo em Configurações ou a própria tela? Recomendação: a própria tela, e o módulo só esconde o menu.
- **O que trava:** nada.

### 25. PU-034 — "Marcar retirado" e o selo "Aberta"

- **Estado:** pendente.
- **Contexto:** "Marcar retirado" existe no Caixa e em Entregas. O selo "Aberta" da barra aparece ao lado de um caixa fechado, e "Aberto agora" aparece com o cardápio fora do ar.
- **O que falta você responder:** (1) "Marcar retirado" fica só em um lugar? Qual? (2) O selo passa a dizer "Loja aberta" e o caixa mostra o próprio estado? Recomendação: (1) só em Entregas, que é onde o pedido está; (2) sim.
- **O que trava:** nada.

### 26. PU-035 — Preço no cardápio público sem "R$"

- **Estado:** pendente.
- **Contexto:** o cardápio público mostra "39,00", estilo cardápio impresso. O `docs/design.md` pede "R$" sempre.
- **O que falta você responder:** o cardápio público é a exceção, ou ganha "R$"?
- **O que trava:** nada.

### 27. PU-036 — Perguntas antigas da conta e do WhatsApp

- **Estado:** pendente.
- **O que falta você responder:**
  1. O botão "Enviar de novo" do código de entrada espera 30 s (sua preferência) ou 60 s (hoje, em `Auth/Codigo.tsx`)?
  2. Quem redefine a senha pelo e-mail perde também a verificação em duas etapas?
  3. Desde a D-127, "Pedidos pendentes" do WhatsApp não recebe mais nada. A tela já esconde a lista vazia. Apagar a lista e o código dela (H119)?
- **O que trava:** nada.

### 28. PU-037 — Memória da máquina

- **Estado:** pendente.
- **Contexto:** em 10/12, às 16h, a máquina ficou com 1,1 GB livres de 31 GB. O Claude Code derrubou o servidor da porta 8000, o reverb e o serviço do WhatsApp. Quem ocupava eram os processos `ng` e `esbuild` de outro projeto Angular (cerca de 13 GB, um aberto há quase 2 dias), mais duas suítes E2E ao mesmo tempo.
- **O que você faz:** fecha os `ng serve` que não estiver usando e pede ao agente "religa o sistema".
- **O que trava:** o sistema local está desligado até lá.

## Pendências fechadas

| Id | Pendência | Como fechou |
|---|---|---|
| PU-001 | Skills frontend-design e web-design-guidelines | Instaladas em 2026-12-07 em `.claude/skills/` e `.github/skills/` |
| PU-006 | D-07: prova offline com service worker | Resolvida em 2026-12-07: recarga offline 3/3 e atualização adiada 3/3 (`docs/provas/service-worker.md`) |
| PU-017 | Biblioteca para desenhar o QR Code do Pix (H101) | Resolvida em 2026-12-08: `uqr` e `jsqr` instalados com TLS ligado (D-38) |
| PU-023 | Chave do Resend | 2026-12-09: o usuário mantém a chave. Fica só no `.env`, nunca no Git |
| PU-024 | Senhas digitadas na conversa | 2026-12-09: o usuário decidiu não trocar |
| PU-025 | Impressora Bluetooth do aparelho | 2026-12-09: o usuário aprovou a exceção; registrada no RF-06 CA5, D-68 e H103 |

## Itens adiados por decisão do usuário

- Integrações reais de NFC-e (Fase 13), Pix e link (Fase 12) e cobrança da assinatura (Fase 15): o agente implementa a interface do adaptador e um provedor falso para os testes.
- Medição do RNF-14 em piloto, decisão da D-05 e hospedagem.
- Homologação de iFood e apps externos (INT-04): fora do MVP.
