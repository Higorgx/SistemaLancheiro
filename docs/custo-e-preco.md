# Custo e preço

Atualizado em: 2026-12-10

Quanto custa manter uma loja no Lancheiro e quanto cobrar. Fontes de preço: `docs/pesquisa-pagamentos-fiscal-hospedagem.md` (partes 2, 3 e 5) e `docs/pesquisa-painel-da-plataforma.md` (seção 5.4), mais as cotações novas deste arquivo, com fonte ao lado.

Câmbio: dólar PTAX de venda de 09/12/2026, **R$ 5,6853**; euro PTAX de venda de 08/12/2026, **R$ 6,2783** [C-01]. Serviço cobrado em moeda estrangeira no cartão paga **IOF de 3,5%** (Decreto 12.499/2025) [C-02]. O spread do banco no cartão (em geral de 4% a 6%) não está nas contas: some isso a toda linha em dólar ou euro.

## 1. Planos propostos

Decisão do usuário (D-98): **o fiscal não entra no Balcão.** Os preços abaixo são a proposta da pesquisa do painel; nomes e valores finais ainda são decisão do usuário.

| Plano | Preço de referência | Para quem |
|---|---|---|
| Balcão | R$ 119 | Só balcão, 3 pessoas, 1 PDV, cardápio com até 300 pedidos por mês |
| Delivery | R$ 189 | Mais delivery, WhatsApp, Pix pela chave; 6 pessoas, 2 PDVs, 1.000 pedidos |
| Completo | R$ 279 | Tudo, inclusive mesa, estoque com ficha, CMV, tendências e várias lojas |

## 2. Custo fixo por loja (sem fiscal)

Com 20 lojas pagantes:

| Item | Por loja por mês | Base |
|---|---|---|
| Hospedagem com backup fora do servidor | R$ 4 | Hostinger KVM 2 em São Paulo na renovação (R$ 77,99) + backup no Cloudflare R2 (grátis até 10 GB), dividido por 20 (seção 5) |
| Cobrança da mensalidade (Asaas) | R$ 2,15 | Pix ou boleto; no cartão, 2,99% + R$ 0,49 [Parte 2] |
| Imposto sobre a receita | 6% do preço | Simples, Anexo III, 1ª faixa, com fator R (Parte 4C) |
| WhatsApp (Baileys, D-17) | R$ 0 | Serviço próprio |
| E-mail | R$ 0 | Plano grátis do provedor (PU-015) |

| Plano | Preço | Imposto | Asaas | Hospedagem | **Sobra por loja** |
|---|---|---|---|---|---|
| Balcão | R$ 119 | R$ 7,14 | R$ 2,15 | R$ 4 | **R$ 105,71** |
| Delivery | R$ 189 | R$ 11,34 | R$ 2,15 | R$ 4 | **R$ 171,51** |
| Completo | R$ 279 | R$ 16,74 | R$ 2,15 | R$ 4 | **R$ 256,11** |

A sobra ainda paga contador (R$ 139 a R$ 225 por mês, Parte 4D), suporte e o próprio trabalho.

## 3. Cotação do fiscal (NFC-e por intermediário)

Pedido do usuário: Focus NFe e Nuvem Fiscal, com a resposta de "por CNPJ ou pela conta inteira" e de como fica com várias lojas.

