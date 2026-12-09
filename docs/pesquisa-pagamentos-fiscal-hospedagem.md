# Pesquisa — pagamentos, nota fiscal, contabilidade e hospedagem

Atualizado em: 2026-12-09

Referente às questões em aberto Q-03 (provedor fiscal), Q-04 (Pix e link), Q-05 (cobrança da assinatura), Q-07 (infraestrutura) e Q-08 (obrigações fiscais), e às pendências PU-002 a PU-005 e PU-013.

Feita uma parte por vez. Cada parte fecha com recomendação, grau de certeza e fontes. O resumo e o plano de ação em passos (P-01 a P-17) vêm logo abaixo do índice.

## Restrição de orçamento (regra do usuário, 2026-12-09)

Durante o desenvolvimento o gasto é zero: só sandbox, conta de teste e plano gratuito. A única despesa aceita é a da nota fiscal, se o teste de emissão exigir. Toda recomendação abaixo diz o que é grátis para testar e quando começa a custar.

## Regras que nenhuma recomendação quebra

1. O dinheiro da venda nunca passa por conta da plataforma. Cada loja recebe direto na conta dela.
2. A plataforma não guarda senha do lojista em provedor nenhum. A ligação é por autorização (OAuth ou equivalente) ou por credencial que o próprio lojista gera.
3. O lojista se conecta sozinho, sem falar com o dono do Lancheiro.

## Como ler

- **[Fato]**: confirmado em página oficial, com a fonte ao lado.
- **[Relato]**: terceiros (blogs, comparadores, fóruns, código no GitHub).
- Certeza de cada conclusão: **alta**, **média** ou **baixa**.
- Fontes no fim de cada parte, com link e data de acesso.

## Partes

| Parte | Assunto | Estado |
|---|---|---|
| 1 | Pix da venda com confirmação automática | Feita |
| 2 | Cobrança da assinatura das lojas | Feita |
| 3 | Nota fiscal de consumidor por API | Feita |
| 4A | Parecer fiscal das lojas em SP | Feita |
| 4B | Brasil inteiro: 27 UFs e reforma tributária | Feita |
| 4C | A empresa dona do Lancheiro, em Araras | Feita |
| 4D | Contabilidade | Feita |
| 4E | Validação com contador | Feita |
| 5 | Hospedagem | Feita |
| — | Resumo, plano de ação em passos, não confirmado | Feita |

## Resumo

| Parte | Recomendação | Motivo | Principal risco | Certeza |
|---|---|---|---|---|
| 1. Pix da venda | **Mercado Pago com OAuth**. Asaas com chave gerada pelo lojista como segunda opção | O lojista conecta sozinho, o dinheiro cai na conta dele, a plataforma não paga nada e é a conta mais comum entre lanchonetes | A autorização vence em 6 meses e precisa ser renovada sozinha. O CPF do pagador talvez seja exigido (ver 1.3) | Alta no encaixe; média nas taxas |
| 2. Assinatura das lojas | **Asaas** | Aceita CPF no início, não tem mensalidade, tem assinatura com aviso e webhooks, Pix Automático e NFS-e automática a R$ 0,49 | Pix Automático só para CNPJ | Alta |
| 3. NFC-e | **Focus NFe** (plano Retail por loja, pago pela plataforma) atrás do adaptador; **emissor próprio** depois (P-17) | Único com preço público por nota, API de revenda e homologação | Cerca de R$ 98 a R$ 118 por loja por mês com 1.500 notas; contingência offline sem internet não está resolvida pelo fornecedor (3.5) | Média |
| 4A. Fiscal em SP | NFC-e (o SAT acabou). MEI dispensado em venda a pessoa física até 31/12/2026. Combo desmembrado; taxa de entrega em `vFrete`; gorjeta como item; cancelamento em 30 min; contingência até o 1º dia útil seguinte | Portarias SRE 40/2024 e 79/2024, Ajuste SINIEF 19/16, Res. CGSN 140 | Tributação errada é da loja, mas o software responde por nota sem venda e por não se atualizar (Lei 6.374/89, art. 85, X) | Alta no documento; média no cadastro de produto |
| 4B. Brasil | Núcleo nacional mais `uf_config`. Depois de SP: MG; RJ, ES e DF; SVRS; AL, BA, PR, AM e PA; PE, PB, GO, CE, MT e RS só com pagamento integrado; SC por último | Todas as UFs usam NFC-e. A diferença está em pagamento vinculado e credenciamento de software | O Pix pela chave (modo 1) não atende RS, MT e GO, e o CE a partir de 05/04/2027 | Média-alta |
| 4C. Sua empresa | **SLU no Simples**, CNAE 6203-1/00 + 6311-9/00, Anexo III com fator R, ISS em Araras, NFS-e pelo Asaas | MEI não pode (sem CNAE de software no Anexo XI). SLU limita a responsabilidade por R$ 124 a mais que o EI | Pró-labore e fator R mal calculados; alíquota do ISS de Araras não confirmada | Alta no tipo; média nos números |
| 4D. Contador | Contabilidade online (R$ 130 a R$ 260 por mês) contratada junto com a abertura da SLU | Escrituração exige CRC; pró-labore e fator R saem todo mês | Plano barato que não inclui pró-labore | Alta |
| 5. Hospedagem | **Oracle Always Free (São Paulo)** no piloto grátis; **Magalu Cloud** (cerca de R$ 225 por mês) com lojas pagantes | Grátis com região no Brasil; depois, cobrança em reais e PostgreSQL gerenciado | Oracle pode faltar capacidade ou recuperar conta grátis; o backup no piloto é seu | Média |

**Custo até a primeira loja pagante em SP:** R$ 0 no desenvolvimento.
- Abrir a SLU: cerca de R$ 219.
- Contador: cerca de R$ 139 a R$ 225 por mês, a partir da abertura.
- Focus NFe: R$ 62,90 por mês por loja em produção. A homologação cabe nos 30 dias grátis.
- O certificado A1 é pago pela loja.

**Consequência para o preço do plano.** Por loja por mês, o plano precisa cobrir:
- NFC-e: cerca de R$ 118 com 1.500 notas;
- tarifa do Asaas: R$ 2 a R$ 3,50;
- hospedagem: R$ 11 a R$ 45.

Abaixo de cerca de R$ 180 por mês, a loja que emite todas as notas dá prejuízo. Alternativas: plano com franquia de notas, ou o emissor próprio (P-17), que tira o custo por nota.

## Plano de ação em passos

Do estado atual até a primeira loja em SP pagando e emitindo nota, e depois os outros estados. Gasto zero até o P-09, pela restrição de orçamento.

| Passo | O que fazer | Custo | Prazo | Depende de | Parte |
|---|---|---|---|---|---|
| P-01 | Seguir o desenvolvimento com os provedores falsos (Pix, assinatura e NFC-e) atrás dos adaptadores (D-06) | R$ 0 | Contínuo | — | 1, 2, 3 |
| P-02 | Criar a aplicação de teste do Mercado Pago e rodar os 3 testes de sandbox (CPF, `x-signature` e renovação do token) | R$ 0 | 1 dia | Usuário cria a aplicação (1.5) | 1 |
| P-03 | Criar a conta sandbox do Asaas e testar assinatura, webhook e o cabeçalho de autenticação | R$ 0 | 1 dia | Usuário cria a conta (2.5) | 2 |
| P-04 | Fase 12: conectar Mercado Pago por OAuth, cobrança Pix, webhook, baixa, estorno e link | R$ 0 | 1 a 2 semanas | P-02 | 1 |
| P-05 | Base da Fase 13: cadastro fiscal do produto (4A.4), `uf_config` de SP, gerador do XML da NFC-e validado pelos XSD oficiais e DANFE no agente de impressão | R$ 0 | 2 a 3 semanas | — | 3, 4A, 4B |
| P-06 | Termos de uso, política de privacidade e registro de operações (4C.10 e 4C.11) aceitos no cadastro da loja | R$ 0 (advogado opcional) | 2 dias | — | 4C |
| P-07 | Hospedagem do piloto na Oracle Always Free (5.5), com backup diário | R$ 0 | 1 a 2 dias | — | 5 |
| P-08 | Achar uma loja piloto em Araras (uso grátis com termo de piloto). Ela providencia IE, e-CNPJ A1 e credenciamento NFC-e com CSC de homologação (4A.3) | R$ 0 para você; cerca de R$ 197 de A1 para a loja | 1 a 3 semanas | P-06, P-07 | 4A |
| P-09 | Abrir a SLU em Araras, optar pelo Simples e contratar contador (4C.5, 4D) | Cerca de R$ 219 + R$ 139 a R$ 225 por mês | 1 a 3 semanas | Antes da primeira cobrança | 4C, 4D |
| P-10 | Validar com o contador a lista da Parte 4E | Incluído no contador | 1 semana | P-09 | 4E |
| P-11 | Abrir a conta Focus NFe (30 dias grátis) e homologar a emissão com o A1 e o CSC da loja piloto: emitir, cancelar, inutilizar e contingência | R$ 0 no teste | Dentro dos 30 dias | P-05, P-08 | 3 |
| P-12 | Conta Asaas de produção no CNPJ, assinatura da loja e NFS-e automática ligada | R$ 0 de abertura; tarifa por cobrança | 1 dia | P-09, P-03 | 2, 4C |
| P-13 | Produção na loja piloto: NFC-e real (Focus Retail) e Mercado Pago conectado pela loja | R$ 62,90 por mês por loja | 1 dia | P-04, P-10, P-11 | 1, 3 |
| P-14 | Primeira mensalidade paga. Migrar a hospedagem para a Magalu quando a receita cobrir | Cerca de R$ 225 por mês | 1 dia | P-12, P-13 | 5 |
| P-15 | Reforma tributária: leiaute da NT 2025.002 (produção em 14/12/2026), grupo `gTribSN` do Simples até 01/01/2027, etapas de validação em 22/03/2027 e 26/04/2027 | R$ 0 | Antes de cada data | P-05 | 4B.5 |
| P-16 | Abrir os outros estados na ordem da 4B.6: MG → RJ, ES, DF → SVRS → AL, BA, PR, AM, PA → PE, PB, GO, CE, MT, RS (depois do pagamento integrado) → SC | Por estado; SC tem laudo sem preço público | Ver 4B.6 | P-09 (CNPJ para PR, PA, AM e SC) | 4B |
| P-17 | Emissor próprio direto na SEFAZ: assinatura XML com A1, envio, contingência offline de verdade e custo zero por nota | R$ 0 (desenvolvimento) | 4 a 8 semanas | P-05; vale a partir de cerca de 20 lojas | 3 |


---

## Parte 1 — Pix da venda com confirmação automática

Objetivo: o modo 2 do Pix (D-23, RF-11, Fase 12). O sistema cria a cobrança Pix por API na conta da própria loja, recebe a confirmação por webhook e gera link de pagamento.

### 1.1 Recomendação

**Mercado Pago com OAuth.** Certeza: **alta** para o encaixe nas três regras; **média** para as taxas, porque a página oficial de tarifas não abriu (HTTP 403) e os números vêm do blog oficial e de terceiros.

Motivo:
- O lojista clica em "Conectar Mercado Pago", entra na conta dele e autoriza. O sistema recebe um token só daquela loja. Não existe senha guardada e ninguém precisa falar com você. **[Fato]** [F1-01]
- A cobrança é criada com o token da loja e o dinheiro cai na conta da loja. Sem `application_fee` ou `marketplace_fee`, a plataforma não fica com nada e o dinheiro não passa por ela. **[Fato]** [F1-02]
- É a maquininha e a conta mais comuns entre lanchonetes pequenas. Muitas já têm conta. **[Relato]**
- Custo para a plataforma: zero. Criar a aplicação e usar o sandbox é grátis. **[Fato]** [F1-01]

Segunda opção, para loja que não quer Mercado Pago: **Asaas com chave de API que o próprio lojista gera**. Ela respeita as três regras. Perde na taxa: R$ 2,15 fixo por Pix pesa muito num lanche de R$ 30 (cerca de 7%). Ver 1.3.

Principal risco: o token do OAuth vence e o lojista precisa autorizar de novo. O refresh token dura 6 meses **[Fato]** [F1-01]. O sistema precisa renovar sozinho antes do vencimento e avisar a loja quando a renovação falhar. Enquanto isso, o Pix pela chave (modo 1) continua funcionando.

### 1.2 Tabela comparativa

| Fornecedor | Como a plataforma cria cobrança na conta da loja | Dinheiro passa pela plataforma? | Taxa Pix para a loja | Link de pagamento | Mensalidade | Custo para a plataforma | Sandbox grátis | Webhook autenticado | Respeita as 3 regras? |
|---|---|---|---|---|---|---|---|---|---|
| Mercado Pago | OAuth (authorization code), token por loja [F1-01] | Não, sem `application_fee` [F1-02] | 0,99% no link e checkout; 0% ou 0,49% por QR conforme o perfil [F1-03] **[Relato + blog oficial]** | Sim; Pix 0,99%; crédito à vista 4,98% na hora [F1-03] **[Relato]** | Não cobra [F1-03] **[Relato]** | Zero | Sim | Sim, `x-signature` com HMAC [F1-04] | **Sim** |
| Asaas | Chave de API que o lojista gera na conta dele | Não, com a chave do lojista. Subconta criada pela plataforma exige CNPJ e acordo de BaaS, e a plataforma controla as chaves [F1-05] | R$ 2,15 por Pix recebido; R$ 1,08 nos 3 primeiros meses [F1-06] **[Fato]**. Terceiros viram R$ 1,99 e R$ 1,59 (possível teste A/B) [F1-07] **[Relato]** | Sim | Zero [F1-06] | Zero | Sim | Token no cabeçalho, definido ao criar o webhook | **Sim**, só com a chave do lojista. Subconta não |
| Efí (ex-Gerencianet) | O lojista cria uma "aplicação" na conta dele e gera Client ID, Client Secret e certificado .p12 (mTLS) [F1-08] | Não | 1,19% por QR dinâmico e cobrança via API [F1-09] **[Fato]** | Grátis; cartão 3,49% à vista [F1-09] | Zero [F1-09] | Zero | Sim | mTLS | **Sim**, mas o lojista teria que gerar certificado e enviar arquivo. Difícil para o público |
| PagBank | "Connect" (OAuth) ou Connect via SMS [F1-10] | Não | Não encontrei a tabela oficial; terceiros citam 0,99% no link [F1-03] | Sim | Não encontrei | Zero; produção exige homologação da conta da plataforma [F1-10] | Sim | Não confirmei | **Sim**, com homologação antes de produção |
| Stone / Pagar.me | Não encontrei forma pública de a plataforma operar a conta Stone da loja por autorização. Pagar.me é gateway com contrato próprio | — | Não encontrei preço público para API | — | — | — | — | — | **Não confirmado** |
| API Pix do banco da loja (padrão do Banco Central) | Cada banco exige contrato de API, certificado e credenciais emitidos para a loja | Não | Varia por banco | Não | Varia | Zero | Varia | mTLS | Na teoria sim. Na prática o lojista pequeno não consegue sozinho |

### 1.3 Análise por fornecedor

**Mercado Pago**
- Fluxo: o lojista é levado à página de autorização do Mercado Pago, entra e aprova. O código de autorização vale 10 minutos e é usado uma vez; o sistema troca o código pelo access token e pelo refresh token, que dura 6 meses e serve para renovar sem perguntar ao lojista. **[Fato]** [F1-01]
- Cobrança: o backend chama a API de pagamentos com o access token da loja. O "Split 1:1" do Mercado Pago é exatamente este desenho. A plataforma só ficaria com uma parte se mandasse `application_fee`; o Lancheiro não manda. **[Fato]** [F1-02]
- Estorno: existe por API. No split, o estorno sai proporcional das duas contas. Sem taxa da plataforma, sai inteiro da conta da loja. **[Fato]** [F1-02]
- Webhook:
  - O cabeçalho `x-signature` vem no formato `ts=...,v1=...`. **[Fato]** [F1-04]
  - O `v1` é o HMAC-SHA256, em hexadecimal, do texto `id:<data.id>;request-id:<x-request-id>;ts:<ts>;`. A chave é o segredo da aplicação. **[Fato]** [F1-13]
  - O `data.id` alfanumérico entra em minúsculas. Item ausente sai do texto. Compare em tempo constante. **[Fato]** [F1-13]
  - É preciso responder 200 ou 201 em até 22 segundos. Sem resposta, o Mercado Pago tenta de novo a cada 15 minutos. **[Fato]** [F1-04]
  - A página diz que a notificação do produto "QR Code" (Pix presencial do Mercado Pago) não é verificável pelo segredo. A cobrança criada pela API não é esse produto. **[Fato]** [F1-04]
  - Por garantia, o sistema sempre busca o pagamento pela API, com o token da loja, antes de dar baixa. Assim, webhook falso não baixa venda.
- Dados do pagador:
  - A documentação oficial só marca `payer.email` como obrigatório no Pix. Isso vale para a API de Orders (`/v1/orders`), que é a mais nova. **[Fato]** [F1-12]
  - Na API antiga (`/v1/payments`), os exemplos oficiais mandam também o CPF (`payer.identification`). O texto do Payment Brick diz que o documento é preciso, mas o código do mesmo exemplo não manda. **[Fato]** [F1-12]
  - Código público no GitHub relata que `/v1/payments` recusa Pix sem CPF. **[Relato]** [F1-11]
  - Decisão: usar a API de Orders com um e-mail fixo da loja como pagador, sem pedir dado ao cliente do balcão. Certeza **média** até o teste no sandbox.
  - Se o sandbox mostrar que o CPF é obrigatório, o sistema pede o CPF. Isso vale quando o próprio cliente paga por Pix, no autoatendimento da mesa e no cardápio digital (decisão do usuário, 2026-12-09). O CPF serve só para a cobrança. O cliente pode reaproveitar o mesmo CPF na nota fiscal. É dado pessoal, então entra na política de privacidade (Parte 4C, LGPD).
  - No balcão, se o CPF for obrigatório, o PDV aproveita a pergunta "CPF na nota?", que o operador já faz. Com CPF, sai o Pix automático. Sem CPF, sai o Pix pela chave (modo 1, D-23), com confirmação manual. O sistema nunca usa CPF genérico ou de outra pessoa para destravar a cobrança.
- A conta conectada precisa ter chave Pix cadastrada para gerar Pix. **[Relato]** [F1-12]. O sistema confere isso ao conectar.
- Taxas: a página oficial de tarifas devolveu HTTP 403. O blog oficial fala em Pix por QR a 0% ou 0,49%, conforme o perfil. Terceiros com data de nov/2026 falam em 0,99% no link e no checkout. **Certeza média.** O lojista vê a taxa real na conta dele.
- Brasil inteiro: sim.

**Asaas**
- O lojista gera a chave de API no painel dele e cola no Lancheiro. É credencial gerada pelo próprio lojista, então a regra 2 está respeitada. A chave fica cifrada, isolada por RLS, com a regra de ação sensível da D-23/RN-16.
- Subcontas: a conta mãe precisa de CNPJ e o modelo exige acordo de BaaS. A plataforma cria e gerencia as chaves da loja. **[Fato]** [F1-05]. Isso deixa a plataforma no meio da relação, então descartado.
- Taxa fixa de R$ 2,15 por Pix, ou R$ 1,08 nos 3 primeiros meses. **[Fato]** [F1-06]. Ruim para ticket baixo de lanchonete.
- Bom candidato para a Parte 2, a assinatura, que tem ticket maior.

**Efí**
- Taxa de 1,19%, link grátis e sem mensalidade. **[Fato]** [F1-09]
- Toda requisição exige o certificado .p12 da conta (mTLS), além de Client ID e Secret. **[Fato]** [F1-08]. O lojista teria de criar a aplicação, gerar o certificado e enviar o arquivo. Respeita a regra 2, mas falha na prática para o público-alvo. Certeza **média**.

**PagBank**
- O Connect é OAuth de verdade: URL de autorização com `client_id`, `redirect_uri` e escopos. Também tem o "Connect via SMS", em que o lojista digita o código recebido sem sair do sistema. **[Fato]** [F1-10]
- Produção exige passar pela homologação da conta da plataforma. **[Fato]** [F1-10]
- Não encontrei a tabela oficial de taxas da API. Bom candidato para a segunda integração depois do Mercado Pago.

**Stone e Pagar.me**
- Não encontrei, em página oficial, forma de a plataforma criar cobrança Pix na conta Stone do lojista por autorização dele. Fica fora até confirmar. Certeza **baixa**.

**Outros**
- InfinitePay, Ton e Stone anunciam Pix grátis na maquininha e no link [F1-03] **[Relato]**. Não encontrei API pública para plataforma de terceiros. Fica fora.

### 1.4 Como fica no sistema

Mesma interface de adaptador da H13 (D-06), com o provedor falso nos testes:

1. **Conectar**: o Proprietário clica em "Conectar Mercado Pago". O sistema redireciona com `state` assinado e recebe o código no retorno. Troca o código por tokens e guarda os tokens cifrados na tabela da loja (RLS). É ação sensível: auditoria e e-mail aos proprietários (RN-16).
2. **Renovar**: um job diário renova o token que vence em menos de 30 dias. Se falhar, avisa o Proprietário e o PDV volta para o Pix pela chave.
3. **Cobrar**: na venda, o PDV pede ao servidor a cobrança com valor, identificador da venda (`external_reference`) e vencimento curto. Mostra o QR e o copia e cola. Sem internet, o botão fica desligado (já previsto na H59).
4. **Confirmar**: o webhook chega, o sistema confere a assinatura, busca o pagamento pela API com o token da loja e dá baixa só se o valor e a referência baterem. Pagamento repetido não baixa duas vezes.
5. **Estornar**: `POST` de reembolso com o token da loja, ligado ao estorno auditado da F7.
6. **Link de pagamento**: preferência do Checkout Pro com o token da loja, sem `marketplace_fee`.

### 1.5 Passo a passo para abrir a conta de teste (grátis)

Para você, como desenvolvedor:
1. Crie ou use uma conta Mercado Pago pessoal (CPF). Não precisa de CNPJ para desenvolver.
2. Entre em mercadopago.com.br/developers, abra "Suas integrações" e clique em "Criar aplicação".
3. Escolha o produto "Pagamentos online" e a integração com OAuth (marketplace). Cadastre a URL de retorno (`redirect_uri`) do Lancheiro.
4. Anote o Client ID e o Client Secret da aplicação e guarde no `.env`, fora do Git.
5. Em "Contas de teste", crie dois usuários de teste: um vendedor, que faz o papel da loja, e um comprador.
6. Em "Webhooks", cadastre a URL de notificação e copie o segredo da assinatura. Para receber webhook na máquina local, use um túnel grátis (por exemplo, cloudflared).
7. Faça o OAuth entrando com o usuário vendedor de teste, crie uma cobrança Pix e pague com o comprador de teste.

Para o lojista, em produção: ele precisa de uma conta Mercado Pago, que aceita CPF, MEI e CNPJ, e de uma chave Pix cadastrada nela. Depois é só clicar em "Conectar".

### Não confirmado e onde perguntar

- Taxas oficiais do Mercado Pago por QR, link e API: a página oficial bloqueou o acesso. Confira logado em mercadopago.com.br/custos-e-tarifas.
- Teste no sandbox, ainda não feito. Depende da aplicação de teste do usuário (passo a passo em 1.5) e roda com `curl`:
  - O Pix pela API de Orders aceita só o e-mail do pagador, sem CPF?
  - O webhook da cobrança criada pela API chega com `x-signature` válido?
  - O token renova pelo refresh token?
- Taxas da API do PagBank: developer.pagbank.com.br ou o suporte.
- Stone e Pagar.me com autorização do lojista: pergunte ao comercial da Pagar.me.

### Fontes

- [F1-01] Mercado Pago Developers — OAuth — https://www.mercadopago.com.br/developers/pt/docs/security/oauth/introduction — acessado em 2026-12-09
- [F1-02] Mercado Pago Developers — Integrar o checkout em Split de Pagamentos 1:1 — https://www.mercadopago.com.br/developers/pt/docs/split-payments/split-1-1/integration-configuration/integrate-marketplace — acessado em 2026-12-09
- [F1-03] Taxas de Pix e link do Mercado Pago (blog oficial e terceiros, nov/2026): https://www.mercadopago.com.br/blog/como-receber-pagamento-pelo-celular ; https://nacao.digital/blog/taxas-mercado-pago/ ; https://www.abacatepay.com/blog/getnet-ou-mercado-pago — acessados em 2026-12-09. Tabela oficial bloqueada (HTTP 403): https://www.mercadopago.com.br/custos-e-tarifas
- [F1-04] Mercado Pago Developers — Webhooks — https://www.mercadopago.com.br/developers/pt/docs/your-integrations/notifications/webhooks — acessado em 2026-12-09
- [F1-05] Asaas Docs — Criação de subcontas e BaaS — https://docs.asaas.com/docs/criacao-de-subcontas ; https://docs.asaas.com/docs/cria%C3%A7%C3%A3o-de-subcontas-baas — acessado em 2026-12-09
- [F1-06] Asaas — Pix PJ — https://www.asaas.com/pix-asaas ; Preços e taxas — https://www.asaas.com/precos-e-taxas — acessado em 2026-12-09
- [F1-07] Nação Digital — Taxas Asaas 2026 — https://nacao.digital/blog/taxas-asaas/ — acessado em 2026-12-09 **[Relato]**
- [F1-08] Efí Developers — Credenciais, certificado e autorização (API Pix) — https://dev.efipay.com.br/en/docs/api-pix/credenciais/ — acessado em 2026-12-09
- [F1-09] Efí — Tarifas — https://sejaefi.com.br/tarifas — acessado em 2026-12-09
- [F1-10] PagBank Developers — Connect e Connect Authorization — https://developer.pagbank.com.br/docs/connect ; https://developer.pagbank.com.br/docs/connect-authorization — acessado em 2026-12-09
- [F1-11] Exemplo de integração pública (Pix com `payer.identification`) — https://github.com/TriCod3x/ArtesanatoPiaui/pull/6 — acessado em 2026-12-09 **[Relato]**
- [F1-12] Mercado Pago Developers — Pix na API de pagamentos, no Payment Brick e na API de Orders — https://www.mercadopago.com.br/developers/pt/docs/checkout-api-payments/integration-configuration/integrate-pix ; https://www.mercadopago.com.br/developers/pt/docs/checkout-bricks/payment-brick/payment-submission/pix ; https://www.mercadopago.com.br/developers/en/docs/checkout-api-orders/payment-integration/pix — acessado em 2026-12-09
- [F1-13] Mercado Pago Developers — Validação do `x-signature` — https://www.mercadopago.com.br/developers/en/docs/wallet-connect/notifications ; https://www.mercadopago.com.co/developers/en/docs/checkout-api-orders/optional-notifications — acessado em 2026-12-09

---

## Parte 2 — Cobrança da assinatura das lojas

Objetivo: a Fase 15 (H91 a H94, Q-05). Aqui quem recebe é o dono do Lancheiro. É preciso mensalidade recorrente com Pix, boleto e cartão, aviso de vencimento, inadimplência e webhooks para bloquear ou liberar a loja.

### 2.1 Recomendação

**Asaas.** Certeza: **alta** para o encaixe; **média** para as taxas de cartão, que vêm de terceiros porque a página oficial abriu cortada.

Motivo:
- **Início:** dá para começar com conta de pessoa física e o sandbox é grátis. Não há mensalidade. **[Fato]** [F2-01]
- **Recorrência:** a assinatura pronta gera as cobranças sozinha e manda os avisos de vencimento. Os webhooks dizem o que foi pago e o que venceu. **[Fato]** [F2-03]
- **Pix Automático:** sai pela mesma API. **[Fato]** [F2-02]
- **Nota fiscal:** quando houver CNPJ, a NFS-e da mensalidade sai automaticamente, por R$ 0,49 cada. Isso resolve a nota fiscal da Parte 4C sem outro fornecedor. **[Fato]** [F2-04]

Principal risco: o Pix Automático só recebe para pessoa jurídica. Isso é regra do Banco Central, não do Asaas. **[Fato]** [F2-05]. Enquanto você for pessoa física, a assinatura usa Pix comum (QR novo a cada mês), boleto e cartão.

Combinação recomendada: **Mercado Pago para o Pix das lojas (Parte 1) e Asaas para a sua assinatura.** O mesmo fornecedor nas duas partes não traz vantagem técnica, porque são contas e fluxos diferentes. Na Parte 1 o dinheiro é da loja; aqui o dinheiro é seu. E cada fornecedor ganha onde é mais forte. Certeza **alta**.

### 2.2 Tabela comparativa

Custo calculado para uma mensalidade de R$ 99, só com as taxas encontradas.

