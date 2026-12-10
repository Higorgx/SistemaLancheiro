# Design de interface

Como montar o sistema de design de um produto e o que toda tela precisa ter. Vale para qualquer biblioteca de componentes: as regras falam de tokens, CSS e comportamento, não de Vue ou React.

O resultado é `docs/design.md`, escrito na arquitetura e aprovado no Gate 4, com os tokens implementados na fase 0. Seções: direção visual, cores, tipografia, espaço e forma, temas, movimento, molduras, componentes base, estados, texto, acessibilidade e o desenho em texto das telas principais de cada perfil.

## Como escrever o `docs/design.md` com o usuário

Não há modelo pronto de propósito: um arquivo preenchido a partir de um esqueleto sai com cara de esqueleto. O `design.md` nasce de uma conversa curta, na arquitetura, depois do PRD aprovado.

1. **Pergunte antes de desenhar**, uma pergunta por vez, aproveitando o que a entrevista e o PRD já responderam:
   - Onde o sistema é usado e em que condição: balcão com pressa, escritório, rua, celular com sol na tela, cozinha com vapor, tela lida de longe?
   - Quem usa cada superfície (operação, retaguarda, página pública) e com que mão livre: em pé, com luva, com uma mão só?
   - A empresa já tem marca (logo, cores, fonte)? Ela vale para o sistema inteiro ou só para as páginas públicas dos clientes?
   - Que objetos, materiais e cores o mundo desse negócio já tem? (No piloto: comanda térmica, placa de preços, mostarda e ketchup, inox.)
   - Três palavras de como o sistema deve parecer, e uma de como ele não pode parecer.
   - Um sistema ou site que a pessoa admira e um que detesta, e o motivo de cada um.
   - Alguma cor proibida ou obrigatória? Tema escuro é necessidade (ambiente escuro, tela ligada o dia todo) ou preferência?
   Resposta "não sei" vira `[H]`: você escolhe pelo assunto do produto e marca a escolha para revisão no Gate 4.
2. **Proponha duas ou três direções em texto**, cada uma com nome, de onde veio (que objeto ou material do negócio), quatro a seis cores com papel e valor, a família de letra e o elemento próprio que se repete. Mostre uma tela principal de cada direção em desenho de texto. Para cada direção, diga o risco ("lê mal no sol", "parece banco").
3. **Confira cada direção contra o visual de modelo pronto** (seção seguinte). Se uma delas serviria para qualquer produto parecido, troque-a antes de mostrar.
4. **O usuário escolhe ou mistura.** Com a escolha, escreva o arquivo com as seções da lista acima, tokens nos dois temas com o contraste já calculado e as telas principais de cada perfil em desenho de texto. A direção recusada fica registrada em `docs/decisoes.md`, com o motivo, para não voltar.
5. **Fase 0 implementa e mostra.** Parta de `assets/ui/` (componentes de partida com tokens por papel, sem identidade própria). Os tokens entram no arquivo único de estilos, uma tela de amostra (botões, campos, avisos, selos, lista, nos dois temas) vai para o usuário ver no navegador antes da primeira história de negócio. Ajuste de cor depois disso é troca de valor no token, nunca na tela.

## Direção visual

- **Tire a identidade do assunto do produto, não de um painel genérico.** Pergunte onde e como o sistema é usado e que objetos e cores esse mundo já tem. No piloto, uma lanchonete: comanda de papel térmico, placa de preços, mostarda e ketchup, inox do balcão. Cada escolha de cor e de letra saiu daí.
- **Evite o visual de modelo pronto:** fundo creme com laranja, gradiente, sombra em tudo, grade de cartões iguais para conteúdos diferentes, texto cinza claro sobre branco.
- **Um ou dois elementos próprios** que se repetem (no piloto, a comanda serrilhada para tudo que é pedido ou fila). Use só onde o significado vale; em todo lugar, vira enfeite.

## Superfícies

Um produto costuma ter três tipos de tela. A mesma identidade, com pesos diferentes:

| Superfície | Quem usa | Prioridade | Regras próprias |
|---|---|---|---|
| Operação (caixa, balcão, cozinha, campo) | Quem atende, com pressa, em pé | Poucos toques, sem dúvida sobre o que foi tocado | Alvo de 56 px, texto a partir de 16 px, atalhos de teclado escritos no botão, nenhuma janela modal no fluxo principal, tela cheia |
| Retaguarda (cadastros, relatórios, configuração) | Dono e gerente, sentados | Cadastrar e conferir sem errar | Barra superior, menu lateral, listas com busca e paginação |
| Página pública (cardápio, vitrine, agendamento, recibo) | Cliente final, no celular, sem login | Entender e concluir rápido | Marca da empresa cliente, fotos, botão principal preso no rodapé, leve no 4G |

## Tokens

- **Um arquivo só** guarda cores, tipografia, espaço, forma e movimento. Nenhuma tela define cor, tamanho ou duração por conta própria.
- **Nome pelo papel, não pelo valor:** fundo, superfície, superfície elevada, texto, texto de apoio, linha, ação principal e o texto sobre ela, aviso, erro e o texto sobre ele, sucesso, informação e foco. Nomes do domínio ajudam a lembrar o papel (no piloto, `--balcao`, `--papel`, `--mostarda`, `--ketchup`).
- **Feche as escalas.** Com Tailwind, desligue a paleta, a escala de texto, os raios e as sombras padrão e declare só os do produto. Cor fora do papel deixa de existir. Cuidado: classe de tamanho que não está nos tokens não dá erro, só deixa o texto sem tamanho; confira a lista de classes usadas contra os tokens.
- **Cada cor tem um papel e só ele.** Um botão de ação principal por tela. Cor de erro só para erro, bloqueio e ação destrutiva. Estado nunca só por cor: todo selo tem a palavra escrita.
- **Exceções com motivo:** o QR Code é preto no branco nos dois temas, porque é assim que os leitores esperam.

## Tipografia

- Uma família, de preferência variável (peso e largura), empacotada no build e não carregada de serviço externo: funciona sem internet e entra no cache do aplicativo instalável.
- Escala fechada e nomeada pelo uso, cada tamanho com sua entrelinha: título de tela, título de seção, item (nome de produto, rótulo de botão), corpo, apoio. Uma variação estreita e pesada para títulos, preços e totais, nunca em texto corrido.
- Números com largura fixa (`font-variant-numeric: tabular-nums`) para alinhar em coluna.
- Texto corrido com até 70 caracteres por linha. Nada em caixa alta, nada de rótulo pequeno em cima de título.

## Espaço e forma

- Escala de espaço de 4 em 4 (4, 8, 12, 16, 24, 32, 48).
- Alvo de toque mínimo de 44 × 44 px; na operação, 56 px; teclado numérico com teclas de 64 px.
- Um raio só para botões, campos e selos. Separação por espaço, linha fina ou troca de fundo, não por sombra.

## Temas claro e escuro

- Dois temas completos e a opção "seguir o sistema". Os tokens têm o mesmo nome nos dois; muda só o valor.
- A escolha fica guardada por pessoa no aparelho e é aplicada por um script curto no `<head>`, antes da primeira pintura, para não piscar. A cor da barra do navegador (`theme-color`) acompanha o tema.
- Todo par de texto e fundo tem contraste de pelo menos 4,5:1 nos dois temas. Um teste lê os tokens de cada tema e confere. Borda de campo com 3:1 contra a superfície, para o campo aparecer sem foco.
- Tela lida de longe ou em ambiente ruim (cozinha, depósito, painel de senha) abre no escuro, com texto grande, mesmo que a pessoa use o claro no resto.

## Movimento

- Durações e curvas são tokens. Três durações bastam: toque (cerca de 120 ms), entrada de menus e avisos (200 ms), troca de tela (280 ms). Na operação, mais curtas.
- Só opacidade e transformação; nada linear; nada acima de 300 ms.
- A animação nunca segura a próxima ação: o toque responde na hora e o movimento vem depois.
- `prefers-reduced-motion: reduce` troca tudo por esmaecimento curto ou troca direta. Um teste confere.
- O movimento mostra o que mudou e de onde veio: item que entra na lista, total que troca, gaveta que abre do lado do botão, aviso que sobe e some.

## Molduras e navegação