| Fornecedor | Por CNPJ ou pela conta? | Preço | Com várias lojas | Estado |
|---|---|---|---|---|
| **Focus NFe**, plano Retail | **Por CNPJ** (1 CNPJ por assinatura) | R$ 62,90 com 500 NFC-e e 100 NF-e; excedente R$ 0,055 por NFC-e [C-03] | Uma assinatura Retail por loja, todas na mesma conta da plataforma | Ativo, preço oficial |
| **Focus NFe**, plano Retail+ | **Pela conta** (CNPJ ilimitado) | R$ 657,90 com 9.000 NFC-e e 1.000 NF-e; excedente R$ 0,065 [C-03] | Todas as lojas no mesmo plano, e as notas somam | Ativo, preço oficial |
| Focus NFe, Start | Base para 3 CNPJs + R$ 39,90 por CNPJ a mais | R$ 119,90 com 100 documentos por CNPJ; excedente R$ 0,11 [C-03] | Caro para NFC-e: feito para NF-e | Ativo |
| **Nuvem Fiscal** | — | — | — | **Encerrada em 31/07/2026.** O suporte passou ao ACBr [C-04]. **Descartada** |
| Brasil NFe | Por CNPJ | R$ 49,90 por CNPJ, NF-e e NFC-e ilimitadas [C-05] **[Relato]** | Uma assinatura por loja | Conferir no site e no teste |
| ACITEC | Por CNPJ | R$ 84,90 com 100 documentos; excedente R$ 0,10 [C-05] **[Relato]** | Uma por loja | Conferir |
| API NeXT | Pela conta (soma os CNPJs) | R$ 529 até 50 mil NF-e e NFC-e [C-05] **[Relato]** | Bom com muitas lojas | Conferir |

**Custo do fiscal por loja na Focus NFe:**

| Notas por loja por mês | Retail, cada loja com o seu (por CNPJ) | Retail+ com 10 lojas | Retail+ com 20 lojas | Retail+ com 50 lojas |
|---|---|---|---|---|
| 300 (10 por dia) | R$ 62,90 | R$ 65,79 | R$ 32,90 | R$ 13,16 |
| 600 (20 por dia) | R$ 68,40 | R$ 65,79 | R$ 42,65 | R$ 40,46 |
| 1.500 (50 por dia) | R$ 117,90 | R$ 104,79 | R$ 101,51 | R$ 98,57 |

Contas: Retail = 62,90 + (notas − 500) × 0,055. Retail+ = (657,90 + (notas totais − 9.000) × 0,065) ÷ lojas.

Leitura:
- Até umas 10 lojas, cada loja no Retail (por CNPJ). A partir daí, o Retail+ (pela conta) fica mais barato, e com muitas lojas vale pedir o Enterprise.
- O custo cresce com o movimento da loja: a lanchonete grande, que é justamente quem compra o Completo, é a que mais gasta nota.

## 4. Fiscal: dentro do Completo ou adicional pago?

| Opção | Sobra do Completo com loja de 600 notas | Com loja de 1.500 notas | Risco |
|---|---|---|---|
| A. Fiscal incluído no Completo (R$ 279) | R$ 256,11 − 68,40 = **R$ 187,71** | R$ 256,11 − 117,90 = **R$ 138,21** | A loja de maior movimento come quase metade da sobra, e o preço do Completo não acompanha |
| B. **Adicional pago: "Nota fiscal", R$ 119 por mês com 1.000 NFC-e e excedente de R$ 0,10**, oferecido no Delivery e no Completo | Adicional rende 119 − 7,14 = 111,86 e custa 68,40: **+ R$ 43,46** sobre os R$ 256,11 | 169 − 10,14 = 158,86 contra 117,90: **+ R$ 40,96** | Nenhum relevante. MEI em SP é dispensado de NFC-e para pessoa física até 31/12/2026 (Parte 4A) e não pagaria por algo que não usa |

**Recomendação: B, adicional pago.**
- Cobre o custo em qualquer volume.
- Não encarece o Completo para quem ainda não emite.
- Segue o mercado: Goomer, por exemplo, deixa o fiscal para o PDV conectado.

Reavaliar a inclusão no Completo em dois casos:
- se o módulo próprio de NFC-e sair (`docs/modulo-fiscal-proprio.md`), porque o custo por nota cai para perto de zero;
- se a escala no Retail+ levar o custo abaixo de R$ 45 por loja.

## 5. Hospedagem: fora do Brasil contra São Paulo