| Fornecedor | Pix | Boleto | Cartão de crédito | Mensalidade da conta | Custo de R$ 99 (Pix / boleto / cartão) | Pix Automático | Começa como PF? | Emite NFS-e junto? | Sandbox grátis |
|---|---|---|---|---|---|---|---|---|---|
| Asaas | R$ 2,15; R$ 1,08 nos 3 primeiros meses [F2-01] **[Fato]** | R$ 2,15; R$ 1,08 nos 3 primeiros meses [F2-01] **[Fato]** | 2,99% + R$ 0,49 à vista, recebe em 32 dias [F2-06] **[Relato]** | Zero [F2-01] | R$ 2,15 / R$ 2,15 / R$ 3,45 | Sim, por API; jornada 3 [F2-02] | Sim (Pix Automático e NFS-e só com CNPJ) | Sim, R$ 0,49 por nota, só para PJ [F2-04] | Sim |
| Stripe (Brasil) | 1,19% [F2-07] | R$ 3,45 [F2-07] | 3,99% + R$ 0,39 [F2-07] | Zero; Billing cobra 0,7% do volume da assinatura [F2-07] | R$ 1,87 / R$ 4,14 / R$ 5,03 | Não encontrei | Não confirmei | Não | Sim |
| Mercado Pago (assinaturas) | A página lista Pix, boleto e cartão [F2-08] | Idem | Idem | Não encontrei | Não calculado: a tabela oficial bloqueou o acesso | O blog oficial cita Pix Automático [F2-08] | Sim | Não | Sim |
| Vindi | 0,95% (mínimo R$ 1,60) + R$ 0,39 [F2-09] **[Relato]** | R$ 2,99 + R$ 0,39 [F2-09] **[Relato]** | A partir de 2,75% + R$ 0,39 [F2-09] **[Relato]** | R$ 299 a R$ 1.119 por mês [F2-09] **[Relato]** | Mensalidade inviável no início | Sim, sem preço público | Não confirmei | Não confirmei | Não confirmei |
| Iugu | 0,99% [F2-09] **[Relato]** | R$ 2,19 [F2-09] **[Relato]** | 3,34% + R$ 0,40 [F2-09] **[Relato]** | R$ 149 por mês, ou "sob consulta"; as fontes divergem [F2-09] | Mensalidade inviável no início | Não confirmei | Não confirmei | Não confirmei | Não confirmei |
| Efí | 1,19% [F1-09] | R$ 3,45 [F1-09] | 3,49% à vista [F1-09] | Zero [F1-09] | R$ 1,18 / R$ 3,45 / R$ 3,46 | O SDK oficial anuncia Pix Automático [F2-10] | Não confirmei | Não confirmei | Sim |
| Pagar.me | Não encontrei preço oficial | — | Terceiros citam R$ 41,90 de custo numa assinatura de R$ 1.000 [F2-06] **[Relato]** | Não encontrei | — | Não confirmei | Não | Não | Não confirmei |

Leitura: com mensalidade de R$ 99, Stripe e Efí saem um pouco mais baratos no Pix. O Asaas ganha no conjunto: aceita pessoa física, emite NFS-e e tem régua de aviso e Pix Automático na mesma API. A diferença é de cerca de R$ 1 por loja por mês.

### 2.3 Pix Automático (Banco Central)

- **O que é:** o cliente autoriza uma vez e as cobranças seguintes são debitadas sem nova confirmação. Funciona como débito automático, só que pelo Pix. **[Fato]** [F2-05]
- **Datas:** está no ar desde 16/06/2025. Desde 13/10/2025 todo banco com conta transacional é obrigado a oferecer o pagamento. **[Fato]** [F2-05] (Resolução BCB nº 402/2024; o cronograma vem do Voto 113/2024 e do guia de implementação).
- **Quem pode receber:** só pessoa jurídica. Oferecer o recebimento é opcional para o banco. **[Fato]** [F2-05]
- **No Asaas:**
  - Funciona pela "jornada 3": o cliente lê um QR, paga a primeira mensalidade e a autorização fica ativa. **[Fato]** [F2-02]
  - Com `paymentCreationMode: SUBSCRIPTION`, o Asaas cria as cobranças seguintes sozinho. **[Fato]** [F2-02]
  - Há retentativa da cobrança não paga, quando a autorização permite. **[Fato]** [F2-02]
- **Preço do Pix Automático no Asaas:** não encontrei.

### 2.4 Como fica no sistema

1. A loja nova começa no teste grátis da H92. Ao escolher o plano, o sistema cria o cliente (`POST /v3/customers`) e a assinatura (`POST /v3/subscriptions`) no Asaas. A chave de API é sua, fica no `.env` do servidor e nunca na tabela de loja.
2. O lojista escolhe Pix, boleto ou cartão na página de pagamento do próprio Asaas. O Lancheiro não toca no número do cartão.
3. O webhook marca a loja: pagamento confirmado deixa "em dia"; cobrança vencida deixa "em atraso". Depois da tolerância configurada (por exemplo, 7 dias), a loja fica "suspensa" (H93). O PDV continua vendendo por alguns dias, para não parar a lanchonete no pico, mas a retaguarda mostra o aviso.
4. O webhook é conferido pelo token cadastrado nele. O sistema também consulta a cobrança pela API antes de mudar o estado da loja. Certeza **média** quanto ao nome do cabeçalho: confirmar no sandbox.
5. Com CNPJ, liga-se a emissão automática de NFS-e na assinatura (Parte 4C).

### 2.5 Passo a passo para abrir a conta de teste (grátis)

1. Entre em sandbox.asaas.com e crie a conta de teste com o seu CPF. É separada da conta real e não movimenta dinheiro.
2. No menu do usuário, abra "Integrações" e gere a chave de API do sandbox. Guarde no `.env` como `ASAAS_API_KEY`, fora do Git.
3. Na mesma área, cadastre o webhook com a URL do Lancheiro e um token de autenticação seu.
4. Use a URL base `https://api-sandbox.asaas.com/v3`. Crie um cliente e uma assinatura e simule o pagamento pelo painel do sandbox.
5. Em produção, a conta real só é aberta quando a primeira loja for pagar. Abrir a conta é grátis.

### Não confirmado e onde perguntar

- Taxa oficial do cartão no Asaas: a página oficial abriu cortada. Confira logado ou na página asaas.com/cobranca-cartao.
- Preço do Pix Automático no Asaas: pergunte ao suporte ou veja no painel.
- Nome do cabeçalho de autenticação do webhook do Asaas: teste no sandbox.
- Se a Stripe abre conta brasileira para pessoa física: veja stripe.com/br.
- Se a assinatura do Mercado Pago aceita Pix e boleto pela API ou só pela página dele: veja a referência `/preapproval`.

### Fontes

- [F2-01] Asaas — Preços e taxas — https://www.asaas.com/precos-e-taxas ; Pix PJ — https://www.asaas.com/pix-asaas — acessado em 2026-12-09
- [F2-02] Asaas Docs — Pix Automático, implementação e diferença para assinaturas — https://docs.asaas.com/docs/pix-automatico ; https://docs.asaas.com/docs/pix-automatico-implementacao ; https://docs.asaas.com/docs/diferen%C3%A7a-entre-pix-autom%C3%A1tico-e-assinaturas-1 — acessado em 2026-12-09
- [F2-03] Asaas Docs — Assinaturas — https://docs.asaas.com/docs/assinaturas ; https://docs.asaas.com/reference/criar-nova-assinatura — acessado em 2026-12-09
- [F2-04] Asaas — Nota fiscal — https://www.asaas.com/nota-fiscal ; Docs — Emitindo notas fiscais de serviço — https://docs.asaas.com/docs/emitindo-notas-fiscais-de-servico ; Ajuda — emissão automática em assinatura — https://central.ajuda.asaas.com/hc/pt-br/articles/54589317488283 — acessado em 2026-12-09
- [F2-05] Banco Central — Guia de implementação do Pix Automático v1.3 — https://liftchallenge.bcb.gov.br/content/estabilidadefinanceira/pix/automatico/guia_pix_automatico.pdf ; Voto 113/2024–BCB — https://normativos.bcb.gov.br/Votos/BCB/2024113/Voto_do_BC_113_2024.pdf ; resumo de terceiros (Celcoin) — https://celcoin.com.br/articles/pix-automatico-banco-central/ — acessado em 2026-12-09
- [F2-06] Taxas de cartão do Asaas e comparação com o Pagar.me (terceiros) — https://nacao.digital/blog/gateway-de-pagamento/ ; https://heropay.ai/compare/pagarme-vs-asaas — acessado em 2026-12-09 **[Relato]**
- [F2-07] Stripe — Preços no Brasil — https://stripe.com/br/pricing — acessado em 2026-12-09
- [F2-08] Mercado Pago Developers — Assinaturas, visão geral — https://www.mercadopago.com.br/developers/pt/docs/subscriptions/overview ; blog oficial Pix Automático — https://www.mercadopago.com.br/blog/pix-automatico-assinaturas-contas-recorrentes — acessado em 2026-12-09
- [F2-09] Taxas de Vindi e Iugu (terceiros) — https://nacao.digital/blog/como-escolher-gateway-de-pagamento/ ; https://mindconsulting.com.br/2026/12/melhor-gateway-pagamento-pix-2026/ — acessado em 2026-12-09 **[Relato]**
- [F2-10] Efí — SDK PHP oficial (Pix Automático) — https://github.com/efipay/sdk-php-apis-efi — acessado em 2026-12-09

---

## Parte 3 — Nota fiscal de consumidor (NFC-e) por API

Objetivo: a Fase 13 (H78 a H83, Q-03). O sistema emite a NFC-e (modelo 65) em nome de cada loja.

### 3.1 Recomendação

**Focus NFe, no plano Retail+, contratado pela plataforma (modelo de revenda), atrás do adaptador fiscal. Depois, o emissor próprio direto na SEFAZ, quando o volume justificar.** Certeza: **média**.

Motivo:
- É o único fornecedor com preço público por NFC-e, em página oficial. **[Fato]** [F3-01]
- Tem API de empresas: a plataforma cadastra cada loja com certificado A1, CSC e inscrição estadual, e recebe um token de emissão só daquela loja. **[Relato com código público]** [F3-02]
- Tem ambiente de homologação com a mesma API. **[Fato]** [F3-03]
- Tem modo de emissão offline. **[Fato]** [F3-04]
- O teste é grátis por 30 dias. **[Fato]** [F3-01]

Principal risco: **o custo por loja.** Com 1.500 NFC-e por mês, a nota custa cerca de R$ 98 por loja por mês no Retail+ (tabela 3.3). Isso equivale a uma mensalidade inteira. O preço do plano do Lancheiro precisa embutir esse custo. Por isso o emissor próprio entra no plano (passo P-17): a SEFAZ não cobra por nota, e só ele resolve de verdade a contingência sem internet (3.5).

### 3.2 Tabela comparativa

| Fornecedor | Modelo de preço | Preço público oficial? | NFC-e | API para cadastrar cada loja (revenda) | Homologação | Contingência offline | Teste grátis |
|---|---|---|---|---|---|---|---|
| Focus NFe | Plano mensal + nota excedente | Sim [F3-01] | Retail: R$ 62,90 com 500 NFC-e e R$ 0,055 a excedente, 1 CNPJ. Retail+: R$ 657,90 com 9.000 NFC-e e R$ 0,065 a excedente, CNPJ ilimitado [F3-01] | Sim, `POST /v2/empresas`, com certificado em base64 e senha [F3-02] | Sim, mesma API [F3-03] | `forma_emissao=offline`, com número, série e código único [F3-04] | 30 dias [F3-01] |
| Nuvem Fiscal | Plano por faixa | Não consegui abrir: o domínio não resolveu daqui | Não confirmei | Sim, segundo terceiros [F3-05] **[Relato]** | Não confirmei | Não confirmei | Terceiros divergem: plano grátis limitado ou teste de 15 dias [F3-05] **[Relato]** |
| PlugNotas (TecnoSpeed) | Contrato de software house, preço sob consulta, franquia mínima [F3-06] **[Relato]** | Não | Sim | Sim, white label | Sim | "NeverStop" (emissão offline) [F3-06] **[Relato]** | Não |
| NFE.io | Pacote mensal | Não, para NFC-e | R$ 220 com 2.000 NFC-e [F3-07] **[Relato]** | Sim | Sim | Contingência automática [F3-07] **[Relato]** | Não confirmei |
| Webmania | Plano mensal | Sim [F3-08] | Emissor a partir de R$ 249,90 (1 CNPJ, 500 notas, R$ 0,99 a excedente). Business a partir de R$ 599,90 com vários CNPJs [F3-08] | Só no Business, aparentemente [F3-08] | Sim | EPEC citado para SP [F3-08] | Não confirmei |
| Emissor próprio (direto na SEFAZ) | Sem custo por nota; só o desenvolvimento | — | Sim | Não precisa | A SEFAZ tem homologação grátis, mas exige CNPJ, IE credenciada e A1 da loja | Total: o próprio sistema gera e assina | Sim |

### 3.3 Custo para 10, 100 e 500 lojas (1.500 NFC-e por loja por mês)

Só com os preços oficiais da Focus NFe [F3-01]:

| Lojas | Notas por mês | Cada loja no Retail (R$ 62,90 + 1.000 × R$ 0,055 = R$ 117,90 por loja) | Plataforma no Retail+ (R$ 657,90 + excedente × R$ 0,065) | Retail+ por loja |
|---|---|---|---|---|
| 10 | 15.000 | R$ 1.179,00 | 657,90 + 6.000 × 0,065 = **R$ 1.047,90** | R$ 104,79 |
| 100 | 150.000 | R$ 11.790,00 | 657,90 + 141.000 × 0,065 = **R$ 9.822,90** | R$ 98,23 |
| 500 | 750.000 | R$ 58.950,00 | 657,90 + 741.000 × 0,065 = **R$ 48.822,90** | R$ 97,65 |

- Acima de 50 mil notas por mês, a Focus indica o plano Enterprise, com preço "consulte" [F3-01]. Com 100 lojas já vale negociar.
- Com 1 a 5 lojas, o Retail por loja (R$ 117,90) é mais barato que o Retail+ (R$ 657,90 fixo). **Começar no Retail, uma assinatura Focus por loja, paga pela plataforma.**

### 3.4 Quem contrata, certificado A1 e CSC

- **Quem contrata: a plataforma.** A conta Focus é sua (revenda) e o custo entra no preço do plano. Isso não quebra a regra 1, que trata do dinheiro da venda. O lojista não precisa abrir conta em fornecedor fiscal, o que cumpre a regra 3.
- **Certificado A1:**
  - O lojista compra o certificado no CNPJ da loja, com a senha que ele mesmo escolhe. É a "credencial que o próprio lojista gera" da regra 2.
  - O fluxo: o Proprietário envia o arquivo .pfx e a senha na tela Fiscal. O servidor repassa à Focus (`arquivo_certificado_base64`, `senha_certificado`) e guarda só a data de validade e o titular. A senha não fica gravada no Lancheiro.
  - Exceção: o emissor próprio e a contingência assinada no servidor precisam guardar o A1 cifrado. Nesse caso, uma chave por loja, auditoria e e-mail aos proprietários (RN-16), como a chave Pix (D-23).
- **CSC:** o lojista gera o CSC no portal da SEFAZ (passo a passo na Parte 4A). Na tela Fiscal ele informa o identificador e o código; o servidor repassa à Focus e guarda cifrado.
- **Aviso de vencimento:** o certificado vence em 12 meses. O sistema avisa 30, 15 e 1 dia antes. Sem certificado válido, a emissão para.

### 3.5 Contingência offline: o ponto difícil

- A NFC-e offline (`tpEmis=9`) precisa sair impressa na hora da venda, com QR Code. No QR v2, a contingência leva a data, o valor, o `digVal` (digest do XML) e o hash com o CSC [F4A-20] [F4A-22]. Em SP, a nota é transmitida até o fim do primeiro dia útil seguinte (Parte 4A).
- O `digVal` depende do XML exato. Se o PDV está sem internet, ele não chama a Focus, então o próprio aparelho tem de montar o XML. O modo `offline` da Focus pede número, série e código único [F3-04], mas não encontrei como garantir que o XML montado por ela no envio tenha o mesmo digest do DANFE impresso no aparelho. **Não confirmado: pergunte ao suporte da Focus.**
- **Caminho recomendado.** O PDV já funciona sem internet (D-07).
  - Sem internet, o PDV monta o XML da NFC-e, calcula o digest e o QR v2 com o CSC e imprime o DANFE com "EMITIDA EM CONTINGÊNCIA". O cálculo do digest é SHA-1 e não precisa do A1.
  - Quando volta a internet, o servidor assina o mesmo XML com o A1 e transmite.
  - Isso exige o mesmo gerador de XML do emissor próprio, mais um motivo para o P-17.
  - A Parte 4A marca com certeza **baixa** se assinar depois é aceito (ponto 9 da lista da 4A). Até o contador confirmar, a alternativa segura é o agente local da loja (o mesmo binário do agente de impressão, D-12/D-16) guardar o A1 e assinar na hora.
- **No piloto em SP:** sem internet, o PDV vende e enfileira. A NFC-e sai assim que a conexão volta, e o sistema mostra o alerta "nota pendente". Isso é risco da loja e tem de ser comunicado a ela. Certeza **média** quanto à aceitação na prática; o certo pela norma é a contingência offline.

### 3.6 Cobertura por estado

- A NFC-e tem leiaute nacional (Ajuste SINIEF 19/16) e todas as UFs usam NFC-e em 2026 (Parte 4B). A Focus emite em todas as UFs com a mesma API. **[Relato]**
- As exceções não são da API, são de regra estadual. Ficam na configuração por UF (Parte 4B, 3.2):
  - vínculo do pagamento em RS, MT, GO, CE, PB e PE;
  - credenciamento do software em SC, PA e PR.

### 3.7 Como fica no sistema

1. **Cadastrar a loja emitente:** `POST /v2/empresas` com o token de revenda, os dados da loja, o regime, o certificado e o CSC. O token de emissão da loja fica cifrado e isolado por RLS.
2. **Emitir:** `POST /v2/nfce` com o token da loja, chamado pela fila depois que a venda é paga. A chave da venda serve de referência, então reenviar não duplica a nota.
3. **Consultar, cancelar** (em até 30 minutos em SP) **e inutilizar números.**
4. **Contingência:** como descrito em 3.5.
5. **DANFE:** o agente de impressão imprime o DANFE NFC-e em 58 ou 80 mm com o QR Code (a impressão do QR já existe, H101).
6. **Provedor falso nos testes** (D-06), com as mesmas respostas da Focus.

### 3.8 Passo a passo para abrir a conta de teste

1. Crie a conta em focusnfe.com.br (cadastro grátis, 30 dias de teste no plano). **Deixe para quando houver loja piloto:** a homologação da SEFAZ exige CNPJ com IE credenciada e certificado A1 válido. Sem loja piloto, os 30 dias se perdem.
2. No painel, pegue o token principal (revenda) de homologação e guarde no `.env`.
3. Cadastre a loja piloto pela API de empresas, com o A1 e o CSC de homologação dela.
4. Emita, consulte e cancele NFC-e de teste em `https://homologacao.focusnfe.com.br/v2`. Nota de homologação não tem valor fiscal [F3-03].
5. **Gasto previsto:** zero no teste. Na produção, R$ 62,90 por mês por loja no plano Retail. O certificado A1 é pago pela loja.
6. **Até lá:** o desenvolvimento segue com o provedor falso (H13) e com a validação do XML pelos esquemas oficiais (XSD), grátis.

### 3.9 NFS-e (a nota da sua assinatura)

A Focus também emite NFS-e, inclusive pelo padrão nacional [F3-01]. Para a sua mensalidade, porém, o Asaas emite a NFS-e junto com a cobrança, por R$ 0,49 (Parte 2). Use o Asaas e não contrate a Focus para isso.

### Não confirmado e onde perguntar

- Se a homologação da Focus é grátis fora do teste de 30 dias, e se exige um plano por CNPJ em homologação: pergunte em suporte@focusnfe.com.br.
- Como o modo `offline` da Focus garante o mesmo XML (e o mesmo digest) do DANFE impresso no aparelho: suporte da Focus.
- Preços da Nuvem Fiscal: o domínio não abriu daqui. Confira em nuvemfiscal.com.br.
- Preço da PlugNotas: só com o comercial da TecnoSpeed.
- Nomes exatos dos campos de CSC na API de empresas da Focus: confira em doc.focusnfe.com.br.

### Fontes

- [F3-01] Focus NFe — Preços — https://focusnfe.com.br/precos/ — acessado em 2026-12-09
- [F3-02] API de empresas da Focus NFe (revenda), descrita em código público — https://github.com/invoicerr-app/invoicerr/issues/908 ; https://github.com/Ei-buddy/ei-buddy/pull/450 ; https://root.packagist.org/packages/caiquebispo/focus-nfe — acessado em 2026-12-09 **[Relato]**
- [F3-03] Focus NFe — Ambientes de homologação e produção — https://doc.focusnfe.com.br/reference/ambiente — acessado em 2026-12-09
- [F3-04] Focus NFe — Emitir NFC-e — https://doc.focusnfe.com.br/reference/emitir_nfce — acessado em 2026-12-09
- [F3-05] Nuvem Fiscal segundo um concorrente (Notaas) — https://www.notaas.com.br/blog/post/nuvem-fiscal-api-precos-planos-alternativa-comparativo-notaas-2026/ — acessado em 2026-12-09 **[Relato]**
- [F3-06] PlugNotas (TecnoSpeed) — https://tecnospeed.com.br/en/plugdfe/plugnotas/ ; preço segundo um concorrente — https://www.notaas.com.br/blog/post/plugnotas-api-preco-tecnospeed-alternativa-comparativo-notaas-erp-software-house-2026/ — acessado em 2026-12-09
- [F3-07] NFE.io segundo terceiros — https://fiscalapi.com.br/comparar/apis-emissao-nfse-nacional/ ; https://nfe.io/docs/emissao-nfe-nfce-processamento-resiliencia-e-contingencia/ — acessado em 2026-12-09 **[Relato]**
- [F3-08] Webmania — Planos — https://webmania.com.br/planos/ ; plugin WooCommerce (detalhe dos planos) — https://wordpress.org/plugins/nota-fiscal-eletronica-woocommerce/ — acessado em 2026-12-09

---

## Parte 4A — Parecer contábil e fiscal para as lojas clientes em São Paulo

Data de referência: 09/12/2026. Escopo: lanchonetes e hamburguerias com estabelecimento no Estado de São Paulo, enquadradas como MEI ou Simples Nacional (CRT 4 e CRT 1). O regime normal (CRT 3) aparece só como observação. As marcações **[Fato]**, **[Relato]** e **[Opinião]** seguem as regras comuns da pesquisa, e cada conclusão leva o grau de certeza.

Algumas premissas do pedido estavam erradas e foram corrigidas com a norma real:

- Não existe "Portaria SRE 113/2024" sobre o fim do SAT. As normas reais são a **Portaria SRE 79/2024**, que encerrou o SAT, e a **Portaria SRE 40/2024**, que regula a NFC-e em SP [F4A-02][F4A-03].
- O art. 313-W do RICMS/SP não trata de bebidas. Ele cobre "produtos da indústria alimentícia" (Anexo XVI da Portaria CAT 68/2019). A ST de refrigerante, água e cerveja está no **art. 293** (Anexo III). As bebidas alcoólicas, exceto cerveja e chope, ficavam no art. 313-C, e esse anexo foi revogado em 01/01/2026 [F4A-16].
- O CEST 03.007.00 não é de refrigerante. Ele é de "água aromatizada artificialmente" e saiu da ST em 01/07/2026. Refrigerante usa 03.010.00, 03.010.01, 03.010.02 ou 03.011.00 [F4A-16].
- Não encontrei nenhum "Convênio ICMS 105/2025" que obrigue a vincular a maquininha (POS) à nota. O que existe é nacional: a NT 2026.006 e o Informe Técnico 2026.001, que tratam de vinculação de pagamento para o split payment (item 8).

---

### 1. Documento fiscal de venda ao consumidor em SP hoje

**Conclusão: em SP, o documento de venda ao consumidor é a NFC-e (modelo 65). Uma loja nova deve usar NFC-e, e só NFC-e, no balcão e no delivery. Certeza: alta.**

- **[Fato]** A Portaria SRE 79/2024, de 31/10/2024 (DOE 01/11/2024), incluiu dois artigos na Portaria CAT 147/2012 [F4A-02]:
  - o art. 34-C proíbe ativar novos equipamentos SAT, salvo para estabelecimentos que já usavam SAT e filiais do mesmo CNPJ-base;
  - o art. 34-D proíbe emitir CF-e-SAT a partir de **01/01/2026**.
- **[Fato]** O portal da NFC-e da SEFAZ-SP diz que "a emissão de NFC-e passa a ser obrigatória a partir de 01/01/2026 para todo o varejo paulista". Diz também que a NFC-e substitui o CF-e-SAT (mod. 59), a Nota Fiscal de Venda a Consumidor (mod. 2) e a versão online dela (mod. 56) [F4A-01].
- **[Fato]** A Portaria SRE 40/2024 (DOE 10/07/2024) regula a NFC-e e o DANFE-NFC-e em SP e revogou a Portaria CAT 12/2015 [F4A-03]. Ela trata de:
  - credenciamento prévio por estabelecimento (art. 2º);
  - contingência (art. 6º);
  - substituição da impressão do DANFE por envio eletrônico ou consulta no Nota Fiscal Paulista, com concordância do consumidor (art. 5º, § 1º).
- **[Fato]** A Portaria SRE 53/2026 (DOE 03/11/2026) incluiu o art. 1º-A na SRE 40/2024. Desde 05/10/2026, nas hipóteses do Ajuste SINIEF 23/26, a loja deve emitir **NF-e modelo 55** em vez de NFC-e. O Ajuste 23/26 cobre a venda a adquirente que vai aproveitar crédito de ICMS. A mesma portaria revoga, a partir de **14/12/2026**, a Portaria CAT 106/2015, que permitia juntar NFC-e de um mesmo cliente com CNPJ numa NF-e periódica [F4A-05][F4A-06].
- **[Relato]** Cronograma intermediário segundo fontes secundárias:
  - novembro de 2024: fim da ativação de novos SAT;
  - 31/12/2025: último dia de CF-e-SAT;
  - 01/01/2026: NFC-e obrigatória.

  A Portaria SRE 37/2025 revogou os gatilhos de faturamento que obrigavam ao SAT, com efeito em 01/01/2026 [F4A-36].
- **[Fato]** Mudanças recentes no ambiente SP [F4A-01][F4A-04]:
  - desde 01/11/2026, o pedido de inutilização de numeração da NFC-e não se aplica mais a SP (Ajuste SINIEF 38/26, que acrescentou o § 6º à cláusula 16ª do Ajuste SINIEF 19/16). A SEFAZ-SP orienta não pedir inutilização quando houver salto de número;
  - o protocolo de autorização passou a ter 17 posições (NT 2025.002), com produção prevista para 05/10/2026.

**O que uma loja nova deve usar:** NFC-e modelo 65 para toda venda a consumidor final dentro de SP, presencial ou com entrega. A NF-e modelo 55 fica só para dois casos: comprador contribuinte que vai creditar ICMS (art. 1º-A da SRE 40/2024) e devoluções ou entradas (item 7). SAT não é opção.

---

### 2. Quem é obrigado a emitir

**Simples Nacional (ME/EPP): é obrigado a emitir NFC-e em toda venda ao consumidor em SP. Certeza: alta.**
- **[Fato]** O optante do Simples deve emitir documento fiscal (LC 123/2006, art. 26, I). Em SP, o único documento de varejo aceito desde 01/01/2026 é a NFC-e [F4A-01][F4A-02].

**MEI: hoje (até 31/12/2026) não é obrigado a emitir nota para consumidor pessoa física. Pode emitir NFC-e por opção. A partir de 01/01/2027 a regra muda. Certeza: alta para 2026, média para 2027.**
- **[Fato] Regra vigente até 31/12/2026.** O art. 106 da Resolução CGSN 140/2018, combinado com o art. 26, § 1º, da LC 123/2006, dispensa o MEI de documento fiscal em dois casos: venda a consumidor final pessoa física e venda a CNPJ que emita nota de entrada. A SEFAZ-SP confirmou isso na Resposta à Consulta 24248/2021 [F4A-12]. A mesma resposta diz que o MEI pode emitir NF-e ou NFC-e por opção, inclusive para pessoa física. A NFC-e serve para venda a não contribuinte com retirada no balcão ou entrega em domicílio em SP (RICMS/SP, art. 212-O, § 8º).
- **[Fato]** A Portaria SRE 80/2025, art. 5º, diz: "Não se aplica a obrigatoriedade de emissão da NF-e ao Microempreendedor Individual - MEI" [F4A-13].
- **[Fato] Regra a partir de 01/01/2027.** A Resolução CGSN 190/2026 deu nova redação ao art. 106: "O MEI deverá emitir os documentos fiscais nas vendas e nas prestações de serviços realizadas". Ela revogou os incisos I e II do caput, o inciso III do § 1º e o § 2º do art. 106, que eram as dispensas. Efeitos a partir de 01/01/2027 (art. 9º) [F4A-08]. Outros pontos:
  - o novo art. 106-B manda o MEI usar, "preferencialmente e sem custos", a Nota Fiscal Fácil (NFF) nas operações com mercadorias;
  - o novo § 1º, V, dispensa o MEI de destacar IBS e CBS.
- **[Fato] Válvulas criadas depois para venda a pessoa física sem CNPJ** (efeitos a partir de 01/01/2027):
  - a Resolução CGSN 195/2026 criou o art. 106-C: a DASN-Simei "poderá ser utilizada como documento fiscal eletrônico" nessas vendas [F4A-10];
  - a Resolução CGSN 196/2026 incluiu o parágrafo único do art. 106-C: o MEI pode emitir um documento fiscal mensal consolidado até o último dia do mês, sem identificar cada comprador [F4A-11].
- **[Relato]** Fontes secundárias dizem que ainda não há procedimento operacional para a DASN-Simei funcionar como documento fiscal [F4A-11].

**Situações em que o MEI não precisa emitir:**
- Até 31/12/2026: venda a consumidor final pessoa física, e venda a CNPJ que emita nota fiscal de entrada (art. 106, II, "a", da Res. CGSN 140, redação vigente) [F4A-12].
- A partir de 01/01/2027: a nota individual por venda a pessoa física deixa de ser obrigatória se o MEI usar a DASN-Simei como documento (art. 106-C) ou a nota mensal consolidada (parágrafo único do art. 106-C). Venda a CNPJ exige nota individual.

**Recomendação para o produto:**
- Para MEI, deixar a NFC-e **opcional** e desligada por padrão, com aviso: "Venda a CNPJ exige nota".
- A partir de 2027, oferecer o relatório mensal consolidado de vendas a pessoa física. Ele serve para a nota mensal consolidada e para conferir a DASN-Simei.
- Motivo: o MEI típico de lanchonete não tem certificado nem credenciamento, e a lei lhe dá alternativa sem nota por venda.

---

### 3. O que a loja precisa ter para emitir (guia pronto para o sistema)

Ordem obrigatória: **CNPJ → Inscrição Estadual → certificado e-CNPJ A1 → credenciamento NFC-e → CSC → teste em homologação → produção.**

