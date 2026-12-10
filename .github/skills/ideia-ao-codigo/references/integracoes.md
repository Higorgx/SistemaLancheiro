# Integrações comuns

Quase todo sistema de negócio acaba falando com WhatsApp, impressora, meio de pagamento, nota fiscal, e-mail e hospedagem. Este arquivo resume as opções que um projeto piloto pesquisou e usou, com o padrão recomendado e as armadilhas que custaram retrabalho.

Use em três momentos: na entrevista, para fazer as perguntas certas; na arquitetura, para escolher e registrar a decisão; no plano, para listar as contas que o usuário precisa abrir. Preços e limites mudam: confirme na página oficial, registre a data e marque cada dado como fato (com fonte) ou relato (blog, fórum, terceiro).

## Perguntas da entrevista

| Integração | Pergunte |
|---|---|
| WhatsApp | O sistema só responde a quem escreveu ou precisa iniciar conversa? Quantas mensagens por dia? Aceita o risco de bloqueio do número? Há um número só para isso? |
| Impressão | Tem impressora? Qual modelo, largura (58 ou 80 mm) e conexão (USB, rede, Bluetooth)? Quem imprime: computador, celular Android, iPhone? Precisa imprimir sem internet? |
| Pix | Basta mostrar o QR e confirmar à mão, ou precisa de baixa automática? Em que estados vai operar? Qual banco ou conta de pagamento já usa? |
| Pagamento online | Cartão, link de pagamento, maquininha integrada? O dinheiro cai na conta de quem? Qual o valor médio da venda? |
| Nota fiscal | Que nota (NF-e, NFC-e, NFS-e)? Regime (MEI, Simples, outro)? Quantas notas por mês? Emite hoje com quê? Tem contador? |
| Assinatura do SaaS | Preço, período grátis, cobrança mensal ou anual? Quem recebe é pessoa física ou empresa? O que acontece com quem atrasa? |
| E-mail | Que e-mails o sistema manda e para quem? Há domínio próprio? |
| Hospedagem | Orçamento por mês, no início e com clientes pagando? Onde estão os usuários? Quem cuida do servidor? |
| Tempo real | O que precisa aparecer sem recarregar a página, e em quanto tempo? |
| Sem internet | O que precisa funcionar quando a internet cai, em qual aparelho, por quanto tempo? |
| Endereço e mapa | Há entrega ou visita? Taxa por distância ou por bairro? Precisa de rastreio ao vivo? |
| Imagens | Logo, capa, foto de produto ou documento? Quem sobe, de qual aparelho? |

Resposta "não sei" vira `[H]` com a recomendação deste arquivo, reapresentada no Gate 4.

## Regras para toda integração

- **Toda integração começa pelo falso.** A primeira história de qualquer integração entrega a interface própria no backend e o provedor falso, com os testes do fluxo inteiro passando por ele. A implementação real vem depois, numa história própria, e os testes nunca a usam. Assim a fase não espera a conta do usuário, o teste não gasta nem depende de rede, e trocar de provedor é escrever uma implementação nova. O provedor vem da configuração; pedir um provedor que não existe falha, em vez de cair no falso em silêncio.
- **Gasto zero no desenvolvimento.** Sandbox, conta de teste e plano gratuito. Para receber webhook na máquina local, use um túnel gratuito. A integração cuja conta ainda não existe fica atrás do provedor falso, e a fase espera.
- **Credencial do cliente final** vem por autorização (OAuth) ou é gerada por ele no painel do provedor. Fica cifrada, isolada por empresa, nunca volta inteira para a tela. Trocar é ação sensível: senha de novo, auditoria e aviso aos donos.
- **Webhook:** confere a assinatura em tempo constante, ignora repetição pelo id do evento, responde rápido e processa na fila. Antes de dar baixa, consulta o pagamento na API do provedor; webhook forjado não baixa nada.
- **Tudo que sai do sistema passa por fila persistente**, com nova tentativa e espera crescente. Serviço externo fora do ar não trava a operação.
- **Estado da conexão visível** (conectado, reconectando, desconectado) na configuração e na tela de operação, com aviso quando cai.
- **Testes nunca falam com serviço real.** Ver "Testes" em `engenharia.md`.