O sistema roda com servidor Rust, fila, Reverb, serviço de WhatsApp e PostgreSQL. Para até 20 lojas, uma VM de 2 a 4 vCPU e 4 a 8 GB de RAM basta. Em todas as linhas o backup do banco é diário (`pg_dump` comprimido), guarda 7 diários, 4 semanais e 6 mensais, e vai para um armazenamento **fora do servidor**. Com até 20 lojas, isso dá bem menos de 50 GB.

| Opção | Onde fica | VM | Backup diário fora do servidor | Total por mês em reais (com IOF quando em moeda estrangeira) | Latência aproximada até SP |
|---|---|---|---|---|---|
| Contabo Cloud VPS (4 vCPU, 8 GB) | Europa | € 4,40 [C-06] **[Relato]** | Cloudflare R2: grátis até 10 GB, depois US$ 0,015 por GB [C-07] | € 4,40 × 6,2783 × 1,035 = **R$ 28,59** | ~200 ms |
| Hetzner CX23 (2 vCPU, 4 GB) + IPv4 | Alemanha ou Finlândia | € 5,49 + € 0,50 [C-08] | Storage Box BX11, 1 TB: € 3,20 [C-09] | € 9,19 × 6,2783 × 1,035 = **R$ 59,72** | ~200 ms |
| Hetzner CX33 (4 vCPU, 8 GB) + IPv4 | Alemanha ou Finlândia | € 8,49 + € 0,50 [C-08] | Storage Box BX11: € 3,20 | € 12,19 × 6,2783 × 1,035 = **R$ 79,21** | ~200 ms |
| DigitalOcean (2 vCPU, 4 GB) | EUA | US$ 24 [C-10] | Backblaze B2: grátis até 10 GB, depois US$ 6,95 por TB [C-07] | US$ 24 × 5,6853 × 1,035 = **R$ 141,22** | ~120 ms |
| **Oracle Cloud Always Free** (ARM, até 2 OCPU e 12 GB) | **São Paulo** | R$ 0 [Parte 5] | Object Storage da Oracle (20 GB grátis) + cópia semanal no R2 (grátis) | **R$ 0** | ~10 ms |
| **Hostinger KVM 2** (2 vCPU, 8 GB) | **São Paulo**, cobrança em reais | R$ 42,99 no contrato de 24 meses pago à vista (R$ 1.031,76); renova a R$ 77,99 [C-11] **[Relato]** | R2 (grátis até 10 GB) | **R$ 42,99 a R$ 77,99**, sem IOF | ~10 ms |
| Magalu Cloud (2 vCPU, 8 GB) com PostgreSQL na VM | **Sudeste**, cobrança em reais | R$ 129,99 [Parte 5] | R2 ou armazenamento da Magalu (preço não confirmado) | **cerca de R$ 130 a R$ 135**, sem IOF | ~10 ms |
| Magalu Cloud com PostgreSQL gerenciado | Sudeste | R$ 129,99 + R$ 94,22 [Parte 5] | Backup gerenciado + cópia no R2 | **R$ 224,21** | ~10 ms |
| AWS Lightsail (4 GB) | São Paulo | US$ 24 [Parte 5] | R2 | US$ 24 × 5,6853 × 1,035 = **R$ 141,22** | ~10 ms |

**Fora do Brasil é mais barato, mas tem três custos que não aparecem no preço:**
1. **Câmbio e IOF.** O valor em reais muda todo mês. O euro subiu cerca de 4% só entre 30/11 e 08/12/2026 [C-01].
2. **Latência.** Uns 200 ms a mais em cada clique da retaguarda e em cada abertura do cardápio no 4G do cliente. O PDV aguenta, porque grava primeiro no aparelho (D-07); o cardápio e a retaguarda ficam mais lentos.
3. **LGPD.** Dado de cliente brasileiro num servidor no exterior é transferência internacional (art. 33). Ela precisa de base própria, por exemplo cláusulas-padrão da ANPD (Resolução CD/ANPD nº 19/2024), e tem de constar nos termos e no anexo de tratamento de dados. Certeza **média**: confirmar com quem revisar os termos.

