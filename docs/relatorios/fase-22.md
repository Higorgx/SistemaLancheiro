# Relatório da Fase 22 — Painel da plataforma

Data: 2026-12-10. Histórias: H150 a H158. Tag: `fase-22`.

A H159 (Asaas de verdade) espera a conta no Asaas (PU-004). Até lá, a cobrança passa pelo provedor falso. A fase absorveu a F15 (H91 a H94).

## O que ficou pronto

- Equipe da plataforma (H150, D-105):
  - três papéis: dono da plataforma, financeiro e suporte;
  - segundo fator obrigatório; sem ele, o `/plataforma` não abre;
  - painel com moldura própria;
  - auditoria da plataforma que nem a aplicação altera ou apaga.
- Lojas e ficha (H151, D-106):
  - busca e filtros por saúde, plano e estado;
  - saúde de 0 a 100 com o motivo escrito;
  - retrato de uso por dia, só com números, gravado de hora em hora e fechado às 4 h.
- Planos (H152, D-107):
  - três planos com funcionalidades e limite de pessoas;
  - exceção por loja, com motivo e prazo;
  - interruptor geral por funcionalidade;
  - nota fiscal desabilitada com "Ainda não disponível.";
  - limite de pessoas conferido no servidor.
- Assinatura (H153, D-108):
  - loja nova em teste de 14 dias no Completo;
  - troca de plano pelo adaptador de cobrança;
  - webhook com token, idempotente pelo id do evento, que confere a cobrança no provedor antes de mudar algo.
- Inadimplência (H154, D-110):
  - régua às 4 h: 7 dias restrita, 14 suspensa, 60 cancelada;
  - restrita: a retaguarda só lê, e PDV, cozinha, mesas e cardápio continuam vendendo;
  - suspensa: só a tela Assinatura abre, e o cardápio público diz "Loja indisponível no momento";
  - pagamento reativa na hora;
  - tela Assinatura para o dono escolher o plano.
- Suporte auditado (H155, D-111):
  - sessão só leitura de 30 minutos, com motivo;
  - telas com dado de cliente fechadas;
  - faixa com "Encerrar sessão";
  - registro na auditoria da plataforma (abertura e cada tela) e na da loja.
- Ações controladas (H156, D-112):
  - estender teste (até 30 dias somados);
  - suspender com o nome da loja digitado;
  - reativar;
  - registrar pagamento por fora, que o webhook não desfaz;
  - cada ação conforme o papel, com motivo, nas duas auditorias.
- Visão geral (H157, D-113):
  - lojas por estado e receita mensal recorrente;
  - testes que viraram pagantes e cancelamentos do mês;
  - lojas paradas e inadimplência por idade;
  - o suporte vê só contagens.
- Comunicados (H158, D-114): aviso para todas as lojas ou por plano, com início e fim, em faixa na retaguarda.
- Acerto (D-115): o plano vale também no WhatsApp. As regras da plataforma viraram função do banco, que a loja só chama para si mesma.

## Como testar

Pré-requisitos e subida: os mesmos da Fase 10. Para entrar no painel, crie uma pessoa da equipe com `laravel admin:criar` e ligue o segundo fator em `/plataforma/seguranca`.

Passos sugeridos:

1. No painel, abra Visão geral. Depois abra Lojas, entre na ficha da Lancheria do Zé e veja uso, pessoas, plano e histórico.
2. Em Planos, desligue "Mesa" para todas as lojas com um motivo. Na loja, Configurações mostra Mesa desabilitada com o motivo. Religue.
3. Na ficha, use "Estender teste" com 5 dias. Depois "Suspender": digite o nome da loja e um motivo. Na loja, toda tela leva a Assinatura, e o cardápio público diz que está indisponível. Use "Reativar" na ficha: a loja volta.
4. Na ficha, abra "Sessão de suporte" com um motivo. Você entra na loja com a faixa amarela. Salvar Configurações é recusado com aviso, e Clientes não abre. Use "Encerrar sessão". O histórico da loja mostra o acesso do suporte.
5. Em Comunicados, publique um aviso para todas as lojas, de agora até amanhã. Na retaguarda da loja aparece a faixa "Aviso do Lancheiro". Use "Tirar do ar".
6. Numa loja de teste, nunca na que atende cliente pelo WhatsApp: como proprietário, em Configurações → Assinatura, escolha o plano Balcão e confirme. Configurações passa a mostrar Mesa e WhatsApp como "Não faz parte do plano Balcão.".