| Passo | Como fazer em SP (linguagem do guia) | Link | Custo | Prazo | Certeza |
|---|---|---|---|---|---|
| 1. Inscrição Estadual (IE) | **MEI:** peça a IE no Portal do Empreendedor, na opção de alteração ou abertura da inscrição estadual. **ME/EPP:** a IE é pedida no Redesim, no mesmo fluxo de abertura da empresa. Se a SEFAZ pedir documentos, envie pelo SIPET. Lanchonete (CNAE 5611-2/03) é atividade de ICMS, então precisa de IE. | gov.br/mei; servicos.sp.gov.br (carta "Cadastro de Contribuintes de ICMS") | Gratuito [F4A-14] | A SEFAZ não informa prazo [F4A-14] | Alta (canal e custo); prazo não confirmado |
| 2. Certificado e-CNPJ A1 | Compre o "e-CNPJ A1" (arquivo .pfx, validade de 12 meses) numa autoridade certificadora. Valide por videoconferência ou presencialmente. O A1 é instalado no computador. Para o Lancheiro, o próprio lojista envia o arquivo e a senha. | correios.com.br > Certificado Digital | Correios: **a partir de R$ 197,00** por 12 meses (página oficial) [F4A-15]. Revendedores anunciam valores menores, mas não são página oficial. | Não encontrei prazo oficial. [Relato] revendedores dizem cerca de 10 minutos após a videoconferência. | Alta (preço Correios); prazo baixo |
| 3. Credenciamento NFC-e | Entre no portal da NFC-e da SEFAZ-SP com o certificado e abra o menu **Credenciamento**. Faça o credenciamento em homologação (teste) e em produção. É **um credenciamento por estabelecimento**. A loja passa a poder emitir quando é habilitada em produção. | portal.fazenda.sp.gov.br/servicos/nfce | Não encontrei taxa; a norma não prevê taxa | Não encontrei prazo oficial; [Relato] habilitação imediata no portal | Alta (regra, Portaria SRE 40/2024, art. 2º) [F4A-03]; custo e prazo médio |
| 4. CSC (código de segurança) | No mesmo portal, depois do credenciamento, use o menu **"Gerenciar Cód Segurança"**. Anote o CSC e o ID do CSC e cole no Lancheiro. Homologação e produção têm CSC diferentes. | portal.fazenda.sp.gov.br/servicos/nfce | Gratuito (não há taxa prevista) | Imediato [Relato] | Alta (caminho) [F4A-01]; prazo médio |
| 5. Teste | Emita algumas notas em homologação. Elas não têm valor jurídico. Depois troque para produção. | — | — | — | Alta |

Observações para o guia:

- **[Fato]** A assinatura da NFC-e deve usar certificado do próprio contribuinte, com o CNPJ de qualquer estabelecimento dele. É a cláusula 1ª, § 1º-A, I, do Ajuste SINIEF 19/16, na redação do Ajuste 19/24, vigente desde 09/07/2024 [F4A-04]. Por isso o Lancheiro **não pode assinar com certificado próprio da plataforma**. Ele precisa guardar o A1 de cada loja, cifrado.
  - Aviso para o dono: isso é custódia de credencial do lojista. A credencial é gerada e enviada pelo próprio lojista, então se encaixa na exceção da regra 2 ("credencial que o próprio lojista gera"). Mesmo assim, é dado sensível, e a responsabilidade de segurança é grande.
  - Alternativa: certificado em nuvem (A3 em nuvem com assinatura remota autorizada pelo lojista). Não avaliei a API dessas nuvens.
- **[Relato]** A NT 2025.001 criou o QR Code versão 3. Na emissão normal ele não usa CSC; em contingência, usa uma assinatura de campos do QR Code. A adoção é opcional e o fim do CSC está "sem data". Enquanto o sistema gerar QR Code v2, o CSC continua necessário [F4A-32]. A MOC atual já valida o QR Code v3, inclusive a assinatura em contingência [F4A-20].
- O MEI só precisa dos passos 1 a 5 se quiser emitir NFC-e (item 2).

---

### 4. Cadastro fiscal do produto

#### 4.1 Campos obrigatórios na NFC-e (por item)

**[Fato]** Fonte: MOC Anexo I, leiaute e regras de validação, atualizado até a NT 2026.011 [F4A-20][F4A-21].

| Campo | Regra | Certeza |
|---|---|---|
| `cEAN` / `cEANTrib` (GTIN) | GTIN real se o produto tiver código de barras. Se não tiver, o literal **"SEM GTIN"**. Para CRT 4 (MEI), o campo pode ficar vazio (regra I03-30). Se o GTIN começar com 789 ou 790, o NCM tem de bater com o Cadastro Centralizado de GTIN (CCG), sob pena da rejeição 891. | Alta |
| `NCM` | 8 dígitos e precisa existir na tabela (rejeição 778). **MEI (CRT 4) em operação interna pode informar "00000000"**, conforme o Ajuste SINIEF 33/2022 (regra I05-10, obs. 4). "00" só vale para item de serviço com ISSQN. | Alta |
| `CEST` | Obrigatório em item com ST (CSOSN 500). A validação automática (N23-10) só existe no modelo 55, mas a obrigação vem do Convênio ICMS 142/18. | Alta (obrigação); média (validação na NFC-e) |
| `CFOP` | Na NFC-e só são aceitos 5.101, 5.102, 5.103, 5.104, 5.115, 5.405, 5.656, 5.667, 5.910 e 5.933. **Em SP também se aceita 5.949 com CSOSN 900 ou CST 40**, para gorjeta (regra I08-150, rejeição 725). | Alta |
| `orig` | 0 para nacional; 1 ou 2 para importado. Copie da nota de compra (ex.: cerveja importada). | Alta |
| `CSOSN` (CRT 1 e 4) | 102, 103, 300, 400, 500 ou 900, conforme a tabela 4.2. | Alta |
| `cBenef` | **Obrigatório em SP desde 06/04/2026** (Portaria SRE 70/2025; RICMS art. 212-O, § 15) quando houver isenção, não incidência, redução de base, diferimento etc. O código genérico "SEM CBENEF" foi desativado em 01/07/2026. Venda normal do Simples (CSOSN 102 ou 500) não é benefício, então **não leva cBenef**. Gorjeta leva **SP019090**: a tabela SP marca esse código como "Aplica-se ao Simples Nacional: SIM", vinculado ao CST 40. | Alta (obrigação); **média** (dispensa para CSOSN 102/500) [F4A-17][F4A-18][F4A-19] |
| PIS/COFINS (`CST`) | O grupo é obrigatório no leiaute (ver tabela 4.2). **PIS e COFINS são extintos em 01/01/2027** (ADCT, art. 126, incluído pela EC 132/2023) [F4A-34]. O preenchimento do grupo em 2027 depende das NT nacionais (outra parte). | Alta (extinção); baixa (leiaute 2027) |
| `uCom` / `uTrib` | "UN" para lanche e bebida em unidade; "KG" para venda a peso. | Alta |
| `indEscala` / `CNPJFab` | Só para NCM do Anexo XXVII do Conv. 52/2017. Não verifiquei se algum item do cardápio cai nesse anexo. | Baixa |

#### 4.2 Tabela de valores padrão por item (SP, a partir de 09/12/2026)

Notas da tabela:

- Regra de ouro para o sistema: **o CSOSN de revenda segue a nota de compra.** Se o fornecedor reteve ICMS-ST, a saída é 5.405 com CSOSN 500. Se não reteve, a saída é 5.102 com CSOSN 102. O que a loja produz sai em 5.101 com CSOSN 102.
- MEI (CRT 4) usa os mesmos CSOSN e CFOP. A diferença está no NCM (pode ser 00000000) e no PIS/COFINS, sem efeito no DAS fixo.
- PIS/COFINS vale até 31/12/2026.

| Item | NCM (TIPI) | CEST | CFOP | CSOSN (Simples e MEI) | PIS/COFINS CST (Simples) | PIS/COFINS CST (MEI) | GTIN | Certeza |
|---|---|---|---|---|---|---|---|---|
| Lanche preparado na casa (hambúrguer, x-salada, hot dog) | 2106.90.90 (ver nota a) | — | **5.101** | 102 | 49 | 49 | SEM GTIN | CFOP/CSOSN **alta** (RC 24984/2022, RC 15929/2017); NCM **baixa** |
| Porção preparada (fritas, calabresa, frango) | 2106.90.90 (nota a) | — | 5.101 | 102 | 49 | 49 | SEM GTIN | CFOP alta; NCM baixa |
| Refrigerante lata | 2202.10.00 | 03.010.02 | **5.405** | **500** | **04** (monofásico) | 49 | GTIN do fabricante | Alta (Anexo III da CAT 68/2019, item 9.2) |
| Refrigerante PET | 2202.10.00 | 03.010.01 | 5.405 | 500 | 04 | 49 | GTIN | Alta |
| Refrigerante vidro descartável | 2202.10.00 | 03.010.00 | 5.405 | 500 | 04 | 49 | GTIN | Alta |
| Refrigerante pós-mix/copo (servido da máquina) | 2202.10.00 | 03.011.00 (demais) | 5.405 se o xarope veio com ST (CEST 03.012.00); senão 5.101 | 500 ou 102 | 04 ou 49 | 49 | SEM GTIN | **Baixa** (preparo pode virar industrialização) |
| Água mineral (comprada a partir de 01/07/2026) | 2201.10.00 | — | **5.102** | **102** | 04 | 49 | GTIN | **Alta**: água saiu da ST em 01/07/2026 (Portaria SRE 09/26) [F4A-16] |
| Água mineral de estoque comprado com ST retido antes de 01/07/2026 | 2201.10.00 | ex.: 03.005.00 | 5.405 | 500 | 04 | 49 | GTIN | Média (transição) |
| Cerveja lata | 2203.00.00 | 03.021.03 | 5.405 | 500 | 04 | 49 | GTIN | Alta |
| Cerveja garrafa descartável / retornável | 2203.00.00 | 03.021.01 / 03.021.00 | 5.405 | 500 | 04 | 49 | GTIN | Alta |
| Chope | 2203.00.00 | 03.023.00 | 5.405 | 500 | 04 | 49 | SEM GTIN | Alta |
| Cerveja sem álcool | 2202.91.00 | 03.022.0x (conforme embalagem) | 5.405 | 500 | 04 | 49 | GTIN | Alta |
| Energético (lata) | 2202.99.00 | 03.013.00 | 5.405 **até 31/03/2027**; depois 5.102 | 500 → 102 | 04 | 49 | GTIN | Alta (Portaria SRE 54/26 revoga a ST em 01/04/2027) |
| Suco natural feito na casa (fruta espremida) | 2009.xx (ex.: laranja 2009.12.00) | — | **5.101** | 102 | 49 | 49 | SEM GTIN | CFOP alta (RC 15929/2017, RC 19187/2019); NCM média |
| Suco de polpa com água/açúcar feito na casa | 2202.99.00 (nota b) | — | 5.101 | 102 | 49 | 49 | SEM GTIN | CFOP alta; NCM média |
| Suco industrializado (caixinha/lata) | 2009.xx ou 2202.99.00 (conforme rótulo) | — | 5.102 | 102 | 49 (2009) ou 04 (22.02) | 49 | GTIN | Alta: suco 2009 saiu da ST em 01/01/2026 (Portaria SRE 64/25) [F4A-16] |
| Sobremesa feita na casa (pudim, mousse, brownie) | 2106.90.90 (brownie: 1905.90.90) | — | 5.101 | 102 | 49 | 49 | SEM GTIN | CFOP alta; NCM baixa |
| Sorvete industrializado revendido | 2105.00.xx | — | 5.102 | 102 | 49 | 49 | GTIN | Alta: sorvete saiu da ST em 01/07/2026 (Portaria SRE 09/26 revogou o Anexo IV) |
| Doce industrializado revendido (chocolate, bala) | 1704 / 1806 | 17.0xx.xx | 5.405 se comprado com ST; **ST do Anexo XVI acaba em 01/04/2027** | 500 → 102 | 49 | 49 | GTIN | Média |
| Combo | **Não é item.** Desmembrar nos componentes (item 5). | — | Conforme cada componente | — | — | — | — | Alta |
| Gorjeta / taxa de serviço até 10% | NCM **"99"** segundo a SEFAZ-SP (nota c) | — | **5.949** | **900** + cBenef SP019090 | 49 | 49 | SEM GTIN | Média (item 6) |

Notas da tabela:

- **(a) NCM do lanche.** Não achei Solução de Consulta Cosit sobre sanduíche [F4A-38].
  - Pela Nota 1 "a" do Capítulo 19 e pela Nota 2 do Capítulo 16 do SH, preparação com mais de 20% de carne em peso vai para a posição 16.02. Hambúrguer bovino montado tenderia a 1602.50.00. **[Opinião]**
  - O mercado usa majoritariamente 2106.90.90 **[Relato]**.
  - No Simples Nacional e para o ICMS de SP, o NCM do lanche não muda o imposto: não há ST nem benefício ligado a ele.
  - Recomendo **2106.90.90 como padrão editável**, marcado para o contador validar.
- **(b) Suco diluído.** Suco diluído em água deixa a posição 20.09 e vai para 22.02 **[Opinião]**, conforme as notas explicativas do SH.
- **(c) NCM "99" na gorjeta.** As respostas da SEFAZ-SP mandam usar NCM "99" na gorjeta (RC 29775/2024 e RC 21253/2020) [F4A-23][F4A-24]. A MOC nacional só prevê "00" para serviço com ISSQN e "00000000" para item inclassificável. **Teste em homologação SP antes de liberar.**

**Base legal resumida da tabela:**

- **CFOP 5.101 para comida feita na casa [Fato].** O preparo é "industrialização na modalidade transformação" (RICMS/SP, art. 4º, I, "a"). Saída de alimento preparado vai em 5.101, revenda sem ST em 5.102, revenda com ST em 5.405 (RC 24984/2022, RC 15929/2017) [F4A-25][F4A-37]. No Simples, a receita continua no Anexo I (comércio) quando a legislação do IPI não a trata como industrial (RC 24984/2022).
- **ST em SP [Fato].** Lista vigente na Portaria CAT 68/2019, atualizada até a Portaria SRE 54/26 [F4A-16]:
  - **Anexo III** (art. 293, cerveja, chope, refrigerante, água e outras bebidas):
    - continuam na ST: refrigerante (03.010.00 a 03.011.01), xarope pós-mix (03.012.00), cerveja (03.021.0x), cerveja sem álcool (03.022.0x) e chope (03.023.00);
    - saíram em 01/07/2026: águas (03.001 a 03.008, 03.024 e 03.025), pela Portaria SRE 09/26;
    - saem em 01/04/2027: energéticos e isotônicos (03.013, 03.015), pela Portaria SRE 54/26.
  - **Anexo X** (art. 313-C, bebidas alcoólicas, exceto cerveja e chope): revogado em 01/01/2026 (Portaria SRE 64/25). Destilados comprados a partir daí saem em 5.102/102.
  - **Anexo XVI** (art. 313-W, indústria alimentícia): sucos (17.010.00) e água de coco saíram em 01/01/2026 (SRE 64/25). O anexo inteiro é revogado em 01/04/2027 (SRE 54/26).
  - **Anexo IV** (art. 295, sorvetes): revogado em 01/07/2026 (SRE 09/26).
- **Bebidas monofásicas de PIS/COFINS [Fato].** A Lei 13.097/2015 concentra PIS/COFINS de 2106.90.10 Ex 02, 22.01, 22.02 e 22.03 no industrial e no importador (art. 14). O art. 28 reduz a zero a alíquota na venda pelo varejista definido no art. 17 [F4A-28]. No Simples, a receita desses produtos é segregada no PGDAS-D como "monofásica", sem a parcela de PIS e COFINS (LC 123/2006, art. 18, § 4º-A, I). Na nota, o código usual é CST 04 **[Opinião, certeza média]**. **Validade: até 31/12/2026.**
- **Atenção ao NCM × GTIN.** Para bebida com código de barras, o NCM informado deve ser o do Cadastro Centralizado de GTIN (rejeição 891). O sistema deve buscar o NCM pelo serviço "Consulta GTIN" da SEFAZ ao cadastrar o produto [F4A-20][F4A-21].

---

### 5. Combo com preço único

**Recomendação: lançar os componentes como itens separados. Cada item leva o próprio preço de cardápio, e a diferença do combo vai como desconto (`vDesc`) rateado entre os itens. Certeza: alta para "itens separados"; média para "vDesc em vez de rateio no preço unitário".**

- **[Fato]** Na RC 15929/2017, sobre lanche com refrigerante, a SEFAZ-SP diz que o combo "não constitui uma mercadoria autônoma para fins de tributação" [F4A-37]. A nota deve discriminar o lanche (5.101) e a bebida (5.405 se ST, 5.102 se não). A RC 19383/2019 e a RC 9240/2016 dizem o mesmo para kits **[Relato da busca, mesma linha]**.
- **Por que `vDesc` e não preço rateado:**
  - o preço unitário fica igual ao do cardápio, o que facilita auditoria, CMV e relatório por item;
  - o desconto incondicional na nota reduz a base do ICMS e a receita bruta do Simples (LC 123/2006, art. 3º, § 1º);
  - no item com ST (CSOSN 500), o desconto não gera imposto a mais nem a menos.

  O rateio no preço unitário também é válido. Escolhi `vDesc` por transparência **[Opinião]**.
- Regra de rateio sugerida: proporcional ao preço de cardápio de cada componente. Os centavos de arredondamento vão para o item de maior valor.

---

### 6. Taxa de entrega, taxa de serviço (10%), desconto e gorjeta

| Situação | Como lançar na NFC-e | Base legal / regra | Certeza |
|---|---|---|---|
| **Taxa de entrega cobrada pela loja** (motoboy próprio ou contratado pela loja) | `vFrete`, rateado nos itens. É obrigatório: `indPres=4` (venda não presencial com entrega), `modFrete` diferente de 9 (use **3 = transporte próprio por conta do remetente**, ou 0 se a loja contratou terceiro), grupo `transporta` preenchido, **destinatário identificado (CPF/CNPJ) e endereço**. | Regra X02-10: NFC-e com frete só se `indPres=4` (rejeição 753). X03-20: entrega exige `transporta` (786). E01-20: entrega exige destinatário (787). Endereço obrigatório (788). Ajuste SINIEF 9/26, vigente desde 03/08/2026: identificação com endereço "nas operações não presenciais" [F4A-20][F4A-07][F4A-04]. O frete cobrado pelo vendedor integra a base do ICMS (LC 87/96, art. 13, § 1º, II, "b"). | Alta |
| **Taxa de entrega cobrada por plataforma** (ex.: entrega feita e cobrada pelo app) | Fora da nota da loja, porque não é receita da loja. Na venda feita pelo app, informe `indIntermed=1` e o grupo `infIntermed` com o CNPJ da plataforma. | MOC, campos B25c e YB01 [F4A-21] | Média |
| **Taxa de serviço / gorjeta compulsória até 10%** | **Item separado:** CFOP **5.949**, CSOSN **900** (Simples) ou CST 40 (regime normal), NCM "99", cBenef **SP019090**. Assim ela fica fora da base do ICMS. | RICMS/SP, art. 37, § 4º-A, itens 1, 2 e 4: até 10%, destacada no documento, vale para o Simples. Ver RC 29775/2024 e RC 21253/2020; MOC I08-150, obs. 2 (SP aceita 5.949 com CSOSN 900 ou CST 40); tabela cBenef SP [F4A-23][F4A-24][F4A-20][F4A-17]. | Média (NCM "99" e CSOSN 900 vs 103) |
| **Gorjeta acima de 10%, ou sem os requisitos** | Não pode ser item isento. Ratear como `vOutro` nos itens, tributado com o item. | RC 29775/2024, item 7; RC 9179M1/2018 **[Relato]** | Média |
| **Gorjeta espontânea** (cliente dá por fora) | Não entra na nota. Para excluir da base, a loja precisa manter três coisas: documento de que os empregados trabalham sob gorjeta espontânea, aviso de que "o serviço não é obrigatório" e demonstrativo mensal. | RICMS/SP, art. 37, § 4º-A, item 3 [F4A-24] | Alta |
| **Desconto** | `vDesc` por item (desconto incondicional). Não use item negativo. | MOC, campo I17 [F4A-21] | Alta |
| **Gorjeta no DAS do Simples (a partir de 2027)** | Gorjeta integralmente repassada aos trabalhadores **não** é receita bruta. Gorjeta não repassada integralmente **é** receita bruta. | Res. CGSN 140, art. 2º, § 4º, II, e § 5º, IX, na redação da Res. CGSN 190/2026 [F4A-08] | Alta |

**Recomendação:** o sistema deve ter um campo "taxa de serviço (%)" limitado a 10% por padrão. Ele gera o item de gorjeta com os códigos acima e um aviso: "acima de 10% vira receita tributada".

---

### 7. Cancelamento, devolução e estorno

| Caso | Regra em SP | Base legal | Certeza |
|---|---|---|---|
| **Cancelamento normal** | Até **30 minutos** após a autorização, e só se a mercadoria não tiver saído. Depois disso a SEFAZ rejeita (rejeição 501). | Ajuste SINIEF 19/16, cláusula 15ª, redação do Ajuste 7/18 (a UF pode reduzir o prazo, e SP não reduziu) [F4A-04] | Alta |
| **Cancelamento por substituição** | Até **168 horas**. Só vale para a NFC-e enviada antes da contingência que ficou sem retorno e foi substituída por outra emitida em contingência. O pedido referencia a nota substituta. | Cláusula 15ª-A do Ajuste 19/16 [F4A-04]. [Relato] SP ativou em 26/08/2024. | Alta |
| **Cancelamento fora do prazo** (extemporâneo) | Pedido pelo SIPET, só para operação que não aconteceu (duplicidade, erro de sistema, cliente não levou). Multa: 1% do valor, mínimo de 6 UFESPs (**R$ 230,52 em 2026**) por documento. | Lei 6.374/89, art. 85, IV, "z1" [F4A-26]; UFESP 2026 = R$ 38,42 [F4A-27]; procedimento pelo SIPET **[Relato]** [F4A-30] | Média |
| **Pedido de entrega recusado ou não entregue** | NF-e (modelo 55) **de entrada**, emitida pela própria loja. Referencia a NFC-e, o motivo vai em informações complementares, e o CFOP corresponde à saída: 1.201 para 5.101, 1.202 para 5.102, 1.411 para 5.405. | RICMS/SP, art. 453; art. 127, § 15; RC 30901/2024 e RC 31645/2025 **[Relato da busca]** | Média |
| **Devolução pelo consumidor depois da entrega** | NF-e de entrada com base no RICMS/SP, art. 136, I, "a" (entrada remetida por pessoa não obrigada a emitir nota), referenciando a NFC-e. Em comida, é raro: prefira cancelar dentro de 30 minutos. | RICMS/SP, art. 136 **[Fato]**; a aplicação a alimento devolvido é **[Opinião]** | Baixa |
| **Inutilização de número** | **Não se aplica mais em SP desde 01/11/2026.** Salto de numeração não gera pedido. | Ajuste SINIEF 38/26 (§ 6º da cláusula 16ª); aviso no portal SEFAZ-SP [F4A-01][F4A-04] | Alta |
| **Estorno financeiro sem devolução** (ex.: reembolso por reclamação) | Não há documento fiscal específico para Simples e MEI no varejo. Guardar o comprovante do estorno. O efeito na receita do PGDAS precisa de definição. | Não encontrei norma específica | Baixa |

Recomendação para o produto:

- Botão "Cancelar nota" visível só nos primeiros 30 minutos, com contador regressivo.
- Depois disso, oferecer "Registrar recusa de entrega" (gera a NF-e de entrada) ou "Orientação para cancelamento extemporâneo".
- Guardar a justificativa e o usuário que pediu.

---

### 8. Meio de pagamento na nota

**[Fato] Grupo `pag`/`detPag`** (MOC, YA01 a YA09) [F4A-21][F4A-20]:

- `tPag` é obrigatório. `vPag` é obrigatório. `vTroco` é obrigatório quando o pagamento supera o total (rejeição 866).
- O grupo `card` aceita `tpIntegra` (1 = integrado, ex.: TEF ou POS integrado; 2 = não integrado, ex.: POS simples), `CNPJ` da instituição de pagamento ou credenciadora, `tBand`, `cAut`, `CNPJReceb` e `idTermPag`.
- Se a venda foi por app, e o app processou o pagamento, informe no `CNPJ` o CNPJ do intermediador.
- Regras de validação:
  - YA04-10: para `tPag` 03, 04 ou 17, o grupo `card` é obrigatório (rejeição 391);
  - YA04-20: para `tPag` fora de 03, 04, 10, 11, 12, 13, 15, 17 e 18, o grupo `card` é **proibido** (rejeição 963). Isso inclui o **20 (Pix estático)**;
  - YA05-10: com `tpIntegra=1`, o CNPJ da credenciadora e o `cAut` são obrigatórios (rejeição 392);
  - YA04a-20: rejeitar `tpIntegra=2` (rejeição 737) é opcional para cada UF.
- **[Relato]** Tabela `tPag` vigente [F4A-29]: 01 dinheiro, 03 crédito, 04 débito, 10 vale-alimentação, 11 vale-refeição, **17 Pix dinâmico**, **20 Pix estático**, 21 crédito em loja, 22 pagamento eletrônico não informado por falha de hardware, 90 sem pagamento, 91 pagamento posterior, 99 outros (com `xPag`).
- **[Relato]** A NT 2023.004 exige que o `cAut` do Pix dinâmico contenha o endToEndId (e2eid) desde 01/07/2024. Para o Pix estático (20), o `cAut` não é exigido [F4A-29].

Como mapear no Lancheiro (recomendação):

| Pagamento no Lancheiro | tPag | Grupo card | Certeza |
|---|---|---|---|
| Pix pelo QR Code que o Lancheiro gera localmente com a chave da loja (BR Code montado no sistema, confirmação manual) | **20** (estático, porque não há QR de PSP com txid/URL) | **Não informar** (YA04-20) | Alta |
| Pix dinâmico via PSP integrado (futuro adaptador) | 17 | `tpIntegra=1`, CNPJ do PSP, `cAut` = e2eid | Alta |
| Cartão na maquininha não integrada | 03/04 | `tpIntegra=2`; `tBand` e `CNPJ` opcionais | Média (SP aceitar `tpIntegra=2`) |
| Cartão via TEF/POS integrado | 03/04 | `tpIntegra=1` + CNPJ + `cAut` | Alta |
| Vale-refeição | 11 | Grupo card permitido | Alta |
| Pago online no app de terceiros | Conforme o meio | CNPJ do intermediador no `card/CNPJ`; `indIntermed=1` + `infIntermed` | Média |
| Dinheiro | 01 + `vTroco` | — | Alta |

**SP exige vincular a maquininha à nota?** Não encontrei norma paulista que obrigue `tpIntegra=1`, o cadastro da maquininha no CNPJ da loja ou a vinculação do POS à NFC-e. **[Relato]** Uma lista de software houses aponta GO, CE, RS, MT e PB como os estados que exigem a vinculação, e SP não aparece nela [F4A-31b]. Certeza: **média**. O cruzamento do fisco paulista é feito pelos dados que as instituições de pagamento enviam (informação nacional das credenciadoras, fora do escopo).

**Novidade nacional:**

- **[Relato]** A NT 2026.006 e o Informe Técnico 2026.001 criaram o grupo opcional `gPgtoVinc` (YC01). Ele serve para vincular a NFC-e à transação de pagamento iniciada antes da emissão (ex.: Pix com QR gerado antes da nota) e traz os campos `idTransacao`, `tpMeioPgto`, `CNPJReceb` e `CNPJBasePSP`. Há também o evento 110300 [F4A-21][F4A-35].
- **[Relato]** A produção está anunciada para 14/12/2026 (versão 1.02). O grupo é opcional. Detalhe nacional fica na outra parte.

---

### 9. Contingência (emitir sem internet)

**Conclusão: SP aceita contingência off-line (`tpEmis=9`). A nota deve ser transmitida até o final do primeiro dia útil seguinte à emissão. Certeza: alta.**

- **[Fato]** A Portaria SRE 40/2024, art. 6º, manda operar em contingência, nos termos da cláusula 11ª do Ajuste SINIEF 19/16, quando houver problema técnico. O parágrafo único diz que o problema técnico não dispensa a emissão do documento [F4A-03]. Antes, sob a CAT 12/2015, a contingência era feita pelo SAT; hoje é off-line [F4A-03].
- **[Fato]** Prazos da cláusula 11ª, § 1º, II, do Ajuste 19/16 [F4A-04]:
  - contingência off-line: transmitir até o primeiro dia útil subsequente à emissão;
  - EPEC: até 168 horas.

  A MOC repete o prazo: "o final do primeiro dia útil subsequente" [F4A-22].
- **[Fato]** Regras operacionais (MOC, Contingência NFC-e) [F4A-22]:
  - `dhCont` e `xJust` são obrigatórios;
  - o DANFE leva "EMITIDA EM CONTINGÊNCIA";
  - imprime-se uma "Via do Estabelecimento" até a autorização. A UF pode dispensar, ou a loja pode guardar o XML mediante termo ou declaração;
  - a chave e o `cNF` não mudam na transmissão;
  - avance um número ao entrar em contingência;
  - é vedado reaproveitar número já transmitido.
- **[Fato]** Na NFC-e de contingência, o QR Code v2 leva parâmetros adicionais (data, valor, digest value) e precisa do CSC. O QR Code v3 exige assinatura no próprio QR Code [F4A-20].
- **[Fato]** Na falta de transmissão, a multa é de 50% do valor (mínimo de 15 UFESPs). Na transmissão depois do prazo, é de 1% do valor, com mínimo de 6 UFESPs (R$ 230,52) por documento (Lei 6.374/89, art. 85, IV, "z") [F4A-26][F4A-27].
- **Implicação técnica para o PDV off-line [Opinião].** O aparelho precisa gerar a chave, o QR Code e o DANFE sem internet, o que exige o CSC no aparelho (QR v2). A assinatura do XML pode ser feita no servidor na transmissão, desde que o conteúdo, a chave e o `dhEmi` sejam os mesmos. Validar essa opção com contador e em homologação, porque a norma trata a NFC-e como assinada na geração.
- O sistema deve ter alerta forte para notas off-line pendentes há mais de 12 horas e bloquear o fechamento de caixa com notas pendentes do dia anterior.