- Toda tela logada nasce dentro de uma de duas molduras. Nenhuma tela monta a própria barra ou o próprio menu.
- **Retaguarda:** barra superior fixa (recolher menu, marca, empresa ativa com troca, conexão, tema, menu da pessoa) e menu lateral recolhível até os ícones, com o nome em dica. No celular, o menu vira gaveta que fecha com Esc, com toque fora ou ao escolher.
- **Operação:** tela cheia, uma faixa fixa de estado (empresa, aparelho, conexão, pendências a enviar, quem opera) e a mesma navegação em gaveta.
- Cabeçalho de página com caminho, título e, à direita, a ação principal. Grupos do menu e regras de visibilidade: `produto-profissional.md`.

## Estados de toda tela

| Estado | Como aparece |
|---|---|
| Carregando | O que já existe fica; só a parte que muda mostra esqueleto com a forma do conteúdo. Nunca tela em branco |
| Vazio | O que falta e o botão do próximo passo, se o perfil puder fazê-lo |
| Erro | O que aconteceu e como resolver, sem pedir desculpa e sem culpar |
| Sucesso | Mesmo verbo do botão: "Receber" resulta em "Recebido" |
| Sem internet | A faixa avisa; o que depende de conexão fica desativado com o motivo escrito |
| Sem dado ainda | "Ainda não disponível". Nunca número fixo de exemplo |

## Listas, formulários e retorno

- **Lista:** use `assets/ui/lista.tsx` com o Paginator do framework (receita em `assets/ui/README.md`). Busca com borda visível, filtros com rótulo, linhas separadas por linha fina (sem zebra), valores alinhados à direita, colunas ordenáveis com `aria-sort`, ações por linha com texto, paginação com "1–20 de 134".
- **Formulário:** rótulo acima do campo, uma coluna, erro embaixo do campo, foco no primeiro campo com erro, barra de salvar presa no rodapé quando o formulário passa da tela, confirmação ao sair com alteração não salva.
- **Retorno:** aviso curto no canto, que some sozinho (o de erro fica até ser dispensado). Ação destrutiva pede confirmação nomeando a ação, com o foco começando no botão seguro.

## Páginas públicas e marca do cliente

- Em sistema com várias empresas, cada uma sobe logo e capa. Aparecem no topo das telas dela e nas páginas públicas; sem imagem, o nome em letra de título ocupa o lugar.
- Foto de item com proporção fixa e `width`/`height` declarados, para a página não pular; carregamento sob demanda abaixo da dobra; lugar reservado quando não há foto. Redução e envio: `integracoes.md`.
- Mostre o que o cliente precisa antes de escolher: aberto ou fechado, prazo, formas de pagamento, taxa.
- Botão principal preso no rodapé, com o total. Área segura do celular respeitada no rodapé (`env(safe-area-inset-bottom)`) e `scroll-padding-bottom` para o conteúdo não ficar escondido atrás dele.
- Link compartilhado com prévia (Open Graph: título, descrição, imagem), porque é por mensagem que ele circula.

## Texto da interface

- Idioma do usuário, com acentuação correta. Moeda, data e hora no formato local, no fuso da empresa.
- Nomes que o usuário conhece ("Fechar caixa", "Mesa 4"), nunca termos internos ("tenant", "sincronizar eventos").
- Botão diz o que acontece: "Receber R$ 43,00", "Salvar produto". Frases curtas, sem ponto de exclamação.
- Ícone sozinho só em ação óbvia e nunca em ação crítica; botão só de ícone tem nome acessível.

## Acessibilidade mínima

- Contraste de 4,5:1, foco de teclado sempre visível, todo campo com rótulo, toda imagem informativa com texto alternativo.
- Fluxo principal da operação inteiro pelo teclado. Ao fechar gaveta ou diálogo, o foco volta ao botão que abriu.
- Nada depende só de cor, de animação ou de som.

## Como verificar

- Um teste de navegador abre cada tela nos dois temas e guarda a captura; telas novas entram nele.
- Testes automáticos de contraste e de movimento reduzido, lendo os tokens.
- Na entrega de fase, revise as telas novas contra este arquivo e contra `docs/design.md`.