**Recomendação:**

| Fase | Opção | Por mês |
|---|---|---|
| Piloto sem receita | Oracle Always Free em São Paulo, com o backup do quadro acima | R$ 0 |
| Primeiras lojas pagantes (até umas 20) | **Hostinger KVM 2 em São Paulo**, PostgreSQL na VM, backup diário no R2. Mesmo na renovação sai mais barato que qualquer opção em dólar, sem IOF nem risco de câmbio | R$ 42,99 a R$ 77,99 |
| Quando precisar de banco gerenciado ou de mais de uma VM | Magalu Cloud | a partir de R$ 224 |

Fora do Brasil (Contabo ou Hetzner) só vale se o dinheiro for muito curto e o usuário aceitar a latência e a cláusula de transferência internacional.

## Fontes

Acesso em 2026-12-10.

- [C-01] Euro e dólar PTAX de dezembro de 2026: https://www.portaldefinancas.com/cambio/ptax/2026 e https://trademap.com.br/noticias/news-8689292; dólar de 09/12 na Parte 5 da pesquisa
- [C-02] IOF de 3,5% em compra internacional com cartão, Decreto 12.499/2025: https://www.arqfinance.com/pt-BR/articles/aliquota-iof-compras-exterior-cartao/ e https://wise.com/br/blog/iof-cartao-internacional
- [C-03] Focus NFe, Preços (página oficial): https://focusnfe.com.br/precos/ **[Fato]**
- [C-04] Nuvem Fiscal encerrada: https://www.projetoacbr.com.br/forum/topic/91922-comunicado-de-desativa%C3%A7%C3%A3o-do-servi%C3%A7o-nuvem-fiscal-22042026/, https://suporte.nuvemfiscal.com.br/t/encerramento-do-suporte-nuvemfiscal-e-migracao-para-o-acbr/5347, https://3xtec.mintlify.app/migracao/nuvem-fiscal **[Relato, várias fontes concordam]**
- [C-05] Outros fornecedores fiscais (terceiros): https://app.acitec.org.br/nota-fiscal-eletronica/migrar-da-nuvem-fiscal/, https://www.apinext.com.br/, https://www.brasilnfe.com.br/products/nf-e/ **[Relato]**
- [C-06] Contabo, preços de 2026 (terceiros): https://keenrig.com/en/blog/best-vps-for-self-hosting e https://stackrates.ai/compare/contabo-vs-digitalocean/ **[Relato]**
- [C-07] Cloudflare R2 e Backblaze B2: https://leanopstech.com/blog/cloud-storage-pricing-comparison-2026/ e https://www.mrplanb.com/storage/best-cloud-storage-for-backup **[Relato]**
- [C-08] Hetzner depois dos aumentos de abril e junho de 2026: https://trackvps.com/hetzner-cloud-pricing e https://agentdeals.dev/hetzner-pricing-2026 **[Relato]**
- [C-09] Hetzner Storage Box BX11: https://serverpromos.com/en/offers/hetzner-storage-box-bx11 e https://cloudtier.io/storage/hetzner/hetzner-storage-box-bx11/ **[Relato]**
- [C-10] DigitalOcean Droplets: https://devvpscompare.com/provider/digitalocean/ e https://betterstack.com/community/guides/web-servers/digitalocean-review/ **[Relato]**
- [C-11] Hostinger VPS em reais (out/2026): https://dev.to/sinalaberto/vps-hostinger-na-black-friday-preco-promo-vs-renovacao-em-reais-28102026-460e e https://agenciamktmiranda.com.br/blog/hostinger-vps **[Relato]**; conferir em hostinger.com/br/servidor-vps antes de contratar