---

### 10. Responsabilidade por nota com tributação errada

**Conclusão: perante o fisco, quem responde é a loja (contribuinte). O fornecedor do software só responde perante o fisco em hipóteses de fraude previstas na lei paulista. Entre loja e fornecedor, a discussão é civil e contratual. Certeza: alta para a regra; média para o risco civil.**

- **[Fato] CTN** [F4A-33]:
  - art. 121, parágrafo único: contribuinte é quem tem relação pessoal e direta com o fato gerador, ou seja, a loja;
  - art. 123: "as convenções particulares, relativas à responsabilidade pelo pagamento de tributos, não podem ser opostas à Fazenda Pública". Cláusula de contrato não transfere a dívida ao Lancheiro perante o fisco, nem o contrário;
  - art. 128: só lei expressa atribui responsabilidade a terceiro vinculado ao fato gerador;
  - arts. 134 e 135: listam terceiros específicos (pais, tutores, administradores, sócios etc.), e o fornecedor de software não está entre eles;
  - art. 136: a responsabilidade por infração "independe da intenção do agente", então a loja é multada mesmo com erro de sistema;
  - art. 137: responsabilidade pessoal do agente em crime ou dolo específico.
- **[Fato] Lei paulista 6.374/89** [F4A-26]:
  - art. 9º, XII: torna **solidário** quem desenvolveu, licenciou ou manteve "programas aplicativos ou o 'software' básico do equipamento emissor de cupom fiscal - ECF, capacitando-os a fraudar". O texto é restrito a ECF e a fraude;
  - art. 85, X, "c": multa de **500 UFESPs por cópia instalada** (R$ 19.210,00 em 2026) a quem "desenvolver, licenciar, ceder, fornecer, alterar, instalar ou prestar manutenção a programa aplicativo, com capacidade de gerar arquivo relativo a documentos emitidos, para fins de transmissão e registro eletrônico no sistema da Secretaria da Fazenda, que não correspondam a operações ou prestações de fato realizadas";
  - art. 85, X, "e": multa de 150 UFESPs por cópia por deixar de substituir programa incompatível com a legislação, salvo quando o usuário impedir.
- Em resumo, o risco direto do Lancheiro perante o fisco de SP é ter função que gere nota sem operação real, ou não atualizar o programa quando a legislação muda. Erro de CSOSN ou NCM escolhido pela loja é infração da loja.
- **[Fato]** Desde 01/02/2025, todo documento não fiscal entregue ao consumidor deve trazer "NÃO É DOCUMENTO FISCAL" ou expressão similar (Ajuste 19/16, cláusula 10ª, § 4º, Ajuste 32/24) [F4A-04]. Isso vale para comanda, pré-conta e comprovante de pedido. Imprimir documento com valor ou destinatário diverso do da NFC-e dá multa de 100% do valor da operação (Lei 6.374/89, art. 85, IV, "z4") [F4A-26].
- Jurisprudência: não encontrei decisão do TIT-SP ou do TJSP que responsabilize fornecedor de sistema emissor de NFC-e por classificação fiscal errada. **[Relato]** Doutrina da PGE-SP defende que a responsabilidade do desenvolvedor exige dolo específico [F4A-26b].

**O que o sistema precisa fazer para ficar protegido [Opinião, certeza média]:**
1. **Termos de uso com aceite registrado** (data, hora, IP, versão dos termos). Devem dizer que:
   - a classificação fiscal (NCM, CEST, CFOP, CSOSN, cBenef) é decisão da loja e do contador dela;
   - os valores padrão são sugestões;
   - o Lancheiro não presta assessoria contábil.
2. **Trilha de auditoria imutável** de toda alteração fiscal: quem, quando, valor antigo e novo. Vale para produto, regime, CSC e certificado.
3. **Selo "revisado pelo contador"** por produto, com nome e CRC informados pela loja. Alerta enquanto houver produto fiscal sem revisão.
4. **Tabelas fiscais versionadas por UF e por data de vigência** (ST, CEST, cBenef, CFOP). Avisar a loja quando uma regra mudar, como ST de água em 01/07/2026 e de energético em 01/04/2027. Isso cumpre o dever de atualizar o programa (art. 85, X, "e").
5. **Nenhuma função que gere NFC-e sem venda registrada.** Também não deve haver emissão retroativa fora da contingência, edição de nota autorizada ou "nota de teste" em produção. Isso afasta o art. 85, X, "c".
6. **"NÃO É DOCUMENTO FISCAL"** em toda comanda e pré-conta.
7. **Alertas bloqueantes:** CSOSN 500 sem CEST; GTIN sem NCM do CCG; gorjeta acima de 10%; delivery sem CPF e endereço; nota off-line pendente; cancelamento após 30 minutos.
8. **Guarda do XML** pelo prazo do art. 202 do RICMS/SP (Portaria SRE 40/2024, art. 8º) [F4A-03], com exportação fácil para o contador.

---

### 11. Software fiscal: credenciamento, homologação e responsável técnico em SP

**Conclusão: em SP, o software emissor de NFC-e não precisa de cadastro, credenciamento ou homologação. Quem se credencia é a loja. Certeza: média-alta.**

- **[Fato]** A Portaria SRE 40/2024, art. 4º, diz que a NFC-e segue o leiaute da MOC "em software próprio ou adquirido" e não prevê cadastro do desenvolvedor [F4A-03]. O credenciamento do art. 2º é do contribuinte, por estabelecimento.
- **[Fato]** A única obrigação paulista de cadastro de desenvolvedor que encontrei é a do **PAF-ECF** (Lei 6.374/89, art. 85, X, "f": 200 UFESPs por deixar de se cadastrar). Ela não se aplica à NFC-e [F4A-26].
- **[Fato] Grupo `infRespTec`** (ZD01, NT 2018.005) [F4A-21][F4A-20]:
  - campos `CNPJ` do responsável pelo sistema, `xContato`, `email`, `fone` e, opcionalmente, `idCSRT` e `hashCSRT` (hash SHA-1 em Base64 do CSRT + chave de acesso);
  - a obrigatoriedade (ZD01-10, rejeição 972) e o CSRT (ZD07-10) são facultativos por UF;
  - para o modelo 65, o CSRT está como "implementação futura".
- **[Relato]** Em 2019, a SEFAZ-SP informou que não exigiria o grupo, e não achei mudança desde então [F4A-31]. Certeza: média.
- **Ponto crítico para o dono:** o `infRespTec` exige **CNPJ do desenvolvedor**, diferente do CNPJ do emitente (rejeição 776 **[Relato]**). Hoje o dono do Lancheiro não tem empresa aberta. **Recomendação:** não informar o grupo enquanto não houver CNPJ, o que é permitido em SP hoje. Abrir o CNPJ antes da expansão para UFs que exigem o grupo (AM, MS, PE, PR, SC, TO e outras, segundo a MOC) [F4A-20].
- Para cadastro de CSRT em SP: não encontrei serviço da SEFAZ-SP que gere CSRT. Onde perguntar: Fale Conosco da SEFAZ-SP (www5.fazenda.sp.gov.br/SIFALE) ou 0800-0170110 [F4A-01].

---

### 12. Reforma tributária no documento: só o que é específico de SP

Detalhes nacionais (grupo IBS/CBS, cClassTrib, cronograma do Simples) ficam na outra parte. O que muda em SP e afeta o cadastro do Lancheiro:

1. **A ST paulista está encolhendo na transição** [Fato, alta] [F4A-16]:
   - sucos e bebidas alcoólicas exceto cerveja e chope saíram em 01/01/2026 (SRE 64/25);
   - águas e sorvetes saíram em 01/07/2026 (SRE 09/26);
   - energéticos, isotônicos e todo o Anexo XVI de alimentos saem em 01/04/2027 (SRE 54/26).

   O sistema precisa de tabela de ST **com data de vigência** e precisa reclassificar produtos (CSOSN 500 → 102, CFOP 5.405 → 5.102) na data certa.
2. **cBenef obrigatório em SP desde 06/04/2026**, e o "SEM CBENEF" foi desativado em 01/07/2026 [Fato, alta] [F4A-17][F4A-18]. A tabela SP é atualizada com frequência (versão 20260901), então deve ser importada periodicamente.
3. **NF-e no lugar da NFC-e quando o comprador vai creditar ICMS** (art. 1º-A da SRE 40/2024, desde 05/10/2026). **Fim da NF-e consolidada de vendas em NFC-e** a partir de 14/12/2026 (revogação da CAT 106/2015) [Fato, alta] [F4A-05]. Na prática, empresa compradora que quer nota com crédito precisa de NF-e no ato da venda. O Lancheiro deve perguntar "cliente quer NF-e com crédito?" antes de emitir.
4. **Inutilização extinta em SP** desde 01/11/2026, e protocolo de 17 posições (NT 2025.002) [Fato, alta] [F4A-01].
5. **MEI e gorjeta no Simples a partir de 2027** (Res. CGSN 190, 195 e 196/2026). São regras nacionais com efeito direto nas lojas de SP (itens 2 e 6).
6. O ICMS paulista continua integral em 2027 e 2028. As alíquotas caem para 9/10 em 2029, 8/10 em 2030, 7/10 em 2031 e 6/10 em 2032, e o ICMS é extinto em 2033 (ADCT, arts. 128 e 129) [Fato, alta] [F4A-34]. Até 2028 nada muda no cálculo de ICMS do Simples.

Não encontrei ato da SEFAZ-SP com regra própria de preenchimento do grupo IBS/CBS na NFC-e diferente da nacional.

---

### Pontos para validar com contador (em ordem de risco)

| # | Minha resposta | Certeza | Base legal | Pergunta exata ao contador |
|---|---|---|---|---|
| 1 | MEI: até 31/12/2026, sem nota para pessoa física. A partir de 2027, nota obrigatória, mas a DASN-Simei ou a nota mensal consolidada servem para venda a pessoa física sem CNPJ. | Alta (2026), média (2027) | Res. CGSN 140, art. 106, na redação das Res. 190/2026 e 195/2026; art. 106-C, parágrafo único (Res. 196/2026) | "Para MEI de lanchonete em SP, a partir de 01/01/2027, basta a DASN-Simei como documento fiscal das vendas a consumidor pessoa física, ou recomenda emitir a nota mensal consolidada? Em qual modelo (NF-e ou NFC-e) e com qual procedimento?" |
| 2 | Delivery com NFC-e exige CPF/CNPJ e endereço do cliente (`indPres=4`), e a taxa de entrega vai em `vFrete` com `modFrete=3`. | Alta | Ajuste SINIEF 19/16, cl. 4ª, VII, "c" (Ajuste 9/26); MOC, regras X02-10, E01-20, X03-20 | "Pedido feito por WhatsApp ou cardápio digital e **retirado no balcão** é 'operação não presencial' pelo Ajuste SINIEF 9/26? Exige CPF e endereço?" |
| 3 | Venda normal do Simples (CSOSN 102 e 500) não leva cBenef. A gorjeta leva SP019090. | Média | Portaria SRE 70/2025; RICMS, art. 212-O, § 15; tabela cBenef SP v20260901; RC 34081/2026 | "Na NFC-e de lanchonete do Simples em SP, preciso informar cBenef nos itens com CSOSN 102 e 500? E na gorjeta com CSOSN 900, o código SP019090 está correto?" |
| 4 | Gorjeta até 10%: item com CFOP 5.949, CSOSN 900, NCM "99". | Média | RICMS, art. 37, § 4º-A; RC 29775/2024; RC 21253/2020 (que indicava CSOSN 103); MOC I08-150 | "Para o Simples, a gorjeta usa CSOSN 900 ou 103? NCM '99' passa na validação da NFC-e em SP, ou usamos '00000000'?" |
| 5 | Lanche, porção e sobremesa: CFOP 5.101 e NCM padrão 2106.90.90. | CFOP alta; NCM baixa | RC 24984/2022; RC 15929/2017; Notas dos Capítulos 16 e 19 do SH | "Hambúrguer montado (mais de 20% de carne) deve ser 1602.50.00 ou 2106.90.90? Isso muda algo no Simples ou no IBS/CBS a partir de 2027?" |
| 6 | Bebidas frias (refrigerante, água, cerveja): PIS/COFINS CST 04 e receita monofásica segregada no PGDAS até 31/12/2026. | Média | Lei 13.097/2015, arts. 14, 17 e 28; LC 123, art. 18, § 4º-A | "A lanchonete do Simples pode segregar como monofásica a receita de refrigerante, água e cerveja (regime da Lei 13.097)? O CST 04 está correto na NFC-e? E o suco ou refrigerante pós-mix preparado na casa?" |
| 7 | Pedido recusado no delivery: NF-e de entrada da própria loja (art. 453), CFOP 1.201/1.202/1.411. | Média | RICMS/SP, arts. 453 e 127, § 15 | "Em entrega recusada, posso cancelar a NFC-e se ainda estiver nos 30 minutos, ou o correto é sempre a NF-e de entrada do art. 453? Qual CFOP para lanche produzido (5.101)?" |
| 8 | Cancelamento depois de 30 minutos só pelo SIPET, com multa mínima de 6 UFESPs. | Média | Ajuste 19/16, cl. 15ª; Lei 6.374, art. 85, IV, "z1" | "Qual o procedimento atual da SEFAZ-SP para cancelar NFC-e fora do prazo? A multa do 'z1' é aplicada automaticamente?" |
| 9 | Assinar o XML da contingência no servidor na hora de transmitir, mantendo chave e `dhEmi` do PDV. | Baixa | Ajuste 19/16, cl. 1ª, § 1º, e cl. 11ª | "É aceitável gerar o DANFE de contingência off-line no aparelho e assinar o XML no servidor depois, desde que nada mude? Ou a assinatura precisa existir no momento da emissão?" |
| 10 | Água comprada antes de 01/07/2026 com ST retido sai em 5.405/500; comprada depois, em 5.102/102. | Média | Portaria CAT 68/2019, na redação da SRE 09/26 | "Há procedimento de estoque (ressarcimento ou complemento) na saída da água e do sorvete da ST em 01/07/2026 para optante do Simples?" |
| 11 | SP não exige `infRespTec` nem CSRT na NFC-e. | Média | MOC ZD01-10 e ZD07-10 (facultativo à UF) | (Perguntar à SEFAZ-SP, não ao contador) "SP exige ou vai exigir o grupo infRespTec e o CSRT na NFC-e? Em que data?" |
| 12 | SP aceita `tpIntegra=2` (maquininha não integrada) e não exige vincular o POS ao CNPJ. | Média | MOC YA04a-20 (opcional à UF); nenhuma norma SP encontrada | "Existe norma paulista que exija TEF integrado ou maquininha cadastrada no CNPJ da loja para venda com NFC-e?" |

---

### Fontes

- [F4A-01] SEFAZ-SP — Portal da NFC-e (avisos de obrigatoriedade, CSC, inutilização, protocolo de 17 posições, contatos) — https://portal.fazenda.sp.gov.br/servicos/nfce — acessado em 2026-12-09
- [F4A-02] SEFAZ-SP — Portaria SRE 79/2024 (fim do CF-e-SAT) — https://legislacao.fazenda.sp.gov.br/Paginas/Portaria-SRE-79-de-2024.aspx — acessado em 2026-12-09
- [F4A-03] SEFAZ-SP — Portaria SRE 40/2024 (NFC-e e DANFE-NFC-e; alterações SRE 81/25 e 53/26) — https://legislacao.fazenda.sp.gov.br/Paginas/Portaria-SRE-40-de-2024.aspx — acessado em 2026-12-09
- [F4A-04] CONFAZ — Ajuste SINIEF 19/16 (NFC-e), com alterações até o Ajuste 38/26 — https://www.confaz.fazenda.gov.br/legislacao/ajustes/2016/AJ_019_16 — acessado em 2026-12-09
- [F4A-05] LegisWeb (texto oficial reproduzido) — Portaria SRE 53/2026 — https://www.legisweb.com.br/legislacao/?id=503715 — acessado em 2026-12-09
- [F4A-06] FiscoScan — Resumo do Ajuste SINIEF 23/26 [Relato] — https://www.fiscoscan.com.br/norma/sinief/23-2026 — acessado em 2026-12-09
- [F4A-07] Inventti — Ajuste SINIEF 09/2026: endereço em operações não presenciais [Relato] — https://inventti.com.br/ajuste-sinief-no-09-2026-nfc-e-passa-a-exigir-endereco-em-operacoes-nao-presenciais/ — acessado em 2026-12-09
- [F4A-08] Resolução CGSN 190/2026 (texto do DOU reproduzido em portalcomexbr; original no SIJUT2 da RFB) — https://portalcomexbr.com/resolucao-cgsn-n-190-de-4-de-agosto-de-2026-724454118/ e https://normas.receita.fazenda.gov.br/sijut2consulta/link.action?idAto=152832 — acessado em 2026-12-09
- [F4A-09] Receita Federal — "CGSN atualiza regras do Simples Nacional para adequação à Reforma Tributária do Consumo" — https://www.gov.br/receitafederal/pt-br/assuntos/noticias/2026/agosto/cgsn-atualiza-regras-do-simples-nacional-para-adequacao-a-reforma-tributaria-do-consumo — acessado em 2026-12-09
- [F4A-10] LegisWeb — Resolução CGSN 195/2026 (art. 106-C, DASN-Simei como documento fiscal) — https://www.legisweb.com.br/legislacao/?id=503248 — acessado em 2026-12-09
- [F4A-11] LegisWeb — Resolução CGSN 196/2026 (nota mensal consolidada do MEI) — https://www.legisweb.com.br/legislacao/?id=504837 — acessado em 2026-12-09
- [F4A-12] SEFAZ-SP — Resposta à Consulta 24248/2021 (MEI, NF-e e NFC-e por opção) — https://legislacao.fazenda.sp.gov.br/Paginas/RC24248_2021.aspx — acessado em 2026-12-09
- [F4A-13] SEFAZ-SP — Portaria SRE 80/2025 (NF-e; art. 5º MEI) — https://legislacao.fazenda.sp.gov.br/Paginas/Portaria-SRE-80-de-2025.aspx — acessado em 2026-12-09
- [F4A-14] Governo de SP — Carta de Serviços "Cadastro de Contribuintes de ICMS do Estado de São Paulo" (Cadesp) — https://servicos.sp.gov.br/fcarta/C703FB0B-D680-4816-BAF0-BD70A467A872 — acessado em 2026-12-09
- [F4A-15] Correios — Adquira Certificado Digital (e-CNPJ A1 a partir de R$ 197,00) — https://www.correios.com.br/atendimento/balcao-do-cidadao/adquira-certificado-digital — acessado em 2026-12-09
- [F4A-16] SEFAZ-SP — Portaria CAT 68/2019 (mercadorias sujeitas à ST, com alterações até a SRE 54/26) — https://legislacao.fazenda.sp.gov.br/Paginas/Portaria-CAT-68-de-2019.aspx — acessado em 2026-12-09
- [F4A-17] SEFAZ-SP — Tabela cBenef SP (v20260901, planilha consultada) — https://portal.fazenda.sp.gov.br/servicos/nfe/Paginas/cBenef.aspx — acessado em 2026-12-09
- [F4A-18] SEFAZ-SP — Portaria SRE 70/2025 (cBenef obrigatório a partir de 06/04/2026) — https://legislacao.fazenda.sp.gov.br/Paginas/Portaria-SRE-70-de-2025.aspx — acessado em 2026-12-09
- [F4A-19] Rota da Jurisprudência — RC 34081/2026, cBenef e Simples Nacional [Relato] — https://rotadajurisprudencia.com.br/2026/09/sefaz-sp-esclarece-uso-do-codigo-de-beneficio-fiscal-em-nf-e-para-empresas-do-simples-nacional/ — acessado em 2026-12-09
- [F4A-20] MOC NF-e/NFC-e — Regras de Validação (atualizado até NT 2026.011) — https://moc.sped.fazenda.pr.gov.br/NFe_NFCe/RegrasDeValida%C3%A7%C3%A3o.html — acessado em 2026-12-09
- [F4A-21] MOC NF-e/NFC-e — Leiaute — https://moc.sped.fazenda.pr.gov.br/NFe_NFCe/Leiaute.html — acessado em 2026-12-09
- [F4A-22] MOC NF-e/NFC-e — Contingência NFC-e — https://moc.sped.fazenda.pr.gov.br/NFe_NFCe/ContingenciaNFCe.html — acessado em 2026-12-09
- [F4A-23] SEFAZ-SP — Resposta à Consulta 29775/2024 (gorjeta na NFC-e) — https://legislacao.fazenda.sp.gov.br/Paginas/RC29775_2024.aspx — acessado em 2026-12-09
- [F4A-24] LegisWeb — Resposta à Consulta SEFAZ-SP 21253/2020 (gorjeta no Simples; texto do art. 37, § 4º-A) — https://www.legisweb.com.br/legislacao/?id=406676 — acessado em 2026-12-09
- [F4A-25] LegisWeb — Resposta à Consulta SEFAZ-SP 24984/2022 (CFOP 5.101 no preparo de alimentos, Simples) — https://www.legisweb.com.br/legislacao/?id=426538 — acessado em 2026-12-09
- [F4A-26] ALESP — Lei 6.374/89 (texto com alterações; arts. 9º e 85) — https://www.al.sp.gov.br/repositorio/legislacao/lei/1989/alteracao-lei-6374-01.03.1989.html — acessado em 2026-12-09
- [F4A-26b] Revista da PGE-SP — Análise sobre o sujeito passivo do IBS e CBS [Opinião/doutrina] — https://revistas.pge.sp.gov.br/revistapegesp/article/download/1685/1728 — acessado em 2026-12-09 (vista só pelo resumo da busca)
- [F4A-27] SEFAZ-SP — Comunicado DICAR 88/2025 (UFESP 2026 = R$ 38,42) — https://legislacao.fazenda.sp.gov.br/Paginas/Comunicado-DICAR-88-de-2025.aspx — acessado em 2026-12-09 (valor confirmado pelo resumo da busca)
- [F4A-28] Planalto — Lei 13.097/2015 (bebidas frias, arts. 14 a 36) — https://www.planalto.gov.br/ccivil_03/_ato2015-2018/2015/lei/l13097.htm — acessado em 2026-12-09
- [F4A-29] Buscador NCM — Tabela tPag [Relato]; Tecnospeed — NT 2023.004 [Relato] — https://buscadorncm.com.br/nfe/meios-de-pagamento e https://blog.tecnospeed.com.br/nf-e-e-nfc-e-nota-tecnica-2023-004-evento-de-conciliacao-financeira-econf-outros-campos-e-regras/ — acessado em 2026-12-09
- [F4A-30] Plumas Contábil — Cancelamento extemporâneo de NFC-e em SP [Relato] — https://plumascontabil.com.br/2025/11/25/plumas-contabil-orienta-orientacoes-sobre-cancelamento-extemporaneo-de-nfc-e-em-sp/ — acessado em 2026-12-09
- [F4A-31] Tecnospeed — Quais estados exigem Responsável Técnico na NF-e/NFC-e [Relato] — https://atendimento.tecnospeed.com.br/hc/pt-br/articles/360021735614-Quais-estados-v%C3%A3o-exigir-informa%C3%A7%C3%B5es-do-Respons%C3%A1vel-T%C3%A9cnico-na-NF-e-e-NFC-e — acessado em 2026-12-09
- [F4A-31b] Faznota — Vinculação do pagamento na NFC-e por estado [Relato] — https://faznota.com.br/blog/vinculacao-do-pagamento-na-nfce-sem-tef.php — acessado em 2026-12-09 (visto pelo resumo da busca)
- [F4A-32] Nota Gateway — CSC e QR Code v3 (NT 2025.001) [Relato] — https://notagateway.com.br/blog/csc-na-nfc-e-guia-2025-2026-para-gerar-usar-e-acompanhar-o-fim-do-codigo-de-seguranca-do-contribuinte/ — acessado em 2026-12-09
- [F4A-33] Planalto — Código Tributário Nacional (Lei 5.172/66), arts. 121, 123, 128, 134 a 137 — https://www.planalto.gov.br/ccivil_03/leis/l5172compilado.htm — acessado em 2026-12-09
- [F4A-34] Planalto — Emenda Constitucional 132/2023 (ADCT, arts. 125, 126, 128 e 129) — https://www.planalto.gov.br/ccivil_03/constituicao/emendas/emc/emc132.htm — acessado em 2026-12-09
- [F4A-35] FiscoScan — NT 2026.006, vinculação da nota ao pagamento [Relato] — https://www.fiscoscan.com.br/blog/split-payment-vinculacao-da-nota-ao-pagamento-nt-2026-006 — acessado em 2026-12-09
- [F4A-36] Faznota / Tecnospeed — Cronograma do fim do SAT em SP [Relato] — https://faznota.com.br/blog/fim-do-sat-sao-paulo-nfce.php — acessado em 2026-12-09
- [F4A-37] SEFAZ-SP — Resposta à Consulta 15929/2017 (combo lanche + refrigerante) — https://legislacao.fazenda.sp.gov.br/Paginas/RC15929_2017.aspx — acessado em 2026-12-09
- [F4A-38] Sisfood / Sistema Polis — NCM de lanche e hambúrguer [Relato, fontes divergentes] — https://www.sisfood.com.br/saiba-mais/fiscal/ncm-hamburguer — acessado em 2026-12-09

### Não confirmado e onde perguntar

- **Procedimento da DASN-Simei como documento fiscal e modelo da nota mensal consolidada do MEI (2027).** As resoluções não detalham. Perguntar ao Portal do Simples Nacional (Fale Conosco da RFB) e a um contador.
- **Prazo de emissão da IE e de habilitação do credenciamento NFC-e em SP.** A carta de serviço não informa. Perguntar à SEFAZ-SP: 0800-0170110 ou Fale Conosco (www5.fazenda.sp.gov.br/SIFALE).
- **Prazo de emissão do e-CNPJ A1.** A página dos Correios não informa. Perguntar à autoridade certificadora na compra.
- **Se SP valida cBenef em itens com CSOSN 102 ou 500.** Testar em homologação (a rejeição 930 responde) e perguntar à SEFAZ-SP.
- **NCM "99" na gorjeta e aceitação em produção.** Testar em homologação SP.
- **Se SP aceita `tpIntegra=2` sem restrição e se exige o grupo `card` para Pix 17.** Testar em homologação. Nenhuma norma SP encontrada.
- **Se SP exige ou vai exigir `infRespTec` ou CSRT na NFC-e.** Perguntar à SEFAZ-SP.
- **Leiaute de PIS/COFINS na NFC-e a partir de 01/01/2027** (tributos extintos). Ver as NT nacionais (outra parte da pesquisa).
- **Texto oficial do Ajuste SINIEF 23/26 e do Ajuste 9/26 no site do Confaz.** As URLs no padrão do Confaz deram 404. Usei o Ajuste 19/16 consolidado e resumos.
- **Prazo do cancelamento extemporâneo e se a SEFAZ-SP aplica automaticamente a multa do art. 85, IV, "z1".** Perguntar ao Posto Fiscal ou pelo SIPET.
- **Classificação NCM oficial de sanduíche e hambúrguer montado.** Não achei Solução de Consulta Cosit. Se quiser certeza, a loja (ou uma associação do setor) pode formular consulta à RFB.

---

## Parte 4B — Documento fiscal na venda ao consumidor em todo o Brasil (exceto detalhe de SP)

Pesquisa feita em 2026-12-09. As lojas-alvo são lanchonetes MEI e do Simples Nacional. SP aparece só em uma linha da tabela, porque outra parte cobre o estado em detalhe.

### Resumo para decisão

- **[Fato] Em 2026, as 27 UFs usam a NFC-e (modelo 65) na venda presencial ao consumidor.** O SAT de SP acabou em 31/12/2025 e o MFE do Ceará foi vedado a partir de 01/01/2026. Nenhuma das 27 UFs aceita ECF ou nota modelo 2 para contribuinte obrigado. A única exceção residual é RR, que ainda admite modelo 2 para quem compra até R$ 60 mil por ano. Certeza **alta** [F4B-01] [F4B-25] [F4B-48] [F4B-65].
- **[Fato] O núcleo técnico é nacional.** O leiaute é o do MOC/Notas Técnicas, as regras são as do Ajuste SINIEF 19/2016 e o esquema é um só. Quem implementa a NFC-e uma vez para a SVRS (Sefaz Virtual do RS) atende cerca de 19 UFs. As UFs com autorizador próprio são AM, GO, MG, MS, MT, PR, RS e SP [F4B-03] [F4B-28]. Certeza **média-alta**: nenhuma página oficial aberta lista as UFs da SVRS uma a uma.
- **[Fato] O que realmente varia entre estados é pouco, mas pesado:**
  1. Vinculação obrigatória do pagamento eletrônico à nota (RS, MT, GO, CE, PB, PE, BA).
  2. Credenciamento do software ou do desenvolvedor (SC com PAF-NFC-e e laudo, PA, PR).
  3. Responsável técnico obrigatório (AM).
  4. Prazos de contingência e limites de identificação do consumidor.
