# Estratégia de integrações com terceiros

Atualizado em: 2026-12-10

Uma linha por integração. Regra que vale para todas: toda integração começa por um adaptador com provedor falso, e os testes nunca falam com o serviço real (`src/adapters/`). Detalhes e fontes ficam em `docs/pesquisa-pagamentos-fiscal-hospedagem.md`, `docs/custo-e-preco.md` e `docs/pesquisa-painel-da-plataforma.md`.

**Tipo:**
- **própria**: o Lancheiro faz sem terceiro;
- **direta por API**: o Lancheiro fala com o serviço do dono do dado, sem intermediário;
- **intermediada**: um fornecedor fica no meio, cobrando por isso.

| Integração | Tipo | Fornecedor | Custo | Risco | Prioridade | Decisão |
|---|---|---|---|---|---|---|
| NFC-e (cupom fiscal) | Intermediada | Focus NFe (Nuvem Fiscal encerrou em 31/07/2026) | R$ 62,90 por CNPJ com 500 notas (Retail), ou R$ 657,90 pela conta com CNPJ ilimitado (Retail+); vira adicional pago de R$ 119 | Médio: custo por nota cresce com o movimento; depende de CNPJ, IE e A1 da loja para homologar | Alta, depois do CNPJ do usuário | D-97, D-98 |
| NFC-e própria (direto na SEFAZ-SP) | Própria | — | Sem custo por nota; custo de desenvolvimento e manutenção | Alto: assinatura de XML em Rust, leiaute que muda, homologação exige CNPJ credenciado | Em aberto, sem história | `docs/modulo-fiscal-proprio.md` |
| Pix da venda com baixa automática | Direta por API (conta da loja, por OAuth) | Mercado Pago | Taxa do Mercado Pago, paga pela loja | Médio: homologação da aplicação; o dinheiro nunca passa pela plataforma | Média | Parte 1, PU-003 |
| Pix pela chave (sem baixa automática) | Própria | — | Zero | Baixo: a conferência é manual; não atende RS, MT, GO e CE a partir de 05/04/2027 | Feita | D-23 |
| Cobrança da mensalidade das lojas | Intermediada | Asaas | R$ 2,15 por Pix ou boleto; cartão 2,99% + R$ 0,49 | Baixo; o Pix Automático só vale com CNPJ | Alta para a F22 (com provedor falso); real depois da PU-004 | Parte 2, D-99 |
| NFS-e da mensalidade | Intermediada | Asaas (junto com a cobrança) | R$ 0,49 por nota | Baixo; só com CNPJ | Depois do CNPJ | Parte 4C |
| iFood (receber pedidos) | Direta por API | API oficial do iFood (Merchant, Order, Events) | Sem tabela pública de preço para a API | Médio: homologação exige conta com CNPJ e app pronto; polling a cada 30 s mantém a loja aberta no iFood | Fase nova depois do fiscal (F23) | D-100 |
| WhatsApp por QR Code | Própria (serviço Node com Baileys) | — | Zero | Médio: não oficial, o número pode ser bloqueado; o aviso ao dono já existe | Feita, continua | D-17, D-101 |
| WhatsApp API oficial | Direta por API | Meta (Cloud API) | Cobrança da Meta por conversa, paga pela loja | Baixo | Modo opcional da loja, continua | D-17, D-101 |
| Impressão de comanda | Própria (agente local ESC/POS e Bluetooth do aparelho) | — | Zero | Baixo | Feita | D-08, D-68 |
| E-mail transacional | Intermediada | Resend (teste) ou Gmail SMTP com senha de app | Zero no plano grátis | Baixo | Decidir antes da produção | PU-015 |
| CEP para endereço | Direta por API, no navegador | ViaCEP | Zero | Baixo: fora do ar, a pessoa digita | Feita | — |
| Localização no mapa | Direta por API, no navegador | Nominatim (OpenStreetMap) | Zero, com limite de uso justo | Baixo: sem localização, o tempo de entrega usa a faixa do meio | Feita | — |
| Tempo real (cozinha, mesas, painel de senha) | Própria | Reverb do framework | Zero | Baixo | Feita | D-05 |
| Hospedagem | Intermediada | Oracle Always Free (piloto), Hostinger SP (primeiras lojas), Magalu (escala) | R$ 0, depois R$ 42,99 a R$ 77,99, depois a partir de R$ 224 | Médio: Oracle grátis pode recuperar a conta; fora do Brasil traz câmbio, latência e transferência internacional | Alta antes da primeira loja | D-102 |
| Backup do banco fora do servidor | Intermediada | Cloudflare R2 (ou Storage Box, se a VM for Hetzner) | Grátis até 10 GB; menos de R$ 5 com 20 lojas | Baixo, se a restauração for testada todo mês | Alta antes da primeira loja | D-102 |