## Revisão independente

Um agente sem o contexto da implementação leu o código da fase e respondeu três perguntas.

1. **O que quebra a loja que paga em dia?** A conferência de estoque do PDV ficava fora da lista da operação: na loja restrita, o PDV travava antes de vender. Corrigido.
2. **O que vaza na sessão de suporte?** O PDV levava a lista de clientes e o segredo do agente. A tela do WhatsApp mostrava telefones e o segredo do webhook. A Assinatura e a ficha mostravam valores. Fechados; a sessão também acaba se a pessoa sai da equipe.
3. **O que o provedor de cobrança desfaz?** Suspensão manual caía com o próximo pagamento. Reativação manual voltava a atraso no próximo aviso da mesma cobrança. Corrigidos com `suspensa_manualmente` e `atraso_perdoado_ate` (migração 000091).

Outros achados corrigidos (D-116):

| Achado | Correção |
|---|---|
| Régua podia sobrescrever o estado que o webhook acabou de mudar | o UPDATE confere o estado lido |
| Recalcular sem pagamento apagava o início do atraso | mantém o início até haver pagamento |
| Liberação mais nova vencia um bloqueio vigente | bloqueio sempre ganha |
| Loja cancelada mantinha as funcionalidades | cancelada bloqueia como suspensa |
| Pagamento por fora não aparecia para o dono | vai ao histórico da loja |
| Incluir na equipe trocava o papel de quem já estava, até o próprio | recusa quem já está |
| Lojas paradas contavam suspensas e usavam dias em UTC | só lojas no ar, dias de São Paulo |

Testes que a revisão achou fracos e foram reforçados:
- a varredura de rotas de escrita do suporte não lia rota quebrada em várias linhas;
- o teste da suspensa não comparava os produtos antes e depois;
- faltava escrita na restrita (estoque aceito, produto recusado com 423).

A suíte de navegador achou mais dois defeitos, também corrigidos:
- a tela Segurança quebrava, porque o Inertia v3 chama o layout primeiro com as props;
- a abertura da loja sumia de Configurações quando o cardápio estava desligado.

Três testes de navegador dependiam da ordem em que rodam e foram acertados:
- H120: a pausa agora confirma num diálogo de alerta;
- H124: a lista de produtos também tem "Disponível para venda", então o teste espera a ficha abrir;
- telas e Painel: os primeiros passos somem depois da primeira venda, e outro teste pode vender antes. O teste do Painel passou a usar uma loja nova.

## Critério de aceite × teste

| CA | Teste |
|---|---|
| H150 CA1 a CA3 | `tests/integracao/plataforma.rs` (equipe vê todas as lojas, painel exige segundo fator, quem não é da equipe não entra, dono gere a equipe com auditoria, auditoria não se altera) |
| H151 CA1 a CA3 | `plataforma.rs` `retrato_de_uso_alimenta_a_ficha_da_loja`, `retrato_de_uso_nao_guarda_dado_de_cliente`; unidade `uso::saude` |
| H152 CA1 a CA4 | `tests/integracao/planos.rs`; unidade `funcionalidades` (ordem das regras, limite, aplicar) |
| H153 CA1 a CA3 | `tests/integracao/assinaturas.rs` (teste na criação, troca pelo provedor, webhook com token e idempotente) |
| H154 CA1 a CA3 | `tests/integracao/inadimplencia.rs` (restrita vende e não muda a retaguarda, suspensa só abre a assinatura e o pagamento reativa, régua, escolha do plano); unidade `assinaturas::pela_regua`, `faixa`, `loja_ativa::recusa` |
| H155 CA1 a CA3 | `tests/integracao/suporte.rs` (só leitura e auditoria nos dois lados; telas com dado de cliente, segredo ou valor fechadas; toda rota de escrita da loja recusada; sessão acaba quando a pessoa sai da equipe) |
| H156 CA1 | `tests/integracao/acoes_controladas.rs` (estender, suspender e reativar por papel; pagamento por fora que o provedor não desfaz; suspensão e reativação manuais que o provedor não desfaz) |
| H157 CA1 | `tests/integracao/visao_geral.rs` |
| H158 CA1 | `tests/integracao/comunicados.rs` |
| D-115 | `planos.rs` `whatsapp_respeita_o_plano_dentro_da_transacao_da_loja` |