- **MEI.** Até 31/12/2026 o MEI está dispensado de emitir nota na venda a pessoa física. A partir de 01/01/2027, a LC 214/2025 exige documento fiscal, mas o Decreto 13.140/2026 e a Resolução CGSN 195/2026 permitem que a DASN-Simei faça esse papel na venda a consumidor final pessoa física. Na prática, a NFC-e continua **opcional** para o MEI na venda ao consumidor e **obrigatória** na venda a CNPJ (por NF-e). Certeza **média-alta** [F4B-09] [F4B-10] [F4B-11].
- **Reforma tributária.** O leiaute da NT 2025.002 v1.60 entra em produção em três etapas: 14/12/2026, 22/03/2027 e 26/04/2027. Os campos do Simples Nacional (NT 2026.005) entram em produção em 14/12/2026, e a tributação do Simples por IBS/CBS começa em 01/01/2027. O MEI (CRT 4) não informa o grupo IBS/CBS [F4B-02] [F4B-05] [F4B-06].
- **SaaS.** O Lancheiro não precisa de inscrição estadual nem paga ICMS ou DIFAL ao vender para lojas de outros estados. Paga ISS em Araras (LC 116, item 1.05 ou 1.03). A partir de 2027 paga CBS, e a partir de 2029 o IBS vai para o destino, recolhido de forma centralizada. Certeza **alta** [F4B-13] [F4B-21] [F4B-22].

---

### 1. Tabela por UF

**Como ler:**
- "Autorizador" diz quem autoriza a NFC-e daquela UF. A divisão SVRS/própria vem de [F4B-03] (a página lista os autorizadores próprios) e de [F4B-28] [Relato].
- "Contingência" é sempre off-line (tpEmis 9), salvo indicação.
- "Ajuste" significa que a UF segue o Ajuste SINIEF 19/16 [F4B-01]: transmissão até o 1º dia útil seguinte, cancelamento em 30 min, cancelamento por substituição em 168 h, identificação do consumidor a partir de R$ 10.000 e NFC-e vedada a partir de R$ 200.000.
- A coluna MEI descreve a regra estadual vigente em 2026. A partir de 2027 vale também a regra nacional da seção 2.4.

| UF | Documento e autorizador | MEI (regra estadual 2026) | Credenciamento e CSC | Contingência | Cadastro de software ou desenvolvedor | Equipamento ou integração própria do estado | Integração pagamento ↔ nota | Observações | Fontes |
|---|---|---|---|---|---|---|---|---|---|
| AC | NFC-e; modelo 2 e ECF substituídos. SVRS | Facultativo (RICMS art. 261-C §1º) | Credenciamento prévio, voluntário ou de ofício (art. 261-B). CSC no "Sefaz Online". Relato de credenciamento presencial [Relato, baixo] | Off-line, 1º dia útil (art. 261-K). EPEC: não encontrei | Não encontrei exigência | Não | Grupo de pagamento obrigatório. Não encontrei regra de POS/TEF | NFC-e vedada a partir de **R$ 100.000** (abaixo do teto nacional). Sem inutilização de numeração (Ajustes SINIEF 38 e 40/2026) | [F4B-40] [F4B-02] |
| AL | NFC-e; substitui modelos 2 e 4 e ECF. SVRS | Dispensado; uso facultativo (IN SEF 23/2017, art. 4º §2º) | De ofício para todo CACEAL ativo (IN 56/2024). CSC no sistema NFC-e, aba "Cadastro" | Off-line, 1º dia útil. **EPEC adotado**, 168 h | Sem cadastro; acesso pode ser bloqueado por uso fora do MOC | Não | Nota informa forma, valor, **CNPJ da instituição e bandeira**. Comprovante com autorização, terminal, data, hora e valor | Identificação a partir de **R$ 500** (IN 36/2026). IN 66/2026 veda NFC-e a varejista que permita crédito de ICMS | [F4B-41] [F4B-42] |
| AP | NFC-e; credenciado não emite modelo 2; ECF encerrado em 01/01/2020 [Relato]. SVRS | Não obrigado; pode emitir com credenciamento [Relato, baixo] | Pedido no SATE, menu "Credenciamento NFC-e". CSC no SATE em "Gerar CSC" | Off-line, 24 h, aceita até 168 h (Anexo XXX, art. 11, texto de 2014) | **Não exige**: "não é necessário autorizar qualquer equipamento ou software" | Não | Não encontrei | Ajuste; FAQ oficial desatualizada sobre ECF | [F4B-43] [F4B-44] |
| AM | NFC-e (Dec. 34.459/2014). **Autorizador próprio** | Não encontrei regra própria | Adesão sem processo; CSC no DT-e | Off-line, 1º dia útil (Dec. 46.025/2022, art. 8º §4º) | **Responsável técnico (infRespTec) exigido em produção desde 2019** [Relato, médio] | Não | Forma de pagamento obrigatória; TEF dispensado (art. 14) | Cancelamento extemporâneo em até 90 dias [Relato]. NT 2023.003 traz regras de validação exclusivas do AM [F4B-02] | [F4B-45] [F4B-46] [F4B-27] |
| BA | NFC-e; ECF e modelo 2 vedados (RICMS art. 107-B). SVRS | Fora da obrigatoriedade (§6º, VI); pode emitir pela NFF (§8º) | Sem credenciamento prévio; CSC gerado no site (§1º) | Off-line, DANFE em 2 vias, 1º dia útil (art. 107-G) | Não | Não | **Vedado POS não vinculado ao CNPJ do estabelecimento** (art. 107-D §5º, desde 07/2021). Se integrado, informar credenciadora e autorização (§4º) | Identificação a partir de **R$ 500**. Sem inutilização (Ajustes SINIEF 38 e 40/2026) | [F4B-47] [F4B-02] |
| CE | NFC-e; **MFE vedado desde 01/01/2026** (Dec. 35.061, art. 76-A). SVRS desde 2025 [Relato] | IN 27/2016 não se aplica ao MEI, salvo pedido (art. 44-A) | "Pedido de credenciamento como emissor" no site (não é automático). Processo do CSC: não encontrei | Off-line ou MFE (art. 83); prazo do Ajuste | Não encontrei para NFC-e. O Ajuste ainda permite ao CE exigir equipamento e aplicativo credenciados (cl. 4ª §7º) | MFE encerrado; novas ativações bloqueadas [Relato] | **Cartão e Pix dinâmico vinculados à NFC-e** (IN 87/2025): tpIntegra=1, CNPJ da instituição, cAut, idTermPag; ECONF em falha. Dispensa MEI, delivery, marketplace, **Pix estático** e NFF. Lanchonete (CNAE 5611-2/03): desde 02/03/2026 se a receita de 2025 ≥ R$ 1,8 mi; **todo o varejo desde 05/04/2027** (IN 107/2026) | Cancelamento em 30 min | [F4B-48] [F4B-01] |
| DF | NFC-e no varejo presencial e com entrega; modelo 2 e ECF proibidos (Portaria SEEC 387/2019). SVRS [Relato] | **Dispensado** (art. 1º §3º, I) | Credenciamento com certificado em ww1.receita.fazenda.df.gov.br → "DF-e/Credenciamento". CSC na mesma área [Relato] | Off-line, 1º dia útil; proibido como regra operacional (art. 6º) | Não | Não | Não encontrei norma oficial; blog de TEF diz que há exigência [Relato, baixo] | Ajuste. Portaria 998/2025 aceita consulta no portal no lugar do DANFE impresso. Programa Nota Legal (CPF na nota) | [F4B-73] [F4B-74] |
| ES | NFC-e obrigatória desde 01/01/2018; ECF proibido desde 2019. SVRS [Relato] | Não encontrei regra específica; MEI pode usar NFF [Relato] | Certificado ICP-Brasil. CSC enviado por e-mail ao contabilista ou pelo DT-e (ID 000001) | Off-line, 1º dia útil (RICMS art. 543-Z-Z-K). Atraso: multa de 5% | **Credenciamento de desenvolvedor revogado** (Dec. 6306-R/2026) | Não | Só grupo de pagamento | Ajuste | [F4B-87] [F4B-88] |
| GO | NFC-e para todos desde 2018 (IN 1.278/2016). **Autorizador próprio** | Fora da IN (art. 6º, I) | Habilitação automática para quem já emite NF-e; demais em nfe.sefaz.go.gov.br (exige DT-e). CSC em página própria | Off-line, 1º dia útil; **EPEC não adotado** | Não | Não | **IN 1.608/2025: cartão e Pix vinculados por "interligação tecnológica" sem intervenção manual. Proibido manter equipamento não vinculado** (art. 5º). Dados no grupo YA; pagamento posterior por ECONF. Dispensa MEI, NFF, delivery pago em domicílio e venda não presencial. Prazos (IN 1.644): de R$ 360 mil a R$ 4,8 mi, 01/11/2026; **até R$ 360 mil, 01/02/2027** | Nota Fiscal Goiana (CPF) | [F4B-75] [F4B-76] [F4B-77] [F4B-78] |
| MA | NFC-e (RICMS arts. 231-N-A e seguintes). SVRS | Não encontrei regra própria | SEFAZNET → NFC-e → Credenciamento (automático); depois menu CSC [Relato, médio] | Off-line, 24 h (texto de 2013). **EPEC previsto** (RA GABIN 13/2025) | Não encontrei | Não encontrei | Não encontrei | Identificação por CPF alterada pela RA GABIN 19/2025, com efeitos em 04/05/2026 (detalhe não lido). Portal com erro de TLS | [F4B-51] [F4B-52] |
| MG | NFC-e obrigatória (Res. 5.874/25); **modelo 2 vedado desde 01/08/2026**. **Autorizador próprio** | Portal: "contribuintes do ICMS, **inclusive o MEI**, devem emitir documento fiscal eletrônico"; credenciamento do MEI voluntário pelo Fale Conosco | Credenciamento no SIARE; CSC sai junto. Irrevogável, salvo ME com receita até R$ 120 mil | Off-line, sem autorização prévia, 1º dia útil (RICMS/2023, Anexo V, arts. 42 e 43) | Credenciamento do desenvolvedor previsto (art. 29 §5º), hoje aplicado **só a postos de combustível** (Port. SRE 277/2025) | Não | Só forma de pagamento e troco | Ajuste | [F4B-84] [F4B-85] [F4B-86] |
| MS | NFC-e para varejista não MEI; modelo 2 vedado. **Autorizador próprio** | **Opcional** (Dec. 14.508/2016, art. 6º-A) | Voluntário ou de ofício em sefaz.ms.gov.br → Documentos Fiscais Eletrônicos. CSC em "Obter CSC" | Off-line, séries 890–989, 1º dia útil. **Limite: 20% das NFC-e autorizadas por semestre** (art. 13 §1º, VI) | Desenvolvedor credencia-se só em homologação; não há homologação do software | Não | POS permitido; não encontrei obrigação de vincular | Ajuste | [F4B-81] [F4B-82] [F4B-83] |
| MT | NFC-e obrigatória; modelo 2 vedado junto com ela (Port. 177/2021). **Autorizador próprio** | **Dispensado**; pode optar via CREDESP e aí cumpre tudo (art. 4º §1º) | Credenciamento automático (art. 5º). CSC na Agenfa Virtual [Relato] | Off-line, 1º dia útil, sem limite | Não | Não | **Port. 262/2023: vinculação obrigatória; CNAE 5611 (restaurante e lanchonete) desde 01/04/2024.** tpIntegra=1, CNPJ da adquirente, cAut (Pix: e2eid), CNPJReceb, idTermPag. **Pix só com QR dinâmico.** MEI e NFF isentos | Identificação a partir de **R$ 1.000** (art. 8º). Cancelamento extemporâneo até o 5º dia útil do mês seguinte | [F4B-79] [F4B-80] |
| PA | NFC-e desde 01/06/2017 [Relato]. SVRS | **IN SEFA 13/2026: MEI emite NF-e e NFC-e só pelo app Nota Fiscal Fácil** [Relato, médio-alto] | Credenciamento automático na constituição ou alteração (IN 11/2014, art. 2º). CSC: não encontrei | Off-line, 24 h (IN 11/2014, arts. 13 e 14) | **Software credenciado na SEFA**; fornecedor se cadastra em sefa.pa.gov.br/nfce (art. 18). Multa de 2% | Não | Não encontrei | IN 11/2014 diz cancelamento em 24 h, em conflito com os 30 min do Ajuste | [F4B-53] [F4B-54] [F4B-55] |
| PB | NFC-e no varejo; ECF e modelo 2 vedados (Port. 17/2018). SVRS | Dispensado da NFC-e e da integração de cartão (art. 3º §1º; Port. 219/2019 §5º) | De ofício (art. 2º). CSC no portal [Relato] | Ajuste | Não encontrei | TEF (com ou sem interligação física) ou POS que emita a própria NFC-e | **POS não integrado à NFC-e é infração** (Port. 219/2019, art. 2º, II). Cartão exige CNPJ da credenciadora, bandeira e autorização. Rejeição 391 sem grupo card com tpIntegra=1 [Relato, baixo] | Cancelamento em 30 min (Port. 128/2021) | [F4B-56] [F4B-57] |
| PE | NFC-e desde 01/10/2018; modelo 2 e ECF proibidos (Dec. 44.650/2017, art. 149). Usa web services da SVRS | **Dispensado** (art. 149 §1º, II); pode se credenciar | e-Fisco, tipos 83 (homologação) e 84 (produção), na hora. CSC na ARE Virtual, até 2 por ambiente | Off-line, decisão do contribuinte, **24 h** | Não encontrei | Não | **Art. 149-A (desde 2019): comprovante de cartão vinculado à NFC-e por interligação com o emissor.** Exceções: venda fora do estabelecimento, delivery pago em domicílio e optante do Simples (inclusive MEI). A vigência das exceções ficou ambígua (certeza média) | Identificação a partir de **R$ 1.000**, na entrega em domicílio ou quando o consumidor pedir | [F4B-58] [F4B-59] [F4B-60] [F4B-61] [F4B-62] |
| PI | NFC-e para todo o varejo desde 2018 (Port. GSF 606/2015). SVRS | **Dispensados o MEI e também a categoria "Micro Empresa - ME"** (art. 2º §2º), regra mais ampla que a nacional | Autorização no Portal de Declarações e Documentos Eletrônicos; CSC no SIATWEB via eAGEAT | Off-line, 24 h, acionada pela SEFAZ [Relato, médio] | Não exige homologação [Relato] | Não encontrei | Não encontrei | Permite NF-e consolidando NFC-e (CFOP 5.929, art. 3-A) | [F4B-63] |
| PR | NFC-e no lugar de modelo 2 e ECF (Res. SEFA 145/2015); lanchonetes desde 2015. **Autorizador próprio** | **Não se aplica ao MEI** (art. 7º) | Homologação automática; produção pelo serviço UPD do Receita/PR; CSC em "DF-e/NFC-e > CSC" | Off-line é a única modalidade; **24 h** (RICMS/PR, Anexo IX, art. 10 §§15-16) | **Fornecedor credencia o sistema emissor** (NPF 063/2012); contribuinte registra o pedido de uso do aplicativo pelo UPD | Não | FAQ oficial: **não há obrigação de integrar TEF**; a obrigação é das administradoras | Ajuste. Relato de exigências próprias sobre CSC na v3 do QR Code [Relato] | [F4B-92] [F4B-93] [F4B-94] [F4B-95] |
| RJ | NFC-e, cronograma vencido (Res. SEFAZ 720/14, Anexo II-A); ECF fora desde 2019 [Relato]. SVRS | **Cartilha da SEFAZ-RJ: MEI não é obrigado nem pode emitir NF-e/NFC-e**; usa NFA-e ou NFF (cartilha pode estar desatualizada) | De ofício. CSC gerado pelo contribuinte no Portal NFC-e, em "Geração e Manutenção CSC" | Off-line, 1º dia útil [Relato, baixo] | Não encontrei | Não encontrei | Não encontrei | Portal bloqueou a consulta; dados de trechos de PDF oficial. Certeza baixa-média | [F4B-89] [F4B-90] [F4B-91] |
| RN | NFC-e substitui modelo 2 e ECF (RICMS/RN, Anexo 011, art. 3º). SVRS (inferido) | Habilitação de ofício não alcança MEI (art. 59 §3º): voluntário | Credenciamento na NF-e e depois habilitação para NFC-e, na UVT (art. 59) | Off-line, 1º dia útil (art. 67). **EPEC previsto** (art. 67-A) | Não; software "desenvolvido ou adquirido" (art. 61) | Não | Cartão: **CNPJ da credenciadora, bandeira e nº de autorização** (art. 57 §6º). "Tecnologias de pagamento e controle" (art. 77) sem detalhe | Bares e restaurantes precisam de aplicativo com controle por produto (art. 57 §11) | [F4B-64] |
| RO | NFC-e para todos desde 2018 (IN 003/2014). SVRS (inferido) | Sem regra própria; segue a nacional | Credenciamento on-line e imediato no Portal SEFIN; CSC no mesmo portal | Off-line, 24 h (FAQ de 2016) | "É necessário homologar o software? **Não**" | Não | Não encontrei | Cancelamento em 24 h segundo FAQ de 2016, provavelmente desatualizado | [F4B-71] [F4B-72] |
| RR | NFC-e desde 2016 (Port. 768/2014). SVRS (inferido) | **Dispensado**; pode emitir NFC-e grátis pelo app NFF (RICMS arts. 257-B a 257-L). Quem compra até R$ 60 mil/ano pode usar modelo 2 | Área restrita portalapp.sefaz.rr.gov.br/nfce; CSC lá [Relato] | Off-line, **24 h** (art. 186-K). Atraso: multa de 3% a 9% | Não encontrei | Não | Não encontrei | — | [F4B-65] [F4B-66] [F4B-67] |
| RS | NFC-e; substituiu modelo 2 e ECF. **Autorizador próprio (a própria SVRS)** | Dispensado na venda a pessoa física; para emitir precisa de IE; NFC-e gratuita pelo app NFF | CSC em sefaz.rs.gov.br/NFCE/NFC-TOK-MAN.aspx com certificado; MEI gera CSC no Portal do MEI | Off-line, 1º dia útil | Não encontrei | Fiscalização exige emissor perto do caixa | **"Nota Integrada" obrigatória para todos desde 01/01/2024** (Dec. 56.670/22; IN DRP 45/98, item 29.5). Comprovante e NFC-e emitidos integrados, com código comum. Vale para cartão, private label, **Pix e transferências**. POS, TEF e Pix no CNPJ do estabelecimento. **Multa de 300 UPF (R$ 8.497,92) por equipamento por mês**, com autuações desde jan/2026 | — | [F4B-101] [F4B-102] [F4B-103] |
| SC | NFC-e obrigatória para todas as atividades desde **01/08/2025**; restaurantes desde 01/05/2025 (Ato DIAT 56/2024). ECF proibido. SVRS [Relato] | Dispensado, salvo hipóteses da LC 123 (CEC 17/2024). Pode emitir pela NFF (off-line limitado a 168 h, R$ 15 mil e 50 notas) | Credenciamento concedido **pela desenvolvedora** ao autorizar o uso do PAF. CSC em tributario.sef.sc.gov.br | Off-line; o PAF deve **reenviar automaticamente** até o 1º dia útil (Anexo 11, art. 104) | **PAF-NFC-e obrigatório, de desenvolvedora credenciada, com laudo de conformidade (OTH)** e um único PAF por estabelecimento (arts. 94, 95-A e 95-B; Atos DIAT 54 e 56/2026) | PAF certificado; outros sistemas de venda devem se integrar a ele (art. 95-B §2º) | Grupo de pagamento obrigatório; PAF mantém tabela de meios de pagamento com CNPJ [Relato]. Não achei vinculação obrigatória de POS | Cancelamento em 30 min. Ajuste permite a SC exigir equipamento e aplicativo credenciados (cl. 4ª §7º) | [F4B-96] [F4B-97] [F4B-98] [F4B-99] [F4B-100] [F4B-01] |
| SE | NFC-e por fases até todo o varejo (Port. 312/2014). SVRS (inferido) | MEI fora da obrigatoriedade (art. 3º §2º) | Adesão "exclusivamente através do DEH" (art. 2º). CSC: não confirmei (portal com certificado inválido) | Não encontrei a norma vigente (Dec. 29.871/2014) | Não encontrei | Não | Não encontrei | Dados fracos; validar com a SEFAZ-SE | [F4B-68] [F4B-69] |
| SP | NFC-e obrigatória desde 01/01/2026; **CF-e-SAT proibido** (Port. SRE 79/2024). **Autorizador próprio** | Ver parte de SP | Ver parte de SP | Ver parte de SP | Ver parte de SP | SAT encerrado | Ver parte de SP | Sem inutilização (Ajustes SINIEF 38 e 40/2026) | [F4B-25] [F4B-02] |
| TO | NFC-e na venda a consumidor final não contribuinte; substitui modelo 2 e ECF. SVRS (FAQ cita "SEFAZ-RS") | **Não obrigado** (FAQ P27, P107) | Credenciamento obrigatório (Port. 899/2015), um só para homologação e produção. CSC no portal NFC-e, até 2 ativos | Off-line, decisão do contribuinte, 1º dia útil | **Software, impressora e aplicativo não precisam de cadastro** (P23, P54, P55) | Não | POS permitido se autorizado pela credenciadora e com o CNPJ da loja; **CNPJ da credenciadora obrigatório** no pagamento com cartão (P73, P74) | FAQ contraditória sobre cancelamento: 24 h ou 30 min | [F4B-70] |

**Leitura da tabela em uma frase:** para uma lanchonete pequena do Simples, 15 a 18 UFs exigem só a NFC-e padrão. As exigências fora do padrão estão em SC (PAF), PA e PR (credenciamento do software), AM (responsável técnico), e RS, MT, GO, CE, PB, PE e BA (vinculação do pagamento).

---

### 2. Estados com regra fora do padrão nacional

#### 2.1 Vinculação obrigatória entre pagamento eletrônico e NFC-e

É a exceção que mais pesa para o Lancheiro. O sistema hoje gera Pix estático com confirmação manual, e isso **não atende** a regra onde ela vale.

- **RS — "Nota Integrada", a mais dura.** [Fato] Obrigatória para todos os varejistas desde 01/01/2024, cobrindo cartão, Pix e transferências. O comprovante do pagamento e a NFC-e precisam ser emitidos de forma integrada, com um código comum. A multa é de 300 UPF-RS por equipamento por mês, e as autuações começaram em janeiro de 2026 [F4B-101] [F4B-102] [F4B-103].
  - A isenção do MEI que usa NFF aparece só em blogs [Relato].
  - Para atender, o lojista precisa de POS ou TEF integrado ao PDV e de Pix dinâmico, gerado por um PSP da própria loja e conciliado automaticamente.
  - Certeza **alta**.
- **MT.** [Fato] Port. 262/2023. Restaurantes e lanchonetes (CNAE 5611) estão obrigados desde 01/04/2024. O grupo YA da nota deve trazer tpIntegra=1, CNPJ da adquirente, cAut (no Pix, o end-to-end ID), CNPJReceb e idTermPag. **Pix só com QR dinâmico.** MEI isento [F4B-80]. Certeza **alta**.
- **GO.** [Fato] IN 1.608/2025. Proíbe manter equipamento de pagamento não vinculado. Para receita de até R$ 360 mil, a obrigação começa em **01/02/2027**. MEI, delivery pago em domicílio e venda não presencial estão fora [F4B-78]. Certeza **alta**.
- **CE.** [Fato] IN 87/2025. Cartão e Pix dinâmico vinculados à nota; Pix estático é dispensado. Todo o varejo fica obrigado a partir de **05/04/2027** (IN 107/2026). MEI e delivery estão fora [F4B-48]. Certeza **alta** no texto legal, que foi lido em consolidação de terceiro (LegisWeb).
- **PB.** [Fato] Port. 219/2019. POS não integrado à NFC-e é infração, e o MEI está dispensado [F4B-57]. Certeza **alta**.
- **PE.** [Fato] Dec. 44.650/2017, art. 149-A. O comprovante do cartão deve ser vinculado à NFC-e. Há exceção para optante do Simples, inclusive MEI, e para delivery pago em domicílio (Dec. 47.449/2019 e 47.290/2019), mas a vigência dessas exceções ficou ambígua no texto consolidado [F4B-61] [F4B-62]. Certeza **média**.
- **BA.** [Fato] Proíbe POS não vinculado ao CNPJ do estabelecimento (RICMS art. 107-D §5º). Não exige integração técnica com a nota, só que a maquininha esteja no CNPJ da loja [F4B-47]. Certeza **alta**.
- **Informação da credenciadora sem integração obrigatória:** AL, RN e TO exigem CNPJ da credenciadora, bandeira e número de autorização no grupo de cartão. Isso se resolve com digitação ou com tabela de maquininhas no PDV [F4B-41] [F4B-64] [F4B-70].
- **Nacional.** [Fato] Os campos CNPJReceb, idTermPag e dPag (NT 2023.004) são opcionais no padrão nacional e se tornam obrigatórios por norma estadual [F4B-24]. A NT 2026.006 cria o grupo de vinculação ao split payment (gPgtoVinc) e o evento 110300, com produção em 14/12/2026, sem obrigatoriedade em 2026 [F4B-23] [Relato]. Certeza **média**.

#### 2.2 Credenciamento do software ou do desenvolvedor

- **SC — a mais cara.** [Fato] Exige PAF-NFC-e de desenvolvedora credenciada, com laudo de conformidade emitido por órgão técnico habilitado (OTH). O credenciamento do contribuinte é feito pela própria desenvolvedora. Pode haver um único PAF por estabelecimento, e outros sistemas de venda precisam se integrar a ele [F4B-100] [F4B-99]. As regras novas estão nos Atos DIAT 54/2026 e 56/2026, que não abri.
  - Na prática, o Lancheiro só entra em SC depois de se credenciar como desenvolvedora e pagar um laudo. Não encontrei preço público do laudo.
  - Certeza **alta** quanto à exigência.
- **PA.** [Fato] O software deve ser credenciado na SEFA, com cadastro do fornecedor em sefa.pa.gov.br/nfce (IN 11/2014, art. 18). Além disso, o MEI do PA só emite pela NFF (IN 13/2026), então o Lancheiro não atende MEI no PA [F4B-53] [F4B-55]. Certeza **média-alta**.
- **PR.** [Fato] O fornecedor credencia o sistema emissor (NPF 063/2012), e cada loja registra o uso do aplicativo pelo serviço UPD [F4B-93]. Certeza **alta**.
- **MG e MS.** O credenciamento do desenvolvedor em MG hoje alcança só postos de combustível. Em MS, o desenvolvedor só se credencia no ambiente de homologação [F4B-86] [F4B-82]. Nenhum dos dois é barreira para lanchonete.
- **ES** revogou o credenciamento de desenvolvedor em 2026 [F4B-87].

#### 2.3 Responsável técnico obrigatório (infRespTec)

- **AM** exige o grupo infRespTec em produção desde 2019, com CNPJ, contato, e-mail e telefone da empresa desenvolvedora [F4B-27] [Relato]. Certeza **média**.
- MG exige o grupo só para sistemas de postos [F4B-86].
- **Consequência:** o Lancheiro precisa ter CNPJ para atuar no AM. O ideal é sempre preencher o grupo com o CNPJ da empresa dona do SaaS nas UFs que o aceitam. Há relato de que preencher onde a UF não exige pode gerar a Rejeição 225 [F4B-27]; por isso o preenchimento deve ser configurável por UF.

#### 2.4 MEI com regra própria

**Regra nacional a partir de 01/01/2027.** [Fato]
- A Resolução CGSN 190/2026 reescreve o art. 106 da Resolução CGSN 140/2018: "O MEI deverá emitir os documentos fiscais nas vendas e nas prestações de serviços realizadas". Para mercadorias, a norma recomenda a Nota Fiscal Fácil (NFF) gratuita [F4B-08] [F4B-11].
- O Decreto 13.140/2026 (art. 2º) e a Resolução CGSN 195/2026 permitem que a DASN-Simei sirva como documento fiscal eletrônico nas vendas a consumidor final pessoa física [F4B-09] [F4B-10].
- Resultado: o MEI que vende lanche para pessoa física continua sem precisar de NFC-e. Na venda para CNPJ, precisa de NF-e.
- Há uma divergência na NFC-e do MEI. Um resumo do texto da Res. 190 (LegisWeb) fala em "destacar IBS e CBS". A NT 2026.005 diz que o MEI (CRT 4) **não informa** o grupo IBS/CBS [F4B-05] [F4B-11]. Siga a NT, que é a regra de validação.
- Certeza **média-alta**. O texto do art. 106-C da Res. 195/2026 só foi lido em fontes secundárias.

**Regras estaduais que fogem do comum:**
- **PA:** MEI emite só pela NFF.
- **RJ:** a cartilha diz que o MEI não pode emitir NFC-e.
- **PI:** dispensa também a ME (microempresa), não só o MEI.
- **MG:** o portal inclui o MEI na obrigação. Ainda não encontrei como isso se concilia com a LC 123.
- **RR:** quem compra até R$ 60 mil por ano pode usar modelo 2.

#### 2.5 Contingência e limites diferentes

- **Prazo de transmissão de 24 h**, em vez do 1º dia útil seguinte: PR, PE, PI, RR, RO, AP, PA e MA (no texto antigo). **Use 24 h como padrão em todo o país**, que atende a todos.
- **MS** limita a contingência a 20% das NFC-e autorizadas por semestre.
- **EPEC** (Evento Prévio de Emissão em Contingência) existe em AL, RN e MA. GO diz expressamente que não adotou. Não vale a pena implementar.
- **Identificação do consumidor abaixo de R$ 10.000:** AL e BA a partir de R$ 500; MT e PE a partir de R$ 1.000.
- **Teto de valor da NFC-e:** AC veda a NFC-e a partir de R$ 100.000. O teto nacional é R$ 200.000.
- **Cancelamento:** TO, PA e RO têm textos que falam em 24 h, contra os 30 min do Ajuste. Use 30 min, que é o menor prazo e vale em todo lugar.

---

### 3. O que é igual no país e o que vira configuração por UF

#### 3.1 Igual em todo o país (implementar uma vez)

- Leiaute XML 4.00 da NF-e/NFC-e, com o pacote de schemas vigente (PL 010i, de 07/12/2026), assinatura com certificado A1 da loja e emissão **síncrona**. A NT 2023.002 v1.02 encerra a emissão assíncrona [F4B-02].
- Regras do Ajuste SINIEF 19/16 [F4B-01]:
  - contingência off-line com tpEmis 9;
  - cancelamento em até 30 min;
  - cancelamento por substituição em até 168 h;
  - identificação obrigatória a partir de R$ 10.000 ou quando o consumidor pede;
  - **identificação com endereço em toda venda não presencial desde 03/08/2026** (Ajuste SINIEF 9/26), o que afeta o delivery do Lancheiro;
  - NFC-e vedada a partir de R$ 200.000;
  - DANFE pode ser enviado por meio eletrônico se o consumidor concordar.