## WhatsApp

| Opção | Custo | Prós | Contras |
|---|---|---|---|
| Link `https://wa.me/55<número>` e registro manual | Zero | Sem risco, pronto em uma hora | Nada automático |
| API oficial (Cloud API da Meta) | Por mensagem de modelo | Estável, sem risco de bloqueio por uso correto, webhook oficial | Conta comercial verificada; fora da janela de 24 horas só envia modelo aprovado |
| Biblioteca não oficial por QR Code (Baileys, em Node) | Zero | Loja conecta lendo um QR, como no WhatsApp Web | Pode bloquear o número; quebra quando o WhatsApp muda |
| Serviço pronto (Evolution API e similares) | Zero a baixo | Muita coisa pronta | Pesado (container e banco próprios), traz disparo em massa |

Padrão: comece pelo link e pelo registro manual. Para automação, uma interface só no backend, com duas implementações (oficial e QR Code), e o usuário escolhe por empresa.

Se for por QR Code:
- Serviço pequeno e separado, sem regra de negócio: abre sessão e entrega o QR, informa o estado, envia uma mensagem a um número, encerra. Escuta só em `127.0.0.1` e exige segredo compartilhado. Versão da biblioteca fixada; atualizar é tarefa própria.
- Sessão de cada empresa cifrada em disco (AES-256-GCM, chave no ambiente), para o reinício não pedir QR de novo. Grave a sessão de uma empresa uma vez por vez: no piloto, gravações em paralelo com troca de arquivo temporário derrubavam o serviço.
- Reconexão com espera crescente. Sessão encerrada pelo celular apaga os dados e avisa a empresa.
- Mensagem recebida vai ao backend por webhook assinado, idempotente pelo id da mensagem. O nome do perfil (`pushName`) serve como sugestão de nome do cliente, cortado e nunca como dado confiável.
- O WhatsApp passou a endereçar contatos por um identificador de privacidade (`@lid`) no lugar do telefone. O número real pode vir num campo alternativo (`remoteJidAlt`, no Baileys) ou não vir. Nunca trate o LID como telefone; mensagem sem telefone aparece sem número.

Envio, nos dois modos:
- Só para quem escreveu à empresa nas últimas 24 horas (a mesma janela da API oficial). Telefone digitado num formulário público não libera envio: no piloto, isso deixaria qualquer pessoa fazer a loja mandar mensagem a terceiros.
- Fila por empresa: uma mensagem por vez, intervalo sorteado (4 a 9 segundos no piloto), limite por minuto, prazo de validade. Erro de uma empresa não para as outras.
- Sem envio em massa. Resposta automática no máximo uma vez por número em 12 horas.

## Impressão térmica

- **Formato:** ESC/POS, 58 ou 80 mm. QR Code pelo comando nativo da impressora (`GS ( k`), sem gerar imagem. Acentos dependem da página de código (`ESC t`; CP850 ou CP860 nos clones mais comuns); ofereça a opção "sem acento" para impressora que não aceita.
- **Agente local (padrão):** programa numa máquina da empresa. Imprime por USB e rede, funciona sem internet, mantém conexão de saída com o servidor (não abre porta no roteador). Pareamento por código de uso único, que vira token; o servidor guarda só o hash. Fila em disco e UUID por documento: o mesmo documento chega por dois caminhos e imprime uma vez.
- **Navegador:** Web Serial e WebUSB no Chrome e Edge de computador; no Android, Chrome 138 ou mais novo imprime por Bluetooth clássico (Web Serial) ou BLE (Web Bluetooth). Exige HTTPS ou `localhost` e impressora já pareada. iPhone e iPad não têm (todo navegador lá usa o motor do Safari), nem Firefox e Safari: a tela avisa e aponta o agente.
- **Página HTTPS chamando o agente em `localhost`** precisa de CORS e de Private Network Access, e só funciona na mesma máquina.
- **Testes:** impressora simulada que grava o ESC/POS em arquivo. Ligue no fluxo real só depois de uma impressão de teste numa impressora de verdade, confirmada pelo usuário.

