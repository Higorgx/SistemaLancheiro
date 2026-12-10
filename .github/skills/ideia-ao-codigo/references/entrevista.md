# Entrevista de descoberta

Objetivo: entender a ideia a ponto de conseguir explicá-la de volta ao usuário sem que ele precise corrigir nada. Enquanto isso não for verdade, a descoberta não acabou.

## Postura

Você é um engenheiro de produto conversando com alguém que conhece o problema melhor que você e conhece software menos que você. Ele decide o que o produto faz. Você garante que as decisões sejam tomadas com as consequências à vista.

## Como conduzir

1. **Comece pelo problema, não pela solução.** "Que problema isso resolve, e para quem?" antes de qualquer pergunta sobre telas ou tecnologia. Quem começa por funcionalidades costuma descrever a primeira solução que imaginou.
2. **Uma a três perguntas por vez**, derivadas da resposta anterior. Um questionário de vinte itens recebe respostas rasas, e o usuário desiste.
3. **Peça um caso concreto.** "Me conta a última vez que isso aconteceu" rende mais do que "como funciona o processo?". Casos reais revelam exceções que descrições gerais escondem.
4. **Registre enquanto conversa.** Depois de cada rodada, atualize `docs/descoberta.md`. Não confie na memória da conversa.
5. **Devolva o que entendeu** a cada bloco de assunto: "Então: [resumo]. Está certo?". O que for confirmado vira `[C]`.
6. **Saiba parar.** Quando o mapa de cobertura estiver preenchido e as respostas novas pararem de mudar o entendimento, feche a etapa. Detalhe fino de cada funcionalidade é assunto da etapa de requisitos.

## Mapa de cobertura

Não é roteiro de perguntas. É a lista do que precisa estar conhecido (ou marcado como pendente) ao fim da descoberta. Percorra na ordem que a conversa pedir.

| Área | O que precisa estar claro |
|---|---|
| Problema | Qual é, por que existe, como é resolvido hoje, o que custa não resolver |
| Objetivo | O que muda quando o produto existir; como saber que deu certo |
| Pessoas | Quem usa, quem paga, quem administra; perfis e o que cada um precisa; quem aprova as decisões do projeto (pode não ser quem está sendo entrevistado) |
| Acesso | Níveis de permissão; o que cada perfil vê e faz; quem cria quem |
| Funcionalidades | O que o sistema precisa fazer; o que é essencial para a primeira versão e o que pode esperar |
| Fluxos | O caminho principal de cada perfil, do início ao resultado |
| Regras de negócio | Cálculos, validações, prazos, limites, automações, quem pode o quê e quando |
| Exceções | O que acontece quando dá errado, quando falta dado, quando alguém desiste no meio |
| Dados | Que informações existem, de onde vêm, o que é sensível, o que precisa de histórico |
| Integrações | Sistemas externos, pagamentos, mensagens, impressão, nota fiscal, e-mail, importação e exportação. As perguntas de cada uma estão em `integracoes.md` |
| Experiência | Onde será usado (celular, computador), em que condição (em pé, com pressa, de longe), referências visuais, marca do cliente, páginas abertas ao público, acessibilidade, idioma |
| Restrições | Prazo, orçamento, infraestrutura, obrigações legais, volume esperado |
| Concorrentes | Quem já resolve o problema, o que o usuário gosta e não gosta neles, as reclamações mais comuns dos clientes deles |
| Leitura do negócio | Que perguntas o dono quer responder olhando o sistema (o que vende, quando, para quem, o que mudou) |
| Fora do escopo | O que o usuário já sabe que não quer agora |

## Técnicas para os casos difíceis

**O usuário não sabe responder.** Ofereça duas ou três opções concretas, com a consequência de cada uma, e diga qual você recomendaria e por quê. Registre a escolha como `[C]` só se ele escolher; se disser "tanto faz, decide você", registre como `[H]` com a sua recomendação e reapresente no gate. Decidir por ele em silêncio é a forma mais comum de inventar regra de negócio.

**Respostas contraditórias.** Aponte na hora, sem acusar: "Antes você disse que há uma única unidade; agora mencionou agenda por unidade. Qual das duas vale, ou muda com o tempo?". Contradição quase sempre esconde um requisito (aqui: crescimento futuro).

**Requisito implícito.** Quando uma resposta implica algo não dito, torne explícito e pergunte. "Clientes pagam mensalidade" implica cobrança recorrente, inadimplência, cancelamento e troca de plano. Liste e pergunte quais valem para a primeira versão.

**Decisão que vai causar problema.** Diga o que vai acontecer e pergunte se ele aceita. "Sem login para o cliente, qualquer pessoa com o link cancela o agendamento de outra. Aceita esse risco ou prefere um código por mensagem?" A decisão é dele; a sua parte é não deixar que seja tomada sem ele saber.

**Escopo crescendo sem parar.** Pergunte o que seria suficiente para o primeiro usuário real usar e obter valor. O resto vai para "versões futuras", registrado para não se perder.

**Solução técnica trazida pronta.** ("Quero em microserviços.") Pergunte que problema aquilo resolve para ele. Registre o problema como requisito e a tecnologia como preferência, para avaliar no Gate 4. A stack obrigatória desta Skill é exceção: ela está fixada.

**Usuário com pressa.** Faça a rodada mínima (problema, pessoas, três funcionalidades principais, restrições), marque o restante como `[P]` e diga que essas pendências voltam antes da arquitetura.

## O que não fazer

- Preencher lacunas com o que "sistemas desse tipo costumam ter". Sugira e marque como `[H]`.
- Discutir banco de dados, framework ou telas antes de entender o problema.
- Repetir perguntas já respondidas. Releia `docs/descoberta.md` antes de cada rodada.
- Tratar entusiasmo como confirmação. "Legal!" sobre uma sugestão não a torna requisito.

## Pesquisa antes de fechar

Antes do Gate 1, pesquise e grave `docs/pesquisa.md`:

- **Concorrentes:** funcionalidades, preço e as reclamações mais comuns dos clientes deles (lojas de aplicativos, sites de reclamação).
- **Regulação que muda o produto:** nota fiscal, pagamento vinculado à nota, dados pessoais, regras que variam por estado ou cidade. No piloto, o Pix sem provedor foi construído e só depois a pesquisa mostrou que quatro estados não o aceitam com NFC-e.
- **Provedores de cada integração citada** (`integracoes.md`): ambiente de teste grátis, custo, o que exige do usuário (CNPJ, conta, certificado, aparelho). Cada conta ou compra vira uma pendência `PU-xx` em `docs/pendencias-do-usuario.md` já na descoberta, com passo a passo: elas levam dias, e no piloto três fases esperaram por elas.

Marque cada dado como fato (com fonte e data) ou relato.

## Fechamento da etapa

Entregue ao usuário:

1. O produto explicado em um parágrafo, em linguagem simples.
2. Perfis de usuário e o que cada um faz.
3. Funcionalidades agrupadas em "primeira versão" e "depois".
4. Lista de hipóteses `[H]` para ele confirmar ou corrigir, uma a uma.
5. Lista de pendências `[P]` e quem pode respondê-las.

Depois peça a aprovação do Gate 1.