- Para MEI (CRT 4), GTIN, CEST e NCM são facultativos (cl. 4ª, XIII) [F4B-01].
- Grupo de pagamento (YA) obrigatório, com "90 = sem pagamento" quando não houver pagamento. Evento ECONF disponível [F4B-24].
- Grupos IBS/CBS da Reforma, cClassTrib e campos do Simples (NT 2025.002 e NT 2026.005), iguais em todas as UFs [F4B-02] [F4B-05].
- QR Code v3 (NT 2025.001): na emissão normal leva só a chave e dispensa o CSC. Em contingência, leva uma assinatura de campos [F4B-15] [Relato, médio].

#### 3.2 Configuração por UF (tabela `uf_config`)

**Autorizador e endereços**
- Autorizador: SVRS ou próprio, com URLs dos web services de produção e homologação [F4B-03].
- URL do QR Code e URL de consulta por chave, nos dois ambientes. A tabela oficial fica no Portal da NF-e, que não abriu por erro de certificado neste ambiente. Copie-a de lá.

**QR Code e CSC**
- Versão do QR Code aceita (2 ou 3). A regra ZX02-220 rejeita v3 em UF que não a aceita [F4B-15].
- Se a UF ainda exige CSC: CSC e ID do token passam a ser **dados da loja**, cadastrados pelo lojista. O sistema mostra o link de geração de cada UF, listado na tabela da seção 1.

**Prazos e contingência**
- Prazo de transmissão em contingência: padrão 24 h; MS com limite de 20% por semestre.
- Prazo de cancelamento (padrão 30 min) e prazo de cancelamento por substituição (168 h).
- Se a UF aceita EPEC. Não implementar.
- Se a UF ainda aceita inutilização de numeração. AC, BA e SP não aceitam mais (Ajustes SINIEF 38 e 40/2026) [F4B-02].

**Valores-limite**
- Valor a partir do qual o consumidor tem de ser identificado: R$ 10.000 como padrão; AL e BA R$ 500; MT e PE R$ 1.000.
- Teto da NFC-e: R$ 200.000; AC R$ 100.000.

**Responsável técnico**
- Se o grupo infRespTec é obrigatório (AM), proibido ou opcional.
- Se o CSRT é exigido. Não encontrei UF que o exija.

**Pagamento**
- Nível de integração exigido:
  - "nenhum";
  - "dados da credenciadora": CNPJ, bandeira e cAut (AL, RN, TO);
  - "POS no CNPJ da loja" (BA);
  - "integração obrigatória" (RS, MT, GO, CE, PB, PE).
- Para cada nível: data de início por faixa de receita ou CNAE, isenções (MEI, NFF, delivery, Pix estático) e campos obrigatórios (tpIntegra, CNPJ da instituição, cAut/e2eid, CNPJReceb, idTermPag, dPag).

**Software e MEI**
- Exigência de credenciamento do software ou PAF (SC, PA, PR). Se a exigência ainda não foi cumprida, a UF fica bloqueada para venda.
- Regra do MEI na UF: "opcional", "só NFF" (PA) ou "não pode" (RJ). Se a regra for "só NFF" ou "não pode", o MEI daquela UF não emite pelo Lancheiro.

**Tributação estadual: dados de cada loja, não da UF**
- Os campos abaixo **não** devem ficar na `uf_config`. Eles moram no cadastro de produto e na configuração fiscal da loja, preenchidos com orientação do contador:
  - alíquota interna de ICMS e FCP (Fundo de Combate à Pobreza);
  - ST e CEST;
  - cBenef (código de benefício fiscal, exigido em algumas UFs quando há benefício).
- O Lancheiro não tenta manter alíquotas de 27 UFs. Para lanchonete do Simples isso quase não importa, porque o ICMS vai no DAS e a nota usa CSOSN sem destaque de ICMS.

---

### 4. Substituição tributária de bebidas e alimentos

**Como funciona.** [Fato]
- A ST interestadual depende de acordo entre as UFs (protocolo ou convênio). Base de cálculo, MVA e outros pontos seguem a legislação da UF de destino (Convênio ICMS 142/2018, cláusulas 2ª, 11ª e 14ª) [F4B-19].
- O Convênio 142/2018 vale também para optantes do Simples (cláusula 3ª) [F4B-19].
- Os segmentos que interessam à lanchonete são:
  - 02: bebidas alcoólicas, exceto cerveja e chope;
  - **03: cervejas, chopes, refrigerantes, águas e outras bebidas**;
  - 17: produtos alimentícios;
  - **23: sorvetes e preparados**.
- Certeza **alta**.

**Protocolo ICMS 11/91 (cerveja, chope, refrigerante, água, gelo, energéticos).** [Fato]
- Todas as 27 UFs aparecem como signatárias, com exclusões parciais [F4B-17]:
  - SC excluída para água desde 03/2020;
  - RR excluído para água desde 02/2023;
  - RS denunciou o protocolo para a posição 2201 (águas) desde 10/2022;
  - AL tem regra própria para água em embalagem menor que 10 L desde 11/2026.
- A MVA não é única. Para AC, AL, AM, BA, GO, MT, MG, PR, PE, RS, SC e SP, a MVA-ST vem da legislação interna (§4º).
- Certeza **alta**.

**Protocolo ICMS 20/05 (sorvetes).** [Fato]
- Signatários atuais: AC, AL, AP, AM, BA, ES, GO, MA, MT, MS, MG, PA, PB, PR, PE, RJ, RN, RO, RR, SC, SE e DF.
- **RS saiu em 06/2024; SP e TO saíram em 07/2026.** PI não aparece no preâmbulo.
- MVA original de 70% para sorvete, ajustada pela fórmula. Para AL, MT, MG, PR e SC, a MVA vem da legislação interna [F4B-18].
- Certeza **alta**.
- A saída de SP do protocolo interestadual não significa que SP não tenha ST interna de sorvete. Não verifiquei, e a parte de SP deve confirmar.

**O que isso significa para a lanchonete.**
- A loja quase sempre **compra** bebida e sorvete com o ICMS-ST já retido pelo fabricante ou distribuidor. Na **venda ao consumidor**, não calcula nada: emite com CFOP 5.405 e CSOSN 500 (Simples) ou CST 60 (regime normal). A MVA só importa para quem retém, que é o fornecedor.
- Os casos em que a loja paga algo são dois, e ambos se resolvem por guia, fora da NFC-e e com o contador:
  - compra interestadual sem retenção;
  - antecipação na entrada, regra de cada UF.
- O lanche preparado na própria loja normalmente sai com CFOP 5.102 e CSOSN 102 no Simples.
- Certeza **média-alta**. É prática corrente, não está em um texto único.

**Como um sistema pequeno lida com isso sem manter tabela própria.**
1. **Padrão recomendado:** cada produto tem NCM, CEST, CFOP, CSOSN/CST, origem, CST de IBS/CBS e cClassTrib. O Lancheiro oferece modelos prontos ("Bebida para revenda com ST", "Lanche preparado", "Sorvete para revenda"), e o contador da loja confirma uma vez. O sistema valida coerências simples:
   - CSOSN 500 exige CEST;
   - CFOP 5.405 combina com CSOSN 500;
   - MEI (CRT 4) usa só CSOSN 102 ou 500 e tem NCM facultativo.
2. **Adaptador opcional de API de tributação**, para sugerir NCM, CEST, ST e CSOSN pelo código de barras ou pela descrição. O lojista contrata e cola a chave, o que respeita a regra 2.
   - Único preço público encontrado: **Unique Sistemas "API NCM / Tributação"**. Planos Starter R$ 49/mês (500 classificações), Pro R$ 149/mês (2.500) e Business R$ 399/mês (10.000); excedente a R$ 0,15; sandbox sem custo [F4B-20].
   - Tributei, AceleraAPI e API Fácil NFe têm APIs parecidas, sem preço público [F4B-30].
   - A sugestão de uma API não substitui a validação do contador.

---

### 5. Reforma tributária (IBS e CBS) na NF-e/NFC-e

**Linha do tempo**

| Data | O que acontece | Quem | Fonte | Certeza |
|---|---|---|---|---|
| 01/01/2026 | Ano de teste: CBS 0,9% (art. 346) e IBS 0,1% (art. 343). Recolhimento dispensado para quem cumpre as obrigações acessórias (art. 348) | Regime normal (CRT 3) | [F4B-13] [F4B-14] | Alta |
| 2026 | Simples e MEI fora do teste, sem destaque de IBS/CBS (Ato Conjunto RFB/CGIBS 4/2026, art. 1º §1º) | CRT 1, 2 e 4 | [F4B-31] [Relato da busca citando gov.br] | Média-alta |
| 2026 até hoje | A regra UB12-10 (Rejeição 1115: item sem grupo IBS/CBS) vale só em homologação. Em produção, passou para "implementação futura" na v1.51 e continua assim | Todos | [F4B-07] [Relato] | Média |
| 03/08/2026 | Identificação e endereço do consumidor em toda venda não presencial (Ajuste SINIEF 9/26). Não é da Reforma, mas muda o delivery | Todos | [F4B-01] | Alta |
| 14/12/2026 | NT 2025.002 v1.60, etapa 1: schema novo (PL 010i), campos quase todos opcionais e ajustes de validação. Entram também NT 2026.005 (Simples), NT 2026.006 (vinculação ao split payment) e NT 2026.008 (valor líquido) | Todos | [F4B-02] [F4B-06] | Alta (datas no portal SVRS) |
| 01/01/2027 | CBS cobrada de verdade; PIS e Cofins deixam de existir. IBS fica em 0,1% (0,05% estadual e 0,05% municipal) em 2027 e 2028 (arts. 344 e 347). **Simples passa a informar IBS/CBS**. MEI continua sem o grupo | Todos | [F4B-13] [F4B-05] [F4B-08] | Alta |
| 01/01/2027 | MEI: documento fiscal obrigatório; DASN-Simei serve como documento na venda a pessoa física | MEI | [F4B-09] [F4B-10] | Média-alta |
| 01–31/03/2027 | Janela para o Simples optar por IBS/CBS "por fora" no 2º semestre de 2027 | Simples | [F4B-08] | Alta |
| 22/03/2027 | NT 2025.002 v1.60, etapa 2 de regras de validação | Todos | [F4B-02] [F4B-06] | Alta (data) / média (conteúdo) |
| 26/04/2027 | NT 2025.002 v1.60, etapa 3, incluindo UB12-05 e UB18-20 [Relato] | Todos | [F4B-06] | Média |
| 2029–2032 | ICMS e ISS reduzidos aos poucos; IBS sobe | Todos | [F4B-13] | Alta |
| 2033 | ICMS e ISS extintos | Todos | [F4B-13] | Alta |

**O que a NT 2026.005 pede da NFC-e do Simples** [F4B-05] [Relato do conteúdo; data de produção confirmada em F4B-02]:
- `tpRegimeIBSCBS` no emitente. Só é informado se o optante escolheu recolher IBS/CBS pelo regime regular.
- `cAtivSN` no item: código de atividade do Simples.
- Grupo `gTribSN`, com `pIBSSN`/`vIBSSN` e `pCBSSN`/`vCBSSN` (alíquota efetiva e valor), e totais `vIBSSN`/`vCBSSN`.
- Rejeições 1275, 1276, 1277 e 1284 conferem as somas.
- O MEI (CRT 4) **não informa** o grupo IBS/CBS.
- A NT **não fixa a data de rejeição** pela falta dos campos. O evento 412140 ainda não tem data.

**O que o Lancheiro precisa ter pronto, com datas:**

1. **Antes da primeira NFC-e em produção** (o sistema ainda não emite):
   - Usar o leiaute da NT 2025.002 v1.61 e da NT 2026.005, com o pacote de schemas de 07/12/2026.
   - Não construir sobre o leiaute antigo para depois migrar.
2. **Cadastro do produto:**
   - CST de IBS/CBS e cClassTrib, escolhidos na tabela oficial (consulta on-line em dfe-portal.svrs.rs.gov.br/CFF/ClassificacaoTributaria [F4B-02]);
   - `cAtivSN`;
   - indicação de ST para o ICMS.
3. **Cadastro da loja:**
   - CRT (1, 2, 3 ou 4);
   - opção "IBS/CBS por fora" e semestre de vigência;
   - alíquota efetiva de IBS e CBS do Simples no mês.
   - Recomendação: no início, a loja **informa** a alíquota efetiva, copiada do PGDAS ou passada pelo contador. Calcular a partir da RBT12 e da partilha do anexo fica para depois. Certeza **média** sobre a fórmula exata, que não li no texto da LC 123 alterada.
4. **Até 01/01/2027:** gerar `gTribSN` em toda NFC-e de loja CRT 1 ou 2. Gerar o grupo IBSCBS completo (gIBSUF, gIBSMun, gCBS) em loja de regime normal ou que optou "por fora". Não gerar nada para MEI.
5. **Até 22/03/2027 e 26/04/2027:** passar nos testes de homologação das etapas 2 e 3. Acompanhar as novas versões da NT, que mudaram sete vezes em 2026 (v1.52 a v1.61).
6. **Split payment (NT 2026.006):** os campos já existem e são opcionais. Deixe o grupo gPgtoVinc preparado no adaptador de Pix dinâmico para quando o split for obrigatório. Não há data, prevista para 2027 ou depois [F4B-23].

---

### 6. Ordem proposta de abertura dos estados depois de SP

**Critério:** primeiro o que se reaproveita (integração SVRS), depois os autorizadores próprios simples, e por último os estados que exigem integração de pagamento ou credenciamento do software. Dentro de cada grupo, os mercados maiores vêm antes.

| Ordem | UF | Esforço | Motivo |
|---|---|---|---|
| 1 | **MG** | Baixo-médio | Autorizador próprio (outro conjunto de URLs), mas sem credenciamento de software para lanchonete e sem integração de pagamento. Mercado grande; o modelo 2 acabou em 08/2026, o que gera demanda agora |
| 2 | **RJ, ES, DF** (primeiro bloco SVRS) | Baixo, médio na 1ª UF SVRS | Uma integração SVRS serve para todas. Sem credenciamento de software nem integração de pagamento. No RJ, o MEI não emite NFC-e |
| 3 | **MS** | Baixo | Autorizador próprio, regras padrão. Atenção ao limite de 20% de contingência por semestre |
| 4 | **AC, AP, RO, TO, PI, SE, RR, MA, RN** (resto do bloco SVRS) | Baixo cada | Só configuração: URLs, prazos e limites. RN e TO pedem dados da credenciadora (digitação ou tabela de POS). AC sem inutilização |
| 5 | **AL, BA** | Baixo-médio | SVRS. Identificação a partir de R$ 500; AL pede CNPJ e bandeira da credenciadora; BA exige POS no CNPJ da loja (orientar o lojista) e não aceita inutilização |
| 6 | **PR** | Médio | Autorizador próprio; credenciamento do sistema emissor pelo fornecedor (NPF 063/2012) e pedido de uso pela loja (UPD); contingência de 24 h. Exige empresa aberta |
| 7 | **AM** | Médio | Autorizador próprio, regras de validação exclusivas (NT 2023.003) e responsável técnico obrigatório. Exige CNPJ do Lancheiro |
| 8 | **PA** | Médio | Software credenciado na SEFA. MEI do PA fica fora (só NFF) |
| — | **Construir o módulo de pagamento integrado** | Alto, uma vez | Pix dinâmico pelo PSP do lojista, com credencial gerada por ele e e2eid na nota, mais POS ou TEF integrado. Depois disso, as UFs abaixo caem para médio |
| 9 | **PE, PB** | Médio, depois do módulo | SVRS. PE tem exceção para o Simples com vigência a confirmar; PB proíbe POS não integrado |
| 10 | **GO** | Médio-alto | Autorizador próprio; integração obrigatória para receita até R$ 360 mil a partir de 01/02/2027 |
| 11 | **CE** | Médio-alto | SVRS; integração obrigatória para todo o varejo a partir de 05/04/2027; Pix estático e delivery dispensados |
| 12 | **MT** | Alto | Autorizador próprio; CNAE 5611 obrigado desde 2024; Pix só dinâmico; identificação a partir de R$ 1.000 |
| 13 | **RS** | Alto | "Nota Integrada" para todos, inclusive Pix e transferências; multa por equipamento por mês; fiscalização ativa |
| 14 | **SC** | Muito alto | PAF-NFC-e de desenvolvedora credenciada, com laudo de OTH e regras de 2026 (Atos DIAT 54 e 56/2026). Abrir só com receita que pague o laudo |

**Observação para o MEI:** em todas as UFs, o Lancheiro pode atender o MEI **sem emitir nota** na venda a pessoa física, com o PDV e o relatório de vendas que alimenta a DASN-Simei. Isso permite vender o produto em qualquer estado antes de abrir a NFC-e ali. Certeza **média-alta**.

---

### 7. Vender o SaaS para lojas de outros estados gera obrigação nesses estados?

**Resposta fechada: não.** O Lancheiro não precisa de inscrição estadual, não recolhe ICMS nem DIFAL e não se cadastra em outros estados ou municípios.

**Base legal:**
1. **[Fato] O SaaS é serviço sujeito ao ISS**, enquadrado em um destes itens da lista anexa à LC 116/2003:
   - **item 1.05**: "licenciamento ou cessão de direito de uso de programas de computação", que é o enquadramento mais usado para SaaS;
   - **item 1.03**: "processamento, armazenamento ou hospedagem de dados [...] e sistemas de informação".

   Nenhum dos dois está entre as exceções do art. 3º, então **o ISS é devido no município do estabelecimento prestador**, Araras. A alíquota mínima é de 2% (art. 8º-A) [F4B-21]. Certeza **alta**.
2. **[Fato] O ICMS não incide sobre software.** O STF decidiu nas ADIs 5659 e 1945 (fev/2021) que incide só o ISS sobre licenciamento ou cessão de uso de software, padronizado ou por encomenda, com efeitos a partir de 03/03/2021 [F4B-22]. Com isso o **Convênio ICMS 106/2017 não se aplica**: ele regulava ICMS sobre bens e mercadorias digitais, e esse ICMS foi afastado. Há relato de ADI própria contra o convênio (ADI 5958) [Relato]. Certeza **alta**.
3. **DIFAL** é diferencial de alíquota do ICMS (EC 87/2015). Sem ICMS, não existe DIFAL. Pelo mesmo motivo, **não há inscrição estadual** a fazer em nenhuma UF. Certeza **alta**.
4. **[Fato] A partir de 2027, a CBS (federal) incide sobre o serviço.** O IBS começa em 0,1% e sobe de 2029 a 2033. O local da operação para serviços e bens imateriais é o **domicílio principal do adquirente** (LC 214/2025, art. 11, X, na redação da LC 227/2026), ou seja, o estado e o município de cada lanchonete cliente [F4B-13]. Certeza **alta**.
   - Isso **não** gera inscrição em cada estado: o IBS é apurado e recolhido de forma centralizada, perante o Comitê Gestor.
   - Se o Lancheiro for do Simples Nacional, IBS e CBS vão no DAS, salvo opção "por fora".
5. **Documento fiscal do SaaS:** NFS-e de padrão nacional. Para ME e EPP do Simples, ela é obrigatória desde 01/11/2026 (Res. CGSN 191/2026), com IBS/CBS a partir de 01/01/2027 [F4B-30] [F4B-08]. Certeza **média-alta**: a notícia sobre a NFS-e foi lida em trecho de busca do gov.br.

**Riscos residuais:**
- Município que exija cadastro de prestador de fora (tipo CPOM). Não verifiquei para Araras nem para outros municípios. O ISS dos itens 1.03 e 1.05 continua devido em Araras, mas alguns municípios tentam reter o imposto. Certeza **média**.
- Escolha entre o item 1.05 e o 1.03 na inscrição municipal, e o anexo do Simples (III ou V, com fator R). Isso fica para o contador.

---

### Pontos para validar com contador (em ordem de risco)

1. **Pix estático com confirmação manual nas UFs com integração obrigatória.**
   - Minha resposta: não atende em RS, MT e GO, nem no CE a partir de 05/04/2027. Lá a loja precisa de Pix dinâmico conciliado e POS ou TEF integrado. MEI está fora em MT, GO, CE e PB; no RS a isenção do MEI só aparece em blogs.
   - Certeza: alta para RS e MT; média para a isenção do MEI no RS.
   - Base: Dec. RS 56.670/22 e IN DRP 45/98, item 29.5; Port. MT 262/2023; IN GO 1.608/2025; IN CE 87/2025.
   - Pergunta: "Uma lanchonete do Simples no RS, ou um MEI no RS, que recebe Pix pelo QR estático da própria chave e confirma manualmente está em infração da Nota Integrada? E se usar Pix dinâmico gerado pelo PSP dela, com o e2eid na nota?"
2. **MEI e documento fiscal a partir de 2027.**
   - Minha resposta: na venda a pessoa física, a DASN-Simei basta (Dec. 13.140/2026 e Res. CGSN 195/2026). Na venda a CNPJ, é preciso NF-e. A NFC-e é opcional e sai sem o grupo IBS/CBS.
   - Certeza: média-alta.
   - Base: LC 123, art. 26 §6º, II (redação da LC 214); Res. CGSN 140, arts. 106 a 106-C; NT 2026.005.
   - Pergunta: "A partir de 01/01/2027, o MEI lanchonete precisa emitir algo por venda a consumidor pessoa física, ou a DASN-Simei cobre tudo? Há UF que ainda exige NFC-e do MEI (MG? PA só NFF?)."
3. **Alíquota efetiva de IBS/CBS no grupo gTribSN da NFC-e do Simples.**
   - Minha resposta: a loja informa mensalmente a alíquota efetiva, copiada do PGDAS ou passada pelo contador.
   - Certeza: média.
   - Base: NT 2026.005; LC 123 com as alterações da LC 214 e da LC 227.
   - Pergunta: "Como calcular pIBSSN e pCBSSN por item para uma lanchonete do Anexo I em 2027? Quem fornece esse número todo mês?"
4. **Delivery e identificação do consumidor.**
   - Minha resposta: desde 03/08/2026, toda NFC-e de venda não presencial (pedido pelo cardápio digital ou WhatsApp) precisa do CPF e do endereço do consumidor.
   - Certeza: média-alta.
   - Base: Ajuste SINIEF 19/16, cl. 4ª, VII, "c" (Ajuste SINIEF 9/26).
   - Pergunta: "O pedido pelo cardápio digital com retirada no balcão é venda não presencial? Se o cliente não informar CPF, emito NF-e, emito NFC-e sem CPF ou recuso?"
5. **ST de bebidas e sorvete na revenda pela lanchonete.**
   - Minha resposta: CFOP 5.405 com CSOSN 500 (Simples) ou CST 60, com CEST obrigatório. Nada a calcular na venda.
   - Certeza: média-alta.
   - Base: Conv. ICMS 142/2018; Prot. ICMS 11/91 e 20/05.
   - Pergunta: "Em SP, depois da saída do Protocolo 20/05 em 07/2026, o sorvete continua com ST interna? Nas UFs que saíram para água (RS, SC, RR), como fica a água mineral?"
6. **Enquadramento do SaaS.**
   - Minha resposta: ISS em Araras, item 1.05 (ou 1.03). Sem ICMS, sem DIFAL e sem inscrição em outros estados. CBS a partir de 2027 e IBS no destino, de forma centralizada.
   - Certeza: alta.
   - Base: LC 116, art. 3º e itens 1.03 e 1.05; STF, ADIs 5659 e 1945; LC 214, art. 11, X.
   - Pergunta: "Qual item da lista de Araras e qual anexo do Simples (III ou V, fator R) para SaaS de PDV? Algum município de cliente pode exigir cadastro ou reter ISS?"
7. **Responsável técnico e CNPJ.**
   - Minha resposta: para emitir no AM (e com cautela em todas as UFs), o Lancheiro precisa de CNPJ próprio para o grupo infRespTec. O credenciamento de software no PR, no PA e em SC também exige empresa.
   - Certeza: média.
   - Base: NT 2018.005 (não aberta); legislações do PR, PA e SC.
   - Pergunta: "Abrir a empresa antes da primeira NFC-e em produção é obrigatório? Qual CNAE e qual natureza jurídica facilitam esses credenciamentos?"

---

### Fontes