## Pix

- **Pix pela chave (BR Code estático).** O sistema monta o código (padrão EMV, com CRC16) com chave, valor e identificador da venda. Sem provedor, sem custo, funciona sem internet. A confirmação é manual, com auditoria, e o pendente aparece no fechamento. Teste com vetores fixos, um decodificador que confere o CRC e o exemplo do manual do Banco Central. QR sempre preto no branco, nos dois temas.
- **Pix por API (cobrança dinâmica).** Cobrança criada no provedor da própria empresa, baixa por webhook. Opções vistas: Mercado Pago (a empresa conecta por OAuth), Asaas (chave gerada pela empresa), Efí (exige certificado mTLS, difícil para leigo), PagBank (OAuth, homologação antes de produção).
- **Armadilhas:** alguns estados exigem que o pagamento eletrônico seja vinculado à nota fiscal; no piloto, o Pix estático não atendia RS, MT e GO, nem o CE a partir de 2027. Algumas APIs pedem o CPF do pagador; nunca use CPF genérico. Token de OAuth vence: tarefa diária renova antes e avisa quando falha, e o Pix pela chave segue funcionando.

## Pagamento online e link

- O sistema nunca toca no número do cartão: use a página de pagamento ou a tokenização do provedor.
- Em SaaS, o padrão é o dinheiro da venda cair direto na conta da empresa cliente. Subconta e marketplace põem a plataforma no meio (contrato, CNPJ, responsabilidade); só com requisito.
- Taxa fixa pesa em venda pequena (R$ 2 numa venda de R$ 30 são cerca de 7%). Compare pelo valor médio da venda do usuário.
- Maquininha integrada (TEF ou POS) é trabalho grande; pergunte, registre e costuma ficar para depois.

## Nota fiscal

- **Opções:** API de terceiro (Focus NFe, Nuvem Fiscal, PlugNotas, NFE.io, Webmania) ou emissor próprio direto na Secretaria da Fazenda. Terceiro primeiro, atrás do adaptador; emissor próprio quando o volume justificar.
- **Custo por nota** pode igualar a mensalidade do produto (no piloto, cerca de R$ 100 por empresa por mês com 1.500 notas). Entra no preço do plano.
- **Homologação** exige CNPJ, inscrição estadual credenciada, certificado A1 e CSC de um emitente real. Abra o teste grátis do provedor só quando houver cliente piloto. Até lá: provedor falso e validação do XML pelos esquemas oficiais (XSD).
- **Regras variam por estado** (credenciamento do software, responsável técnico, pagamento vinculado, prazos de contingência): núcleo nacional mais configuração por UF.
- **Contingência sem internet** é o ponto difícil; confirme com o fornecedor e com contador antes de prometer.
- Certificado vence em 12 meses: avise antes. Mudança de leiaute tem data marcada (reforma tributária): vira história no plano. Dúvida fiscal vira pendência para o contador, nunca suposição.

## Assinatura do SaaS

- **Opções:** Asaas (aceita pessoa física no início, sem mensalidade, emite NFS-e junto), Stripe Billing (percentual sobre a assinatura), Mercado Pago, Vindi e Iugu (mensalidade alta para quem começa).
- Pix Automático só recebe para pessoa jurídica.
- Estados da empresa cliente: em dia, em atraso, suspensa, com tolerância. Atraso não para a operação no pico: a operação segue alguns dias e a retaguarda avisa.
- Cancelar em poucos cliques, sem multa, com aviso antes de renovar: é a segunda reclamação mais comum contra concorrentes do piloto.
- Chave da plataforma no ambiente do servidor, nunca em tabela de empresa.

## E-mail