## Tempo por história

Medido pelos horários dos commits (`git log`), do commit anterior ao da história.

| História | Commit | Minutos |
|---|---|---|
| H150 | 10/12 01:15 | feita junto com a H149 de outra sessão; o intervalo não mede a história |
| H151 | 10/12 01:25 | 10 |
| H152 | 10/12 01:39 | 14 (com a taxa de serviço de outra frente no meio) |
| H153 | 10/12 01:49 | 10 |
| H154 | 10/12 02:12 | 10 (a H180, pedido avulso, ficou entre 01:49 e 02:02) |
| H155 | 10/12 02:20 | 8 |
| H156 | 10/12 02:27 | 7 |
| H157 | 10/12 02:30 | 3 |
| H158 | 10/12 02:35 | 5 |

## Checklist de interface

- [x] Painel só para a equipe, com o menu por papel; o servidor confere o papel em cada rota.
- [x] Toda ação sobre loja pede motivo; ações que mudam a loja aparecem no histórico do dono.
- [x] Faixas da loja (teste, atraso, restrita, suporte, comunicado) não se fecham e dizem o que fazer.
- [x] Escolher plano, abrir, fechar, pausar e retomar a loja pedem confirmação.
- [x] Valores em reais com "R$"; o suporte não vê valores na visão geral.

## Problemas conhecidos e replanejamento

- **Lojas que já existiam entram em restrita em 24/12** se ninguém escolher plano e pagar (D-110). Até o Asaas (PU-004), a equipe estende o teste pela ficha.
- **Suporte com escrita e acesso de emergência** ficam para a resposta à pergunta 5 da pesquisa (`docs/pesquisa-painel-da-plataforma.md`).
- **Segundo fator na hora da ação e aviso ao dono por e-mail e WhatsApp** (D-112) não entraram; hoje o aviso é o histórico da loja.
- **Receita mês a mês** precisa de foto diária das assinaturas (D-113).
- **Venda aberta na sessão de suporte** mostra o nome do cliente (D-111).
- **Aviso do provedor que falhou no tratamento** fica anotado com o erro, mas não se reprocessa. Entra com o Asaas de verdade (H159).
- **Aceitar convite entra sem pedir o segundo fator.** Vem de antes da fase.
- **Teste de navegador H97 do WhatsApp** espera o serviço fora do ar. Nesta máquina o serviço atende clientes e fica no ar, então o teste falha aqui.

## Fechamento

A revisão e as correções correram das 02:41 (último commit das histórias) às 03:31. A suíte completa rodou às 03:15 com a máquina sobrecarregada: carga média entre 32 e 39 em 12 núcleos, por outros projetos e pelo antivírus. Rust, frontend, serviço de WhatsApp e build passaram. Nos testes de navegador, 111 passaram e 11 falharam por tempo esgotado ou pela ordem em que rodaram. A segunda rodada, com um processo só, repetiu os seis arquivos com falha: 47 passaram e 2 falharam. Um deles dependia de a loja do Zé nunca ter vendido e foi acertado para usar uma loja nova. O outro é o H97 do WhatsApp, que espera o serviço fora do ar; aqui ele atende clientes e fica no ar.

A H159 (Asaas de verdade) fica para quando a conta no Asaas existir (PU-004). A fase fecha sem ela, com o provedor falso cobrindo os testes.

## Saída da suíte completa

Primeira rodada (`scripts/suite.sh` sem o `npm ci` do serviço de WhatsApp, que está no ar):

```
    2s  cargo fmt --check
   80s  testes Rust          (87 de unidade e 306 de integração, todos passaram)
    6s  tipos do frontend
    4s  lint e formatação do frontend
    7s  serviço de WhatsApp: tipos e testes (sem npm ci)
    9s  build do Vite
  374s  Playwright           (111 passaram, 11 falharam)
  482s  total
```

Segunda rodada, um processo, arquivos `cardapio`, `delivery-pdv`, `estoque`, `pix`, `telas` e `whatsapp`:

```
  47 passed, 2 failed (7.0m)
  ✘ telas.spec.ts:401 Painel sem service worker  -> acertado (loja nova) e passou sozinho
  ✘ whatsapp.spec.ts:73 H97                      -> serviço de WhatsApp no ar nesta máquina
```