- [F4B-01] Confaz — Ajuste SINIEF 19/16 (NFC-e), texto consolidado — https://www.confaz.fazenda.gov.br/legislacao/ajustes/2016/AJ_019_16 — acessado em 2026-12-09
- [F4B-02] Portal DF-e SVRS — Documentos NF-e/NFC-e (NT 2025.002 v1.60/v1.61, NT 2026.005, 2026.006, 2026.008, 2026.011, 2023.002 v1.02, tabela cClassTrib) — https://dfe-portal.svrs.rs.gov.br/Nfe/Documentos — acessado em 2026-12-09
- [F4B-03] Portal DF-e SVRS — NFC-e, Serviços (web services; autorizadores próprios AM, GO, MS, MT, PR, RS, SP) — https://dfe-portal.svrs.rs.gov.br/NFCE/Servicos — acessado em 2026-12-09
- [F4B-04] Portal DF-e SVRS — NFC-e, avisos — https://dfe-portal.svrs.rs.gov.br/Nfce — acessado em 2026-12-09
- [F4B-05] [Relato] Tax360 — NT 2026.005 v1.00, Simples Nacional na NF-e e NFC-e — https://www.tax360.com.br/conteudo/nt-nfe-nfce-2026-005-v100-simples-nacional — acessado em 2026-12-09
- [F4B-06] [Relato] Omie — NF-e versão 1.60 e Reforma Tributária: cronograma — https://www.omie.com.br/blog/nf-e-versao-1-60-cronograma-reforma-tributaria/ — acessado em 2026-12-09
- [F4B-07] [Relato] Tax360 — NT 2025.002 v1.52 — https://www.tax360.com.br/conteudo/nt-nfe-nfce-2025-002-rtc-v152 — acessado em 2026-12-09
- [F4B-08] Receita Federal — CGSN atualiza regras do Simples para a Reforma (Res. CGSN 190 e 191/2026) — https://www.gov.br/receitafederal/pt-br/assuntos/noticias/2026/agosto/cgsn-atualiza-regras-do-simples-nacional-para-adequacao-a-reforma-tributaria-do-consumo — acessado em 2026-12-09
- [F4B-09] Receita Federal — Novas medidas simplificam obrigações para nanoempreendedores e MEIs — https://www.gov.br/receitafederal/pt-br/assuntos/noticias/2026/outubro/novas-medidas-simplificam-obrigacoes-da-reforma-tributaria-para-nanoempreendedores-e-meis — acessado em 2026-12-09
- [F4B-10] Planalto — Decreto nº 13.140, de 21/10/2026 — https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2026/decreto/d13140.htm — acessado em 2026-12-09
- [F4B-11] LegisWeb (republicação) — Resolução CGSN nº 190/2026 — https://www.legisweb.com.br/legislacao/?id=499102 — acessado em 2026-12-09
- [F4B-12] Planalto — LC 123/2006 — https://www.planalto.gov.br/ccivil_03/leis/lcp/lcp123.htm — acessado em 2026-12-09
- [F4B-13] Planalto — LC 214/2025 (arts. 11, 343, 344, 346, 347, 348) — https://www.planalto.gov.br/ccivil_03/leis/lcp/lcp214.htm — acessado em 2026-12-09
- [F4B-14] Ministério da Fazenda — Receita Federal e Comitê Gestor do IBS orientam sobre a entrada em vigor (comunicado conjunto, 02/12/2025) — https://www.gov.br/fazenda/pt-br/assuntos/noticias/2025/dezembro/receita-federal-e-comite-gestor-do-ibs-orientam-sobre-entrada-em-vigor-do-novo-sistema-de-tributacao — acessado em 2026-12-09
- [F4B-15] [Relato] TecnoSpeed — NT 2025.001, QR Code da NFC-e versão 3 (PDF oficial em https://www.nfe.fazenda.gov.br/portal/exibirArquivo.aspx?conteudo=trSXReoZPuY%3D não abriu por erro de certificado) — https://blog.tecnospeed.com.br/nota-tecnica-2025-001-nfc-e-qr-code/ — acessado em 2026-12-09
- [F4B-16] [Relato] Inventti — Ajuste SINIEF 09/2026: endereço em operações não presenciais — https://inventti.com.br/ajuste-sinief-no-09-2026-nfc-e-passa-a-exigir-endereco-em-operacoes-nao-presenciais/ — acessado em 2026-12-09
- [F4B-17] Confaz — Protocolo ICMS 11/91 — https://www.confaz.fazenda.gov.br/legislacao/protocolos/1991/pt011_91 — acessado em 2026-12-09
- [F4B-18] Confaz — Protocolo ICMS 20/05 — https://www.confaz.fazenda.gov.br/legislacao/protocolos/2005/pt020_05 — acessado em 2026-12-09
- [F4B-19] Confaz — Convênio ICMS 142/18 — https://www.confaz.fazenda.gov.br/legislacao/convenios/2018/CV142_18 — acessado em 2026-12-09
- [F4B-20] Unique Sistemas — API NCM / Tributação (planos e preços) — https://uniquesistemas.com.br/api-tributacao/ — acessado em 2026-12-09
- [F4B-21] Planalto — LC 116/2003 (art. 3º, art. 8º-A, itens 1.03 e 1.05) — https://www.planalto.gov.br/ccivil_03/leis/lcp/lcp116.htm — acessado em 2026-12-09
- [F4B-22] STF — Plenário modula decisão sobre tributação de software (ADIs 5659 e 1945) — https://noticias.stf.jus.br/postsnoticias/plenario-modula-decisao-sobre-tributacao-de-software/ ; e STF invalida ICMS sobre software em SP — https://portal.stf.jus.br/noticias/verNoticiaDetalhe.asp?idConteudo=470671&tip=UN — acessado em 2026-12-09 (conteúdo lido via resultado de busca)
- [F4B-23] [Relato] TOTVS — NT 2026.006, vinculação de pagamento e split payment — https://www.totvs.com/blog/fiscal-clientes/reforma-tributaria-nt-2026-006-traz-novas-regras-para-o-split-payment/ — acessado em 2026-12-09
- [F4B-24] [Relato] TecnoSpeed — NT 2023.004 (CNPJReceb, idTermPag, dPag, ECONF) — https://blog.tecnospeed.com.br/nf-e-e-nfc-e-nota-tecnica-2023-004-evento-de-conciliacao-financeira-econf-outros-campos-e-regras/ — acessado em 2026-12-09
- [F4B-25] [Relato] TecnoSpeed — SEFAZ-SP Portaria SRE 79/2024, fim do CF-e-SAT — https://blog.tecnospeed.com.br/sefaz-sp-portaria-sre/ — acessado em 2026-12-09
- [F4B-27] [Relato] TecnoSpeed — Informações do responsável técnico — https://blog.tecnospeed.com.br/informacoes-do-responsavel-tecnico/ — acessado em 2026-12-09
- [F4B-28] [Relato] SWFast — Servidor NFC-e por estado — https://atendimento.swfast.com.br/hc/pt-br/articles/6402184593307-Como-funciona-o-servidor-NFC-e-por-estado — acessado em 2026-12-09
- [F4B-30] Receita Federal — NFS-e Nacional obrigatória para ME e EPP do Simples a partir de 01/11/2026 — https://www.gov.br/receitafederal/pt-br/assuntos/noticias/2026/agosto/simples-nacional-nfs-e-nacional-sera-obrigatoria-para-me-e-epp-a-partir-de-1o-de-novembro-de-2026 — acessado em 2026-12-09 (lido em trecho de busca). APIs sem preço público: https://tributei.net/ , https://aceleraapi.com.br/docs/fiscal , https://www.apifacilnfe.com.br/
- [F4B-31] [Relato] Resultado de busca no gov.br citando o Ato Conjunto RFB/CGIBS nº 4/2026, art. 1º §1º (Simples só a partir de 01/01/2027) — https://www.gov.br/nfse/pt-br/noticias/cgnfs-e-orienta-sobre-os-prazos-para%20destaque-de-ibs-cbs-nas-notas-fiscais-de-servico — acessado em 2026-12-09
- [F4B-40] LegisWeb — RICMS/AC, arts. 261-A a 261-R (Dec. 7.668/2021) — https://www.legisweb.com.br/legislacao/?id=407738 — acessado em 2026-12-09
- [F4B-41] LegisWeb — AL, IN SEF 23/2017 consolidada — https://www.legisweb.com.br/legislacao/?id=343077 — acessado em 2026-12-09
- [F4B-42] SEFAZ-AL — FAQ NFC-e, informações técnicas — https://www.sefaz.al.gov.br/nise/faq/documentos-fiscais-nfc-e/516-6-informacoes-tecnicas — acessado em 2026-12-09
- [F4B-43] SEFAZ-AP — Perguntas frequentes — https://sefaz.portal.ap.gov.br/pergunta — acessado em 2026-12-09
- [F4B-44] LegisWeb — RICMS/AP, Anexo XXX — https://www.legisweb.com.br/legislacao/?id=279851 — acessado em 2026-12-09
- [F4B-45] SEFAZ-AM — Como aderir à NFC-e — https://portalnfce.sefaz.am.gov.br/empresario/como-aderir-a-nfc-e/ — acessado em 2026-12-09
- [F4B-46] SEFAZ-AM — Decreto 46.025/2022 — https://sistemas.sefaz.am.gov.br/get/Normas.do?metodo=viewDoc&uuidDoc=6b4c16aa-e115-44d9-bad8-126d4ed09b00 — acessado em 2026-12-09
- [F4B-47] SEFAZ-BA — RICMS-BA (Dec. 13.780/12), texto atualizado — https://mbusca.sefaz.ba.gov.br/DITRI/normas_complementares/decretos/decreto_2012_13780_ricms_texto_2021.pdf — acessado em 2026-12-09
- [F4B-48] LegisWeb — CE: Dec. 35.061, IN 87/2025, IN 27/2016 — https://www.legisweb.com.br/legislacao/?id=481166 ; https://www.legisweb.com.br/legislacao/?id=444590 ; https://www.legisweb.com.br/legislacao/?id=320010 — acessado em 2026-12-09
- [F4B-51] LegisWeb — MA, RA GABIN 13/2025 e 19/2025 — https://www.legisweb.com.br/legislacao/?id=477572 — acessado em 2026-12-09
- [F4B-52] [Relato] Coaf Digital — RICMS/MA, Título IV, Capítulo III-A — https://coafdigital.com.br/ricmsma__titulo_4__capitulo_3a_3165.html — acessado em 2026-12-09
- [F4B-53] LegisWeb — PA, IN SEFA 11/2014 — https://www.legisweb.com.br/legislacao/?id=272878 — acessado em 2026-12-09
- [F4B-54] LegisWeb — PA, IN 3/2010 (alterada pela IN 13/2026) — https://www.legisweb.com.br/legislacao/?id=148016 — acessado em 2026-12-09
- [F4B-55] [Relato] OAM Advocacia — PA: emissão de NF-e e NFC-e pelo MEI somente pelo app NFF — https://www.oam.adv.br/2026/10/pa-emissao-de-nf-e-e-nfc-e-pelo-mei-somente-pelo-app-nota-fiscal-facil/ — acessado em 2026-12-09
- [F4B-56] SEFAZ-PB — Portaria 17/2018/GSER — https://www.sefaz.pb.gov.br/legislacao/43-portarias/5317-portaria-n-00017-2018-gser — acessado em 2026-12-09
- [F4B-57] LegisWeb — PB, Portaria 219/2019 — https://www.legisweb.com.br/legislacao/?id=379597 — acessado em 2026-12-09
- [F4B-58] SEFAZ-PE — NFC-e, obrigatoriedade (cronograma) — https://www.sefaz.pe.gov.br/Servicos/Nota-Fiscal-de-Consumidor-Eletronica/Paginas/Autorizacao---Obrigatoriedade-para-emissao-de-NFC-e-(cronograma).aspx — acessado em 2026-12-09
- [F4B-59] SEFAZ-PE — NFC-e, contingência — https://www.sefaz.pe.gov.br/Servicos/Nota-Fiscal-de-Consumidor-Eletronica/Paginas/contingencia.aspx — acessado em 2026-12-09
- [F4B-60] SEFAZ-PE — NFC-e, credenciamento de contribuintes — https://www.sefaz.pe.gov.br/Servicos/Nota-Fiscal-de-Consumidor-Eletronica/Paginas/Credenciamento-de-Contribuintes.aspx — acessado em 2026-12-09
- [F4B-61] SEFAZ-PE — Decreto 44.650/2017 — https://www.sefaz.pe.gov.br/Legislacao/Tributaria/Documents/Legislacao/Decretos/2017/Dec44650_2017.htm — acessado em 2026-12-09
- [F4B-62] LegisWeb — PE, Dec. 47.449/2019 — https://www.legisweb.com.br/legislacao/?id=360740 — acessado em 2026-12-09
- [F4B-63] LegisWeb — PI, Portaria GSF 606/2015 — https://www.legisweb.com.br/legislacao/?id=304873 — acessado em 2026-12-09
- [F4B-64] LegisWeb — RICMS/RN (Dec. 31.825/2022), Anexo 011 — https://www.legisweb.com.br/legislacao/?id=435649 — acessado em 2026-12-09
- [F4B-65] LegisWeb — RR, Portaria SEFAZ 768/2014 — https://www.legisweb.com.br/legislacao/?id=275805 — acessado em 2026-12-09
- [F4B-66] LegisWeb — RR, RICMS (NFF e contingência) — https://www.legisweb.com.br/legislacao/?id=478650 — acessado em 2026-12-09
- [F4B-67] SEFAZ-RR — NFF, módulo MEI — https://www.sefaz.rr.gov.br/paginas/noticias-nff-modulo-mei — acessado em 2026-12-09
- [F4B-68] LegisWeb — SE, Portaria SEFAZ 312/2014 — https://www.legisweb.com.br/legislacao/?id=270369 — acessado em 2026-12-09
- [F4B-69] LegisWeb — SE, Dec. 29.108/2013 (revogado) — https://www.legisweb.com.br/legislacao/?id=252263 — acessado em 2026-12-09
- [F4B-70] SEFAZ-TO — NFC-e, perguntas frequentes — https://www.to.gov.br/sefaz/nfc-e/2jj2gm7nnuog — acessado em 2026-12-09
- [F4B-71] SEFIN-RO — Perguntas frequentes NFC-e — https://www.sefin.ro.gov.br/portalsefin/downloads/PERGUNTAS-FREQUENTES-NFCE-FINAL.pdf — acessado em 2026-12-09
- [F4B-72] SEFIN-RO — RICMS, Anexo XIII — https://legislacao.sefin.ro.gov.br/Download?arquivo=4ba4d1206a40fdaa8d938a349f645b7e.pdf&nome=ANEXO+XIII+-+LIVROS+E+DOCUMENTOS+FISCAIS++-+Redacao+original.pdf — acessado em 2026-12-09
- [F4B-73] SINJ-DF — Portaria SEEC 387/2019 — https://www.sinj.df.gov.br/sinj/Norma/3efbac69483f4b74b65ffd53ba901b0a/seec_prt_387_2019.html — acessado em 2026-12-09
- [F4B-74] SINJ-DF — Lei 4.159/2008 (Nota Legal) — https://www.sinj.df.gov.br/sinj/Norma/57864/Lei_4159_13_06_2008.html — acessado em 2026-12-09
- [F4B-75] Economia-GO — NFC-e — https://goias.gov.br/economia/nfc-e-nota-fiscal-do-consumidor-eletronica/ — acessado em 2026-12-09
- [F4B-76] Economia-GO — Ocorrência de problemas técnicos (contingência) — https://goias.gov.br/economia/ocorrencia-de-problemas-tecnicos-3/ — acessado em 2026-12-09
- [F4B-77] Economia-GO — IN 1.278/2016-GSF — https://appasp.economia.go.gov.br/legislacao/arquivos/Secretario/IN/IN_1278_2016.htm — acessado em 2026-12-09
- [F4B-78] Economia-GO — IN 1.608/2025-GSE — https://appasp.economia.go.gov.br/Legislacao/arquivos/Secretario/IN/IN_1608_2025.htm — acessado em 2026-12-09
- [F4B-79] SEFAZ-MT — Portaria 177/2021 (NFC-e) — https://app1.sefaz.mt.gov.br/Sistema/Legislacao/legislacaotribut.nsf/b627c5d8a24d8a5003256730004d2e96/14a777e454d23f9f0425874b006641f7?OpenDocument= — acessado em 2026-12-09
- [F4B-80] SEFAZ-MT — Portaria 262/2023 (vinculação de pagamento) — https://app1.sefaz.mt.gov.br/sistema/legislacao/legislacaotribut.nsf/2b2e6c5ed54869788425671300480214/881a0dd680e02be704258a8c006fd007?OpenDocument= — acessado em 2026-12-09
- [F4B-81] SEFAZ-MS — Obrigatoriedade de documento fiscal eletrônico do varejo (Dec. 15.245/19) — https://www.sefaz.ms.gov.br/obrigatoriedade-de-emissao-de-documento-fiscal-eletronico-do-varejo-apos-publicacao-do-decreto-15-245-19/ — acessado em 2026-12-09
- [F4B-82] SEFAZ-MS — Subanexo XX ao Anexo XV do RICMS (NFC-e) — https://aacpdappls.net.ms.gov.br/appls/legislacao/serc/legato.nsf/34248fea4d6a6d2a04256b210079ce20/55708453245f4f61042582980047448c/$FILE/Subanexo%2020%20ao%20Anexo%20015%20(vers%C3%A3o%20atual)%20-%20Nota%20fiscal%20do%20Consumidor%20Eletr%C3%B4nica%20-%20NFC-e-...doc — acessado em 2026-12-09
- [F4B-83] SEFAZ-MS — Alterada a legislação estadual da NFC-e — https://www.sefaz.ms.gov.br/alterada-a-legislacao-estadual-da-nfc-e/ — acessado em 2026-12-09
- [F4B-84] SEF-MG — Portal SPED-MG, NFC-e, obrigatoriedade — https://portalsped.fazenda.mg.gov.br/spedmg/nfce/Obrigatoriedade/ — acessado em 2026-12-09
- [F4B-85] SEF-MG — Portal SPED-MG, NFC-e, perguntas frequentes — https://portalsped.fazenda.mg.gov.br/spedmg/nfce/Perguntas-Frequentes/respostas_i/index.html — acessado em 2026-12-09
- [F4B-86] SEF-MG — RICMS/2023, Anexo V — https://www.fazenda.mg.gov.br/empresas/legislacao_tributaria/ricms_2023_seco/anexov2023_2.html — acessado em 2026-12-09
- [F4B-87] SEFAZ-ES — Receita Orienta, NFC-e (empresa) — https://s1-internet.sefaz.es.gov.br/ReceitaOrienta/categoria/Assunto/421/Empresa/23 — acessado em 2026-12-09
- [F4B-88] SEFAZ-ES — Receita Orienta, NFC-e (MEI) — https://s1-internet.sefaz.es.gov.br/ReceitaOrienta/categoria/Assunto/421/MEI/25 — acessado em 2026-12-09
- [F4B-89] SEFAZ-RJ — Legislação NFC-e (bloqueado; lido via busca) — https://portal.fazenda.rj.gov.br/dfe/legislacao-nfc-e/ — acessado em 2026-12-09
- [F4B-90] SEFAZ-RJ — DF-e NFC-e (PDF; lido via busca) — https://portal.fazenda.rj.gov.br/dfe/wp-content/uploads/sites/17/2023/01/DF-e_NFC-e.pdf — acessado em 2026-12-09
- [F4B-91] SEFAZ-RJ — Cartilha MEI v3.1 (PDF; lido via busca) — https://portal.fazenda.rj.gov.br/icms/wp-content/uploads/sites/42/2023/10/Cartilha-MEI-Versao-3.1.pdf — acessado em 2026-12-09
- [F4B-92] SEFA-PR — Resolução SEFA 145/2015 — http://www.sefanet.pr.gov.br/dados/SEFADOCUMENTOS/101201500145.pdf — acessado em 2026-12-09
- [F4B-93] SEFA-PR — NFC-e, credenciamento de emissores — https://sped.fazenda.pr.gov.br/NFCe/Pagina/Credenciamento-de-emissores — acessado em 2026-12-09
- [F4B-94] SEFA-PR — Atendimento, NFC-e (FAQ) — https://atendimento.fazenda.pr.gov.br/sacsefa/portal/assuntosReferente/22 — acessado em 2026-12-09
- [F4B-95] SEFA-PR — NFC-e, contingência — https://sped.fazenda.pr.gov.br/NFCe/Pagina/Contingencia — acessado em 2026-12-09
- [F4B-96] SEF-SC — Ato DIAT 56/2024 — https://legislacao.sef.sc.gov.br/html/atos_diat/2024/atodiat_24_056.htm — acessado em 2026-12-09
- [F4B-97] SEF-SC — CEC SEF/DIAT 17/2024 — https://www.sef.sc.gov.br/api-portal/Documento/Ver/6559 — acessado em 2026-12-09
- [F4B-98] SEF-SC — NFF para MEI — https://www.sef.sc.gov.br/orientacoes/nff-nota-fiscal-facil-mei-microempreendedor-individual — acessado em 2026-12-09
- [F4B-99] SEF-SC — NFC-e — https://www.sef.sc.gov.br/nfce — acessado em 2026-12-09
- [F4B-100] SEF-SC — RICMS/SC, Anexo 11 — https://legislacao.sef.sc.gov.br/html/regulamentos/icms/ricms_01_11.htm — acessado em 2026-12-09
- [F4B-101] Receita Estadual RS — Perguntas frequentes — https://atendimento.receita.rs.gov.br/perguntas-frequentes — acessado em 2026-12-09
- [F4B-102] SEFAZ-RS — Nova etapa de fiscalização: autuações por falta de integração entre NFC-e e meios de pagamento — https://fazenda.rs.gov.br/nova-etapa-de-fiscalizacao-receita-estadual-inicia-autuacoes-por-falta-de-integracao-entre-nfc-e-e-meios-de-pagamento — acessado em 2026-12-09
- [F4B-103] Governo do RS — Varejistas devem estar atentos à integração entre nota fiscal e meios de pagamento — https://estado.rs.gov.br/varejistas-devem-estar-atentos-a-obrigatoriedade-de-integracao-entre-nota-fiscal-e-meios-de-pagamento-eletronico — acessado em 2026-12-09

### Não confirmado e onde perguntar

- **Tabela oficial de URLs de QR Code e de consulta por UF, lista de UFs que aceitam QR Code v3, NT 2025.001 e NT 2018.005 (responsável técnico).** O Portal da NF-e (nfe.fazenda.gov.br) não abriu neste ambiente por erro de certificado. Baixe de lá diretamente ou pergunte ao suporte do ENCAT ou da SVRS.
- **Lista oficial das UFs atendidas pela SVRS na NFC-e.** Foi inferida pela lista de autorizadores próprios. Confirme na tabela "Relação de Serviços Web" do Portal da NF-e.
- **Texto integral da Res. CGSN 195/2026 (art. 106-C) e do Ato Conjunto RFB/CGIBS 4/2026.** Consultar o DOU ou normas.receita.fazenda.gov.br.
- **Data de rejeição em produção pela falta do grupo IBS/CBS** (UB12-10 e UB12-05) para regime normal e para o Simples. Sem data oficial; acompanhar os avisos do Portal da NF-e e da SVRS.
- **RJ, SE, PI e MA:** portais bloqueados, com certificado inválido ou fora do ar. Confirmar MEI (RJ), contingência e CSC por telefone ou chat da SEFAZ de cada UF.
- **PE:** se a exceção do Simples Nacional ao art. 149-A continua vigente. Perguntar à SEFAZ-PE (Fale Conosco do e-Fisco).
- **SC:** conteúdo dos Atos DIAT 54/2026 e 56/2026 e preço do laudo de OTH. Perguntar à SEF-SC e aos OTHs credenciados.
- **MG:** como a obrigação do MEI ("inclusive o MEI") convive com a dispensa nacional. Perguntar pelo Fale Conosco da SEF-MG.
- **RS:** se o MEI está fora da Nota Integrada. Perguntar à Receita Estadual RS.
- **ST interna de sorvete em SP** depois da saída do Protocolo 20/05. Fica para a parte de SP e para o contador.
- **Alíquotas internas, FCP e cBenef por UF:** não levantados de propósito. Ficam no cadastro de cada loja, com o contador.

---

## Parte 4C — A empresa dona do Lancheiro, em Araras (SP)

### 4C.1 Tipo de empresa: MEI não serve

**Conclusão: o Lancheiro não pode ser vendido como MEI. Abra uma Sociedade Limitada Unipessoal (SLU) no Simples Nacional.** Certeza: **alta**.

- O MEI só exerce as ocupações do Anexo XI da Resolução CGSN 140/2018 (art. 100, *caput* e § 1º-C, I). Nenhum CNAE da divisão 62 (software e serviços de TI) está na lista. Também não há ocupação para licenciamento de software ou SaaS. As ocupações de informática da lista são técnico de manutenção de computador, instrutor de informática e comerciante de equipamentos. **[Fato]** [F4C-01] [F4C-02]
- O PLP 25/2026, que incluiria o desenvolvimento de software no MEI, não é lei: em 05/10/2026 aguardava relator na CFT. **[Relato]** [F4C-02]
- **Por que SLU e não Empresário Individual (EI):**
  - O EI é mais barato na Junta: R$ 94,90 contra R$ 218,99. **[Relato citando a Portaria JUCESP 146/2025]** [F4C-05]
  - Mas no EI o patrimônio pessoal responde pelas dívidas da empresa.
  - Um sistema que emite nota fiscal por outras empresas tem risco de responsabilidade civil (Parte 4A, item 10).
  - A SLU limita a responsabilidade ao capital, com um sócio só (Código Civil, art. 1.052, § 1º). Os R$ 124 a mais compram essa proteção.

### 4C.2 CNAE

| Papel | CNAE | Descrição | Anexo do Simples | Certeza |
|---|---|---|---|---|
| Principal | **6203-1/00** | Desenvolvimento e licenciamento de programas de computador não customizáveis | III, ou V se o fator R ficar abaixo de 28% (LC 123, art. 18, § 5º-D e § 5º-M) | Média |
| Secundário | **6311-9/00** | Tratamento de dados, provedores de serviços de aplicação e serviços de hospedagem na internet | V, ou III com fator R ≥ 28% (§ 5º-I e § 5º-J) | Média |
| Secundário | **6209-1/00** | Suporte técnico, manutenção e outros serviços em TI | III ou V, conforme o fator R | Média |

- A nota explicativa do 6203-1/00 manda o acesso a programas pela internet para o 6319-4/00. **[Relato]** [F4C-03]. Por isso o SaaS puro tem leitura dupla: licenciamento (6203) ou aplicação na internet (6311).
- A combinação 6203-1/00 principal e 6311-9/00 secundário cobre as duas leituras. É a mais usada para SaaS. **[Relato]** [F4C-03]
- Na prática, com fator R ≥ 28%, todos caem no Anexo III. **Pergunta para o contador** (4E).

### 4C.3 Tributação no Simples: anexo, fator R e alíquota efetiva

- **Fator R:** folha dos últimos 12 meses, com pró-labore, dividida pela receita dos últimos 12 meses. Com 28% ou mais, a empresa paga pelo Anexo III; abaixo disso, pelo Anexo V. Distribuição de lucros não entra na folha. **[Fato]** LC 123/2006, art. 18, § 5º-J e § 5º-M [F4C-04]
- **Tabelas (LC 123, Anexos III e V):**
  - Anexo III: 1ª faixa 6% (até R$ 180 mil); 2ª faixa 11,2% com dedução de R$ 9.360; 3ª faixa 13,5% com dedução de R$ 17.640 (até R$ 720 mil).
  - Anexo V: 1ª faixa 15,5%; 2ª faixa 18% com dedução de R$ 4.500; 3ª faixa 19,5% com dedução de R$ 9.900.
  - **[Fato]** [F4C-04]
- **Alíquota efetiva** = (RBT12 × alíquota − dedução) ÷ RBT12, com RBT12 = 12 × o faturamento mensal.
- **Salário mínimo de 2026:** R$ 1.621,00 (Decreto 12.797/2025). **[Fato]** [F4C-06]
- **Pró-labore:** paga INSS de 11%, na hipótese de o sócio que trabalha na empresa retirar pró-labore (4C.7).

| Faturamento mensal | RBT12 | Anexo III (efetiva e DAS) | Pró-labore para o fator R e INSS de 11% | Total III | Anexo V (efetiva e DAS) com pró-labore mínimo | Total V | Melhor |
|---|---|---|---|---|---|---|---|
| R$ 2.000 | R$ 24 mil | 6% = R$ 120 | R$ 1.621 (o mínimo já dá 81% de folha) → R$ 178,31 | **R$ 298** | 15,5% = R$ 310 + R$ 178,31 | R$ 488 | III |
| R$ 10.000 | R$ 120 mil | 6% = R$ 600 | R$ 2.800 (28%) → R$ 308 | **R$ 908** | 15,5% = R$ 1.550 + R$ 178,31 | R$ 1.728 | III |
| R$ 50.000 | R$ 600 mil | (600.000 × 13,5% − 17.640) ÷ 600.000 = 10,56% = R$ 5.280 | R$ 14.000 (28%) → INSS limitado ao teto, mais IRPF sobre o pró-labore | Cerca de R$ 5.280 + INSS + IRPF | (600.000 × 19,5% − 9.900) ÷ 600.000 = 17,85% = R$ 8.925 + R$ 178,31 | R$ 9.103 | Empate técnico: o contador calcula |

- Certeza: **alta** nas contas das faixas; **média** no total com pró-labore, que depende de IRPF e do teto do INSS.
- **ISS:**
  - **Dentro do DAS.** No Simples, o ISS já está dentro do DAS, na partilha do anexo. A alíquota municipal só importa quando o cliente retém o ISS na fonte, o que não acontece com lanchonete pequena.
  - **Alíquota de Araras:** o Código Tributário (Lei 3.362/2001) foi alterado pela LC 115/2017. A cópia antiga mostra 4% para o item 1.06 (consultoria em informática) [F4C-07]. Não confirmei a alíquota atual dos itens 1.03 e 1.05: a LC 115/2017 está escaneada [F4C-08].
- **Onde o ISS é devido:** no município do estabelecimento prestador, Araras, também quando a loja cliente é de outra cidade ou estado. Os itens 1.03 e 1.05 não estão entre as exceções do art. 3º da LC 116/2003. **[Fato]** Certeza: **alta** (confirmado também na Parte 4B, item 7).
- **2027 em diante:** a CBS entra e o IBS vai para o destino. No Simples, tudo segue dentro do DAS (Parte 4B, item 7).

### 4C.4 Nota fiscal da mensalidade

- **Documento:** NFS-e.
- **Sistema:**
  - Araras aderiu ao convênio da NFS-e nacional e manteve o emissor próprio (SIGISS Web). **[Relato]** [F4C-09]
  - Desde 01/11/2026, ME e EPP do Simples emitem no Emissor Nacional, mesmo onde o município tem sistema próprio. **[Relato]** [F4C-09]
  - **Usar o padrão nacional.** Certeza: **média**. Confirme na Prefeitura de Araras (4E).
- **Automação:** a emissão automática de NFS-e na assinatura do Asaas, R$ 0,49 por nota, pelo Portal Nacional (Parte 2, [F2-04]).

### 4C.5 Passo a passo para abrir a empresa em Araras

| Passo | O que fazer | Onde | Custo | Prazo | Sozinho? |
|---|---|---|---|---|---|
| 1 | Subir a conta gov.br para nível prata ou ouro (pelo app, com reconhecimento facial ou banco) | gov.br | Grátis | Na hora | Sim |
| 2 | Consulta de viabilidade do endereço e da atividade. Atividade sem atendimento ao público em endereço residencial costuma ser aceita. A prefeitura responde na consulta | Via Rápida Empresa (VRE) / Redesim, da JUCESP | Grátis | Alguns dias úteis | Sim |
| 3 | Registro da SLU: contrato social padrão da Junta, CNAEs da 4C.2, capital social (pode ser baixo, por exemplo R$ 1.000) e endereço | VRE / JUCESP | R$ 218,99 por DARE (ME/EPP) [F4C-05] **[Relato citando a Portaria JUCESP 146/2025]** | Poucos dias úteis | Sim |
| 4 | CNPJ: sai junto com o registro | Receita Federal, pela Redesim | Grátis | Junto | Sim |
| 5 | Inscrição municipal e licença | Prefeitura de Araras, pela Redesim | Taxa municipal: não confirmei | Variável | Sim |
| 6 | Opção pelo Simples Nacional: até 30 dias depois da última inscrição (municipal ou estadual), sem passar de 60 dias da abertura do CNPJ (Res. CGSN 140, art. 6º) | Portal do Simples Nacional | Grátis | Até 30 dias | Sim |
| 7 | Conta PJ (Asaas ou banco digital) | — | Grátis | Na hora | Sim |
| 8 | Certificado e-CNPJ A1: só se o emissor de NFS-e ou o eSocial exigir. Os sistemas do governo aceitam login gov.br na maior parte dos casos | Certificadora | Cerca de R$ 197 por 12 meses (Parte 4A) | 1 dia | Sim |
| 9 | Contador: contratar junto com a abertura (4D) | — | A partir de cerca de R$ 139 por mês | — | — |

Total para abrir: **cerca de R$ 219**, mais o certificado, se for preciso, e o contador por mês. Muitas contabilidades online abrem a empresa sem cobrar a abertura quando você fecha o plano mensal: confira na hora.

### 4C.6 Obrigações depois de aberta

| Obrigação | Quando | Quem faz |
|---|---|---|
| PGDAS-D (apuração) e pagamento do DAS | Todo mês, até o dia 20 | Você consegue; o contador costuma fazer |
| Pró-labore no eSocial e INSS (DCTFWeb) | Todo mês, com vencimento do INSS no dia 20 | Contador, na prática |
| NFS-e de cada mensalidade | A cada pagamento | Automático pelo Asaas |
| EFD-Reinf / DCTFWeb sem movimento | Todo mês, quando aplicável | Contador |
| DEFIS (declaração anual do Simples) | Até 31 de março | Contador ou você |
| Escrituração contábil (livro diário e balanço, ITG 1000) | Anual | **Contador com CRC.** É a obrigação que você não faz sozinho |
| IRPF do sócio (pró-labore e lucros) | Anual | Você |

Certeza: **média** nas datas. O contador confirma o calendário no primeiro mês.

### 4C.7 Pró-labore e retirada de lucro

- **Mínimo para ficar regular:** se você trabalha na empresa, retire pelo menos 1 salário mínimo (R$ 1.621,00 em 2026 [F4C-06]) de pró-labore. Isso dá INSS de 11%, R$ 178,31, descontado de você, e a empresa no Anexo III já recolhe a parte patronal no DAS. Certeza: **média** (4E).
- **O resto como lucro:** é isento de IR para o sócio no Simples (LC 123, art. 14).
- **Lei 15.270/2025:**
  - Desde 2026, dividendos acima de R$ 50 mil por mês, ao mesmo sócio, retêm 10% de IR. A Receita entende que isso vale também para o Simples; a tese contrária está no STF (ADI 7.917). **[Relato]** [F4C-10]
  - Para o Lancheiro no começo, irrelevante: fica muito abaixo de R$ 50 mil por mês.
- **Para o fator R:** suba o pró-labore até 28% do faturamento quando isso compensar (tabela 4C.3).

### 4C.8 Fase de testes grátis antes de abrir a empresa

**Pode.** Certeza: **alta** no tributo; **média** nos demais riscos.

- **Tributo:** sem receita não há tributo. Uso grátis não gera ISS nem IR.
- **Riscos:**
  - **Civil:** sem empresa, você responde com o patrimônio pessoal por falha que cause prejuízo à loja, como nota errada ou venda perdida.
  - **LGPD:** você já é operador dos dados dos clientes das lojas (4C.10), mesmo sem cobrar.
  - **Nota fiscal:** em homologação não tem efeito. Em produção, a nota é da loja.
- **Como reduzir:**
  - termo de uso de piloto aceito no sistema (4C.11);
  - nenhum dinheiro recebido;
  - NFC-e só em homologação até a SLU existir;
  - backup diário.

### 4C.9 Receber a assinatura em conta de pessoa física

**Não recomendado. Abra a SLU antes da primeira loja pagante.** Certeza: **média**.

- **Na pessoa física:**
  - a renda entra no carnê-leão, com IR de até 27,5% e INSS de 20% como contribuinte individual;
  - o ISS como autônomo exige inscrição municipal.
  - Com R$ 2 mil por mês, a carga passa fácil dos R$ 298 do Simples (4C.3).
- **Riscos:**
  - os bancos e o Asaas proíbem uso comercial de conta PF nos termos de uso;
  - a Receita cruza movimentação por e-Financeira e Pix;
  - você não emite NFS-e de empresa;
  - lojista com CNPJ pede nota.
- **Uso aceitável:** cobrar 1 ou 2 lojas piloto por, no máximo, 1 ou 2 meses, declarando no carnê-leão, enquanto a SLU é aberta.

### 4C.10 LGPD

- **Papéis:**
  - **Dados dos clientes das lojas:** a loja é a **controladora** e o Lancheiro é o **operador** (Lei 13.709/2018, art. 5º, VI e VII; Guia da ANPD sobre agentes de tratamento). **[Fato]** [F4C-11]
  - **Dados dos lojistas e usuários do sistema:** o Lancheiro é o **controlador**.
- **O que precisa ter:**
  1. **Termos de uso** com as cláusulas de tratamento de dados como operador (o "contrato de tratamento"): tratar só por ordem da loja, sigilo, segurança, suboperadores listados (hospedagem, e-mail, Focus, Mercado Pago), aviso de incidente e devolução ou exclusão ao fim do contrato.
  2. **Política de privacidade** do Lancheiro e um modelo de aviso que a loja pode usar no cardápio digital.
  3. **Registro das operações de tratamento** (art. 37): uma planilha simples já serve.
  4. **Encarregado:** o agente de tratamento de pequeno porte é dispensado de indicar encarregado, mas precisa de um canal de contato (Resolução CD/ANPD 2/2022, art. 11). **[Fato]** [F4C-12]. Use um e-mail de privacidade.
  5. **Incidente:** comunicar à ANPD e aos titulares em até 3 dias úteis, quando houver risco relevante (Resolução CD/ANPD 15/2024). **[Fato]** [F4C-12]. Como operador, você avisa a loja na hora.
- **O sistema já ajuda:** isolamento por loja (RLS), auditoria e dado sensível mascarado (D-02, RN-16).

### 4C.11 Modelo de cláusulas dos Termos de Uso

Texto para revisão de advogado. Considera o Código Civil e o CDC: o lojista pode ser tratado como consumidor quando for vulnerável (teoria finalista mitigada), então as limitações precisam ser claras e destacadas.

**(a) Responsabilidade fiscal da loja**

> **Cláusula X — Configuração tributária e documentos fiscais.** X.1. O LANCHEIRO é ferramenta de emissão. A LOJA é a contribuinte e a única responsável pela escolha e pela manutenção das informações fiscais cadastradas no sistema, entre elas regime tributário, NCM, CEST, CFOP, CST/CSOSN, alíquotas, benefícios fiscais e códigos de classificação, e pelo conteúdo dos documentos fiscais emitidos em seu nome. X.2. Os modelos e sugestões de cadastro oferecidos pelo LANCHEIRO são ponto de partida e não substituem a orientação do contador da LOJA, que deve conferi-los antes do uso em produção. X.3. A LOJA é responsável por manter válidos o certificado digital, o CSC e o credenciamento junto à Secretaria da Fazenda, e por guardar os documentos fiscais pelo prazo legal. X.4. O LANCHEIRO se obriga a manter o sistema atualizado conforme a legislação fiscal aplicável aos documentos que emite, a registrar toda alteração de configuração fiscal com data, autor e valores anterior e novo, e a não oferecer função que gere documento fiscal sem venda correspondente. X.5. Multas, juros e tributos decorrentes de informação cadastrada pela LOJA são de responsabilidade da LOJA. O LANCHEIRO responde apenas por falha comprovada do próprio sistema, nos limites da Cláusula Z.

**(b) Pagamentos direto na conta da loja**

> **Cláusula Y — Recebimentos.** Y.1. Todo pagamento de venda da LOJA (Pix, link de pagamento, cartão ou outro meio) é feito diretamente na conta da LOJA junto ao provedor de pagamento escolhido por ela. O LANCHEIRO não recebe, não custodia, não repassa e não intermedeia esses valores, e não é instituição de pagamento. Y.2. A conexão com o provedor é feita pela própria LOJA, por autorização (OAuth) ou por credencial gerada por ela, e pode ser revogada a qualquer momento no próprio provedor. Y.3. Tarifas, prazos de recebimento, estornos, contestações e bloqueios são regidos pelo contrato entre a LOJA e o provedor. Y.4. A confirmação automática de pagamento depende da disponibilidade do provedor. Na falta dela, a LOJA confere o recebimento por seus próprios meios antes de entregar o pedido.

**(c) WhatsApp por conexão não oficial**

> **Cláusula W — Conexão de WhatsApp.** W.1. A integração de WhatsApp por leitura de QR Code usa conexão não oficial, que não é a API oficial do WhatsApp Business e não é autorizada nem mantida pela Meta. W.2. A LOJA reconhece que esse uso pode violar os termos do WhatsApp e levar a restrição, bloqueio temporário ou banimento do número, e assume esse risco por sua conta. Para reduzi-lo, a LOJA deve usar número próprio e dedicado e enviar mensagens só a quem a procurou. W.3. O LANCHEIRO não responde por bloqueio de número, perda de conversas ou contatos, nem por indisponibilidade causada por mudança do WhatsApp, e pode suspender a integração a qualquer momento para proteger o serviço. W.4. A LOJA pode desligar a integração e usar o atendimento sem WhatsApp a qualquer momento.

**(d) Limitação de responsabilidade e indisponibilidade**

> **Cláusula Z — Disponibilidade e limite de responsabilidade.** Z.1. O LANCHEIRO emprega os meios razoáveis para manter o serviço disponível, com backup diário dos dados, mas não garante funcionamento ininterrupto. Manutenções programadas serão avisadas com antecedência sempre que possível. Z.2. O PDV continua registrando vendas sem internet na estação de caixa, conforme descrito na documentação. Funções que dependem de serviços de terceiros (Secretaria da Fazenda, provedores de pagamento, provedores fiscais, WhatsApp) podem ficar indisponíveis por falha desses terceiros, sem responsabilidade do LANCHEIRO. Z.3. Salvo dolo ou culpa grave, a responsabilidade total do LANCHEIRO perante a LOJA, por qualquer causa, fica limitada ao valor pago pela LOJA nos 12 meses anteriores ao fato, e não alcança lucros cessantes ou danos indiretos. Z.4. Durante o período de teste ou piloto gratuito, o serviço é fornecido "no estado em que se encontra", para avaliação.

### Não confirmado e onde perguntar

- Alíquota de ISS de Araras para os itens 1.03 e 1.05 depois da LC 115/2017: pergunte na Prefeitura (setor de ISS) ou ao contador.
- Se Araras exige o emissor municipal (SIGISS) ou o nacional para ME do Simples: pergunte na Prefeitura.
- Taxa municipal de licença ou alvará em Araras: confira na consulta de viabilidade.
- Valores da JUCESP vieram de contabilidades citando a Portaria 146/2025: confira em jucesp.sp.gov.br antes de pagar.

### Fontes

- [F4C-01] Resolução CGSN 140/2018, Anexo XI (ocupações do MEI) — http://normas.receita.fazenda.gov.br/sijut2consulta/link.action?idAto=92278 — acessado em 2026-12-09
- [F4C-02] Programador e MEI em 2026 (contabilidades citando a Res. CGSN 140 e o PLP 25/2026) — https://hopecont.com/blog/desenvolvedor-pode-ser-mei/ ; https://mistrelloassessoria.com.br/insights/programador-pode-ser-mei/ — acessado em 2026-12-09 **[Relato]**
- [F4C-03] CNAE 6203-1/00 e 6311-9/00 — https://ajuda.vhsys.com.br/ferramentas/consulta-cnae/6203-1-00 ; https://ajuda.vhsys.com.br/ferramentas/consulta-cnae/6311-9-00 ; consulta oficial: https://concla.ibge.gov.br — acessado em 2026-12-09 **[Relato]**
- [F4C-04] Lei Complementar 123/2006 (art. 18 e Anexos III e V) — https://www.planalto.gov.br/ccivil_03/leis/lcp/lcp123.htm — acessado em 2026-12-09
- [F4C-05] Taxas da JUCESP 2026 (contabilidades citando a Portaria JUCESP 146/2025) — https://rrtcontabilidade.com.br/junta-comercial-sp/ ; https://www.contabilizei.com.br/contabilizei-responde/quanto-custa-abrir-uma-microempresa-em-sp/ — acessado em 2026-12-09 **[Relato]**
- [F4C-06] Decreto 12.797/2025 (salário mínimo de 2026) — https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2025/decreto/d12797.htm — acessado em 2026-12-09
- [F4C-07] Araras — Código Tributário (Lei 3.362/2001) — https://araras.sp.gov.br/servicos_ao_cidadao/arquivos_legislacao/codigo_tributario.pdf — acessado em 2026-12-09
- [F4C-08] Câmara de Araras — LC 115/2017 (altera o Código Tributário, ISSQN) — https://araras.siscam.com.br/Documentos/Documento/98688 — acessado em 2026-12-09
- [F4C-09] Araras e a NFS-e nacional — https://notagateway.com.br/blog/araras-sp-confirma-adesao-ao-padrao-nacional-da-nfs-e-e-mantem-emissor-proprio/ ; https://www.waxi.com.br/emissor-nacional-nfse ; https://nfe.io/docs/prefeituras-integradas/sao-paulo/araras-sp-3503307/ — acessado em 2026-12-09 **[Relato]**
- [F4C-10] Lei 15.270/2025 e o Simples — https://www.contabeis.com.br/noticias/74441/dividendos-no-simples-nacional-e-a-nova-lei-15-270/ ; https://www.barbieriadvogados.com/simples-nacional-tributacao-dividendos/ — acessado em 2026-12-09 **[Relato]**
- [F4C-11] LGPD, Lei 13.709/2018 — https://www.planalto.gov.br/ccivil_03/_ato2015-2018/2018/lei/l13709.htm ; ANPD — Guia de agentes de tratamento e encarregado — https://www.gov.br/anpd/pt-br/centrais-de-conteudo/materiais-educativos-e-publicacoes — acessado em 2026-12-09
- [F4C-12] ANPD — Resolução CD/ANPD 2/2022 (pequeno porte) e Resolução CD/ANPD 15/2024 (incidentes) — https://www.gov.br/anpd/pt-br/acesso-a-informacao/institucional/atos-normativos/regulamentacoes_anpd — acessado em 2026-12-09

---

## Parte 4D — Contabilidade

### 4D.1 Comparação

Preços de terceiros, nov/2026 (as páginas oficiais usam simulador) [F4D-01] **[Relato]**:

| Serviço | Plano de entrada para serviço no Simples | Observação | Atende Araras? | Abre a empresa? |
|---|---|---|---|---|
| Contabilizei | R$ 139 (até R$ 25 mil por mês) a R$ 225 (Padrão) | Folha de pró-labore pode exigir plano superior | Sim, atende online o Brasil todo | Sim; o custo da abertura varia com promoção |
| Agilize | R$ 159 (Starter) a R$ 259 (Basic, com fator R automático) | Só Simples Nacional | Sim, online | Sim |
| Conube | R$ 129,90 a R$ 149,90 (até R$ 25 mil por mês) | Preço por simulador | Sim, online | Sim |
| Contador local em Araras | Não pesquisado | Atende presencialmente e conhece a prefeitura | Sim | Sim |

### 4D.2 Quando contratar

**Junto com a abertura da SLU, que acontece antes da primeira loja pagante** (passo P-09 do plano). Certeza: **alta**.

- Antes disso não há obrigação contábil: sem empresa e sem receita, a fase grátis não exige contador.
- A partir do CNPJ:
  - escrituração contábil exige profissional com CRC;
  - eSocial e DCTFWeb do pró-labore saem todo mês;
  - o fator R precisa de cálculo todo mês.
- Recomendação: o plano de entrada que inclua pró-labore e cálculo do fator R. Antes de assinar, faça as perguntas da Parte 4E.

### Fontes

- [F4D-01] Comparativos de contabilidade online — https://nacao.digital/blog/contabilidade-online/ ; https://negociocerto.org/agilize-ou-contabilizei/ ; https://contabilidadebarata.com.br/simples-nacional/ — acessado em 2026-12-09 **[Relato]**

---

## Parte 4E — Validação com contador

As conclusões que você deve confirmar com um contador antes de agir, da mais arriscada para a menos arriscada. O detalhe, com a base legal completa, está nas tabelas "Pontos para validar" das Partes 4A e 4B.

| # | Assunto | Minha resposta | Certeza | Base legal | Pergunta exata |
|---|---|---|---|---|---|
| 1 | Pix pela chave em estados com pagamento vinculado | Não atende RS, MT e GO, nem o CE a partir de 05/04/2027. Lá, Pix dinâmico conciliado e POS ou TEF integrado | Alta (RS, MT); média (MEI no RS) | Dec. RS 56.670/22; Port. MT 262/2023; IN GO 1.608/2025; IN CE 87/2025 | "Lanchonete do Simples ou MEI no RS que recebe Pix pela chave estática, com confirmação manual, está em infração? E com Pix dinâmico do PSP dela, com o e2eid na nota?" |
| 2 | Contingência assinada depois | Montar e imprimir no aparelho e assinar no servidor ao transmitir, sem mudar nada | **Baixa** | Ajuste SINIEF 19/16, cl. 1ª, § 1º, e cl. 11ª | "É aceito gerar o DANFE de contingência offline no aparelho e assinar o XML no servidor depois, sem nenhuma mudança? Ou a assinatura precisa existir na hora da emissão?" |
| 3 | MEI a partir de 2027 | Na venda a pessoa física, a DASN-Simei basta. Na venda a CNPJ, NF-e. NFC-e opcional | Média | Res. CGSN 140, arts. 106 a 106-C (Res. 190, 195 e 196/2026); Dec. 13.140/2026 | "A partir de 01/01/2027, o MEI lanchonete em SP precisa emitir algo na venda a consumidor pessoa física, ou a DASN-Simei cobre tudo?" |
| 4 | Delivery e retirada | Venda não presencial exige CPF e endereço desde 03/08/2026 | Média-alta | Ajuste SINIEF 9/26 | "Pedido pelo cardápio digital ou WhatsApp com retirada no balcão é venda não presencial? Sem CPF, o que fazer?" |
| 5 | Alíquota de IBS/CBS do Simples na nota | A loja informa a alíquota efetiva do mês, vinda do PGDAS ou do contador | Média | NT 2026.005; LC 214/2025 | "Como calcular pIBSSN e pCBSSN por item para lanchonete do Anexo I em 2027, e quem fornece o número todo mês?" |
| 6 | Bebidas: ST e monofásico | CSOSN 500 e CFOP 5.405 nas bebidas com ST; PIS/COFINS CST 04 e receita monofásica segregada | Média | RICMS/SP, art. 293; Lei 13.097/2015; LC 123, art. 18, § 4º-A | "A lanchonete do Simples segrega refrigerante, água e cerveja como monofásicos no PGDAS? O CST 04 na NFC-e está certo?" |
| 7 | NCM do lanche e gorjeta | Lanche 2106.90.90; gorjeta com CFOP 5.949, CSOSN 900 e cBenef SP019090 | Baixa (NCM); média (gorjeta) | Respostas à Consulta SEFAZ-SP 24984/2022 e 29775/2024 | "Hambúrguer é 1602.50.00 ou 2106.90.90? A gorjeta usa CSOSN 900 ou 103?" |
| 8 | Sua empresa: CNAE e anexo | SLU, 6203-1/00 + 6311-9/00, Anexo III com fator R ≥ 28% | Média | LC 123, art. 18, § 5º-D, § 5º-I, § 5º-J e § 5º-M | "Para SaaS de PDV, 6203-1/00 principal e 6311-9/00 secundário? Com fator R, fica tudo no Anexo III?" |
| 9 | Pró-labore mínimo | 1 salário mínimo (R$ 1.621) de pró-labore, mais lucro isento | Média | LC 123, art. 14; Lei 8.212/91 | "Sou obrigado a retirar pró-labore desde o primeiro mês? Qual o valor ótimo para o fator R com faturamento de R$ 2 mil, R$ 10 mil e R$ 50 mil?" |
| 10 | ISS e NFS-e em Araras | ISS dentro do DAS, devido em Araras; NFS-e pelo emissor nacional | Alta (local); média (sistema) | LC 116, art. 3º; LC 214/2025 | "Qual item e alíquota de Araras para SaaS? A ME do Simples em Araras emite pelo Emissor Nacional ou pelo SIGISS?" |
| 11 | Quando abrir a empresa | Antes da primeira cobrança e antes de UF que exige responsável técnico | Média | NT 2018.005; legislação de PR, PA e SC | "Posso cobrar 1 ou 2 lojas piloto pelo carnê-leão por 1 ou 2 meses, enquanto abro a SLU?" |

Também à SEFAZ-SP, não ao contador: se SP vai exigir o `infRespTec` e o CSRT na NFC-e, e em que data (4A, ponto 11).

---

## Parte 5 — Hospedagem

Objetivo: Q-07 e PU-013. O sistema roda em quatro processos: o servidor Rust (`cargo run`), a fila (`queue:work`), o WebSocket compatível com Pusher (`reverb:start`) e o serviço Node do WhatsApp (D-17). Precisa ainda de PostgreSQL com RLS e papéis próprios (D-02, D-10) e backup.

Câmbio usado: PTAX de venda de 09/12/2026, **R$ 5,6853** [F5-01]. Serviço cobrado em dólar no cartão também paga IOF de compra internacional, de 3,5% (Decreto 12.499/2025). Certeza **média** no IOF.

### 5.1 Recomendação

| Fase | Onde | Custo por mês | Certeza |
|---|---|---|---|
| Desenvolvimento | Esta máquina (PostgreSQL em container, D-11) | R$ 0 | Alta |
| Piloto grátis (1 a 5 lojas, sem receita) | **Oracle Cloud Always Free, região São Paulo:** 1 VM Ampere (ARM) com os quatro processos e o PostgreSQL na mesma VM. `pg_dump` diário para o Object Storage da Oracle, mais uma cópia semanal fora da Oracle | R$ 0 | Média |
| Até 20 lojas pagantes | **Magalu Cloud (região Sudeste), cobrança em reais:** 1 VM para os quatro processos e PostgreSQL gerenciado com backup | Cerca de R$ 225 | Média |
| 500 lojas | Magalu Cloud: 2 VMs atrás de balanceador e PostgreSQL gerenciado maior, com réplica | Cerca de R$ 700 a R$ 1.000 | Baixa (hipótese de carga em 5.4) |

- **Por que Oracle no piloto:** é a única opção com região em São Paulo, de graça e sem prazo. O limite atual é de 2 OCPU e 12 GB de RAM: a Oracle cortou pela metade em 15/06/2026. **[Relato]** [F5-02]. Isso sobra para 1 a 5 lojas.
  - **Riscos:** "sem capacidade" ao criar a VM, conta grátis recuperada por inatividade e backup feito por você. Ao receber a primeira mensalidade, migre para a opção paga.
- **Por que Magalu no pago:**
  - cobra em reais, então não tem IOF nem risco de câmbio, e emite nota nacional;
  - tem região no Sudeste;
  - tem PostgreSQL gerenciado com preço público. **[Fato]** [F5-03]
  - A alternativa equivalente é o AWS Lightsail em São Paulo (5.2), com custo parecido em dólar.
- **Por que não Neon ou Supabase grátis:**
  - A fila do Lancheiro mora no banco (D-04) e consulta a cada poucos segundos (o WhatsApp a cada 5 s), então o banco nunca "dorme".
  - O Neon grátis dá 100 CU-hora por mês [F5-04]: a 0,25 CU ligado 24 horas, são 182 CU-hora. Não cabe.
  - O Supabase grátis não tem backup [F5-05].

### 5.2 Tabela comparativa

| Fornecedor | Região no Brasil | VM pequena (preço oficial) | PostgreSQL gerenciado com backup | CREATE ROLE e RLS | WebSocket longo | Moeda |
|---|---|---|---|---|---|---|
| Oracle Cloud (Always Free) | São Paulo e Vinhedo | Grátis: até 2 OCPU e 12 GB (ARM) [F5-02] **[Relato]** | Não grátis. PostgreSQL próprio na VM | Sim (PostgreSQL próprio) | Sim | — |
| Magalu Cloud | Sudeste (SE1) e Nordeste (NE1) | 2 vCPU e 8 GB: R$ 129,99 (preço do NE1; o do SE1 não confirmei) [F5-03] | 1 vCPU e 4 GB: R$ 94,22; 4 vCPU e 8 GB: R$ 188,49 [F5-03] | Não confirmei | Sim (VM) | Real |
| AWS Lightsail | São Paulo (transferência pela metade) [F5-06] | 4 GB: US$ 24; 8 GB: US$ 44 [F5-06] | 1 GB: US$ 15; 4 GB: US$ 60 (a página não diz o motor) [F5-06] | Sim, em RDS/Lightsail PostgreSQL. Não confirmei nesta pesquisa | Sim | Dólar |
| Vultr | São Paulo (cerca de 1,5 vez o preço de lista) [F5-07] **[Relato]** | 1 GB: cerca de US$ 7,50 em São Paulo (conta de terceiros) | Não confirmei | Não confirmei | Sim | Dólar |
| Supabase | São Paulo | — | Grátis: 500 MB, sem backup, pausa depois de 1 semana sem uso. Pro: US$ 25, backup diário de 7 dias; PITR por mais US$ 100 [F5-05] | Sim (papel com CREATEROLE). Não confirmei nesta pesquisa | Não roda o app | Dólar |
| Neon | São Paulo (`aws-sa-east-1`) [F5-08] | — | Grátis: 1 GB, 100 CU-hora, histórico de 6 h. Launch: US$ 0,106 por CU-hora e US$ 0,35 por GB [F5-04] | Sim (`neon_superuser`). Não confirmei nesta pesquisa | Não roda o app | Dólar |
| Google Cloud, Azure | São Paulo | Não pesquisado em detalhe: preço por calculadora | Cloud SQL / Azure PostgreSQL | Sim | Sim | Dólar |
| DigitalOcean, Hetzner | Sem região no Brasil | — | — | — | — | Latência maior, descartados |

### 5.3 Até 20 lojas: a conta

- **Magalu:**
  - VM 2 vCPU e 8 GB: R$ 129,99.
  - PostgreSQL 1 vCPU e 4 GB: R$ 94,22.
  - Total: **R$ 224,21 por mês** [F5-03].
  - O backup de arquivos (XML das NFC-e, guardados 5 anos) vai num balde de armazenamento, por alguns reais por mês: preço não confirmado.
- **Lightsail, alternativa:**
  - VM 4 GB (US$ 24) + banco 1 GB (US$ 15) = US$ 39.
  - US$ 39 × 5,6853 = R$ 221,73; com IOF de 3,5%, **R$ 229,49 por mês**.
- **Por loja:** cerca de R$ 11 a 45 por mês, para 20 a 5 lojas.

### 5.4 500 lojas: hipótese e conta

**Hipótese de carga:**
- 500 lojas × 300 pedidos por dia = 150 mil pedidos por dia.
- Pico: 60 pedidos por hora por loja × 500 = 30 mil por hora, cerca de 8 pedidos por segundo.
- 2 a 3 estações por loja dão cerca de 1.500 conexões WebSocket.
- Para o servidor Rust, isso é carga baixa. O peso fica no banco: cerca de 2 KB por pedido com itens dá uns 300 MB por dia, ou 9 GB por mês.

**Conta na Magalu:**
- 2 VMs de 4 vCPU e 8 GB: 2 × R$ 149,99 = R$ 299,98 [F5-03].
- PostgreSQL de 4 vCPU e 8 GB: R$ 188,49 [F5-03].
- Réplica para leitura ou contingência: de R$ 75,41 (1 vCPU e 4 GB) para cima [F5-03].
- Disco extra, balanceador e armazenamento: não confirmados.
- **Total: cerca de R$ 600 a R$ 1.000 por mês**, ou R$ 1,20 a R$ 2 por loja.

Certeza: **baixa**, porque depende de medição real (RNF-14, PU-013). Meça no piloto antes de dimensionar.

### 5.5 Passo a passo da conta de teste grátis (Oracle)

1. Crie a conta em oracle.com/cloud/free com o seu CPF. Ela pede cartão para verificar, mas a conta Always Free não cobra se você ficar dentro do limite. Escolha **São Paulo** como região principal: depois não dá para trocar.
2. Crie uma VM "Ampere A1" com Ubuntu, até 2 OCPU e 12 GB no total. Se aparecer "sem capacidade", tente outro horário.
3. Abra as portas 80 e 443 na lista de segurança e use HTTPS com Caddy, que é grátis e renova o certificado sozinho.
4. Instale o PostgreSQL 18 na VM e rode `scripts/preparar-banco.sh` adaptado. Compile o Lancheiro para ARM (`aarch64`), na própria VM ou por compilação cruzada.
5. Crie um balde no Object Storage, com 20 GB grátis [F5-02], e agende `pg_dump` diário para ele. Mantenha uma cópia semanal fora da Oracle, por exemplo no seu computador.
6. Suba os quatro processos como serviços do systemd.

### Não confirmado e onde perguntar

- Preço da VM no Sudeste (SE1) da Magalu: docs.magalu.cloud, tabela de preços de VM.
- Se o PostgreSQL gerenciado da Magalu permite `CREATE ROLE` com `BYPASSRLS`/`NOBYPASSRLS` e `FORCE ROW LEVEL SECURITY`: teste com conta grátis ou pergunte ao suporte. A D-10 depende disso.
- Limite atual do Oracle Always Free: confira no console, porque a documentação oficial ainda mostra o limite antigo [F5-02].
- Alíquota do IOF em serviço estrangeiro pago com cartão: confira no Decreto 12.499/2025.

### Fontes

- [F5-01] Banco Central — PTAX — https://ptax.bcb.gov.br/ptax_internet/consultarUltimaCotacaoDolar.do (valor de 09/12/2026 conferido em notícia: https://www.piranot.com.br/2026/12/09/noticias/economia/dolar-ptax-fecha-em-r-56853-nesta-quarta-feira-09-12-2026-veja-a/) — acessado em 2026-12-09
- [F5-02] Oracle — Always Free Resources — https://docs.oracle.com/en-us/iaas/Content/FreeTier/resourceref.htm ; corte para 2 OCPU e 12 GB — https://www.infoq.com/news/2026/07/oracle-cloud-free-tier-limits/ — acessado em 2026-12-09 **[Relato no corte]**
- [F5-03] Magalu Cloud — Preços de banco de dados e de máquinas virtuais — https://docs.magalu.cloud/docs/dbaas/prices ; https://docs.magalu.cloud/docs/computing/virtual-machine/instance-types-and-pricing/pricing — acessado em 2026-12-09
- [F5-04] Neon — Preços — https://neon.com/pricing — acessado em 2026-12-09
- [F5-05] Supabase — Preços — https://supabase.com/pricing — acessado em 2026-12-09
- [F5-06] AWS Lightsail — Preços — https://aws.amazon.com/lightsail/pricing/ — acessado em 2026-12-09
- [F5-07] Vultr em São Paulo (terceiros) — https://www.cloudhim.com/pricing-costs/vultr-pricing — acessado em 2026-12-09 **[Relato]**
- [F5-08] Neon — Regiões — https://neon.com/docs/introduction/regions — acessado em 2026-12-09

## O que não foi confirmado e onde perguntar

Cada parte tem a própria seção "Não confirmado e onde perguntar". Os itens que mudam decisão:

1. **Testes de sandbox do Mercado Pago** (CPF, assinatura do webhook, renovação): dependem da aplicação de teste do usuário. Passo P-02.
2. **Contingência offline com a Focus NFe** (mesmo digest do DANFE impresso): suporte da Focus, suporte@focusnfe.com.br.
3. **Taxas oficiais do Mercado Pago:** a página bloqueou o acesso automático. Confira logado.
4. **Alíquota do ISS de Araras para software:** Prefeitura de Araras (ISS) ou contador. A LC 115/2017 está escaneada.
5. **PostgreSQL gerenciado da Magalu com `CREATE ROLE` e RLS forçada:** teste ou suporte da Magalu.
6. **Portal da NF-e** (URLs do QR Code por UF, lista da SVRS, QR Code v3): o portal recusou a conexão por certificado durante a pesquisa. Confira em nfe.fazenda.gov.br.
7. **RJ, SE, PI e MA:** portais bloqueados ou fora do ar. Certeza baixa a média nessas linhas da 4B.

## Fontes

As fontes ficam no fim de cada parte, com link e data de acesso, nos prefixos F1 (Pix), F2 (assinatura), F3 (NFC-e), F4A (SP), F4B (Brasil), F4C (empresa), F4D (contabilidade) e F5 (hospedagem). Todos os acessos foram em 2026-12-09.