| Opção | Grátis (confira) | Observação |
|---|---|---|
| Resend | Cerca de 3.000 por mês, 100 por dia | Até verificar um domínio (SPF, DKIM), só entrega ao dono da conta |
| Brevo | Cerca de 300 por dia | Exige domínio verificado para boa entrega |
| Amazon SES | Centavos por mil | Começa em sandbox; liberar exige pedido |
| Gmail por SMTP | Uso pessoal, poucas centenas por dia | Verificação em duas etapas e senha de app; bom para teste |
| Outlook e Hotmail por SMTP | — | Não serve: a Microsoft desligou o login por senha |

- No desenvolvimento, e-mail vai para o log. Envio real só com uma variável explícita e nunca para domínio reservado (`.test`, `.example`, `example.com`). Os testes nunca enviam.

## Hospedagem

- Liste os processos antes de escolher: servidor web, fila, agendador, websocket, serviços auxiliares, banco, backup e disco persistente para arquivos enviados.
- **Piloto grátis:** Oracle Cloud Always Free, região São Paulo (VM ARM; compile para `aarch64`). Riscos: falta de capacidade ao criar a VM, conta inativa recuperada, backup por sua conta.
- **Pago:** em reais, Magalu Cloud (sem IOF nem câmbio); em dólar, AWS Lightsail São Paulo (some câmbio e IOF).
- **Banco grátis sem servidor (Neon, Supabase)** não serve quando a fila mora no banco e consulta a cada poucos segundos (o banco nunca dorme e estoura a cota), ou quando o plano grátis não tem backup.
- Se o projeto usa RLS com papéis próprios, confirme que o banco gerenciado permite `CREATE ROLE`.
- HTTPS com Caddy (certificado renovado sozinho). Backup diário, cópia semanal fora do provedor e um teste de restauração.

## Tempo real

- Opções: websocket compatível com Pusher (Reverb, local ou gerenciado) ou consulta periódica de 2 a 3 segundos. Confirme o suporte na matriz de capacidades.
- Uma camada única de atualização no frontend, para trocar de opção sem mexer nas telas.
- Canal privado por empresa e área, autorizado no servidor; o conteúdo leva só identificadores. Teste que a empresa A não assina canal da B.
- Página pública (cliente sem login) usa consulta periódica, não conexão aberta.

## Uso sem internet e aplicativo instalável (PWA)

- Instalável: manifesto e service worker. Sem internet só onde o requisito pede (por exemplo, a estação de caixa), não no sistema inteiro.
- Ações feitas sem internet viram eventos numa fila no aparelho (IndexedDB), separada por empresa e pessoa, com limite (quantidade e horas) e aviso perto dele. Identificador gerado no aparelho (UUIDv7) e envio idempotente.
- O servidor confere cada evento contra a versão dos dados que o aparelho usou (preço, catálogo, permissão); o que não confere vai para revisão com o motivo.
- Cache: navegação com rede primeiro, só na rota que precisa abrir sem internet; respostas do Inertia (`X-Inertia`) nunca em cache. No Workbox, `navigateFallback: null`; sem isso as regras de cache se perdem em silêncio.
- Versão nova espera a fila esvaziar e nenhuma venda aberta antes de trocar.

## Endereço e mapa

- Link sem API e sem custo: `https://www.google.com/maps/search/?api=1&query=<endereço>` abre o app de mapas; `https://wa.me/55<número>` abre a conversa.
- Taxa por distância sem serviço pago: a empresa grava latitude e longitude, o cliente toca "usar minha localização", a distância é em linha reta (haversine) e o servidor recalcula antes de aceitar. Rota por rua e geocodificação pagas só com requisito.
- Rastreio ao vivo raramente compensa para quem tem poucos entregadores; um link do entregador com "saí" e "entreguei" basta.

## Upload de imagens

- Reduza no aparelho antes de enviar (canvas, lado maior perto de 1.200 px, JPEG perto de 0,8): foto de celular com 4 MB sobe devagar no 4G.
- O servidor valida tipo e tamanho, guarda num disco público separado e apaga o arquivo antigo na troca. A tela tem lugar reservado quando não há imagem.
- Na hospedagem, o disco persiste entre deploys, ou os arquivos vão para armazenamento de objetos.
