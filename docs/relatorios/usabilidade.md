# Teste de usabilidade — 10/12/2026

Regras em `docs/guia-de-usabilidade.md`. Teste em `e2e/usabilidade.spec.ts`.

## Como rodar

```bash
npx playwright test e2e/usabilidade.spec.ts
```

Cada achado vira uma linha em `target/usabilidade.jsonl`. As capturas de prova das tarefas vão para `target/usabilidade/`. O teste só falha quando uma tela não abre.

## Cobertura

- 34 telas: 3 públicas, 28 da retaguarda, PDV, cozinha e cardápio público.
- Cada tela em 4 variantes: computador (1366 × 820) e celular (390 × 844), nos temas claro e escuro. A barra superior também foi conferida em 360 px.
- 6 tarefas: entrar errando a senha, cadastrar produto vazio e depois certo, excluir categoria, fechar a gaveta do celular, vender no PDV e pedir pelo cardápio público.
- Ficou de fora: o painel da plataforma (`/plataforma`), porque o banco de teste não tem administrador da plataforma.

## Resultado em uma linha

O axe não achou nenhuma violação de WCAG 2.2 AA, nem de contraste, nos dois temas. Os achados reais eram de alvo de toque, rolagem lateral no celular, foco perdido ao fechar confirmação e botão principal repetido. Corrigi esses achados nesta rodada.

## Corrigido nesta rodada

| Regra | Achado | Correção |
|---|---|---|
| U-20 | Em todas as telas da retaguarda, em celular de 360 px, a página rolava de lado (388 px). Em 390 px, o botão Menu encolhia para 20 px | Barra superior mais compacta no celular: espaços menores, sem a seta do menu da pessoa, botão Menu sem encolher |
| U-20 | `/entrega` no celular rolava de lado (413 px): o rótulo `sr-only` da coluna "Remover" escapava da tabela rolável | `relative` no contêiner da tabela |
| U-44 | Ao fechar uma confirmação (Esc ou "Manter"), o foco caía no corpo da página; quem usa teclado perdia o lugar | `useFocoDeVolta` em `retorno.tsx`, usado na Confirmação e no descarte de impressão |
| U-54 | Dois botões principais (mostarda) em `/configuracoes` ("Salvar configurações" e "Salvar horário") e em `/entrega` ("Salvar entrega" e "Salvar alterações") | O botão da segunda seção virou secundário |
| U-07 | Alvos de 17 a 29 px de altura no celular: logo, "Incluir horário de…", "Esqueci minha senha", "Voltar para o login", "Abrir configurações", "Ir para Fornecedores", links de exportação dos relatórios | `min-h-11` (44 px) |

## Ainda aberto

| Nota | Regra | Tela | Achado | Próximo passo |
|---|---|---|---|---|
| 2 | U-23 | `/pdv` no celular | CLS de 0,41 (o limite é 0,1). O pedido em aberto desce quando a lista de produtos carrega. Acontece antes do primeiro toque | Reservar a altura da lista de produtos enquanto carrega |
| 2 | heurística 7 | `/produtos` no celular | O formulário "Novo produto" fica no fim da página, depois de toda a lista. O design pede a ação principal no cabeçalho | Botão "Novo produto" no topo, que leva ao formulário |
| 1 | U-07 | `/impressoras` no celular | Campo desativado do cupom fiscal com 24 px de altura | Usar a altura padrão do campo |
| 1 | U-32 | `/configuracoes`, `/lojas/nova`, `/entrega`, `/mesas`, `/pix` | Campos sem `autocomplete`. Em Número e Bairro, o navegador poderia preencher. Nos dados de outra pessoa (entregador, recebedor do Pix) e em "Nova mesa", o certo é `autocomplete="off"` | Ajustar quando mexer nessas telas |
| 1 | U-51 | cardápio público | O preço aparece sem "R$" ("39,00"). O design pede "R$" sempre | Decidir se o estilo de cardápio impresso é a exceção |
| 1 | heurística 5 | `/pdv` | "Cancelar pedido" fica colado nos botões de pagamento | Afastar ou mover para junto do pedido |

## Fora do escopo do produto

- **U-24**: `/cozinha` e `/mesas` recebem 403 em `/broadcasting/auth` só nos servidores do teste, que usam `BROADCAST_CONNECTION=log`. No servidor de desenvolvimento, a mesma rota responde 200.
- **Mapa (Leaflet)**: os botões de zoom (30 px), o crédito e as imagens dos mapas são do OpenStreetMap. O teste ignora esses elementos.
- **Campos da tabela de faixas em `/entrega`**: o rótulo é o cabeçalho da coluna, que fica visível. O padrão está correto para tabela.
- **"abrir no aplicativo" em `/seguranca`**: é um link dentro de uma frase, exceção prevista no critério 2.5.8.

## Tarefas

| Tarefa | Resultado |
|---|---|
| Entrar com a senha errada | "E-mail ou senha incorretos." embaixo do campo. O e-mail continua preenchido, a senha é limpa e recebe o foco. Colar na senha funciona |
| Criar produto vazio | 2 campos marcados com erro, foco no primeiro ("Nome") |
| Criar produto certo | Aviso "Produto Pastel de queijo criado.", com o mesmo verbo do botão |
| Excluir categoria | Pede confirmação, com o foco em "Manter categoria". Esc fecha. Agora o foco volta para "Excluir" |
| Gaveta do celular | Esc fecha e devolve o foco ao botão Menu |
| Vender no PDV | 3 toques: produto, F9, F9. 4 botões mostram o atalho de teclado |
| Cardápio público | 2 toques até o resumo do pedido. Confirma sem entrar na conta (D-124) |

## Revisão das capturas (heurísticas)

- **Estado do sistema (1):** a barra mostra a conexão, se a loja está aberta e o operador. O PDV avisa "Abra o caixa deste aparelho para receber" no lugar do botão desativado.
- **Mundo real (2):** termos do balcão ("Sangria", "Comanda", "Balcão, Entrega, Retirada"). Nenhum termo técnico apareceu na varredura de texto (U-50).
- **Controle (3) e prevenção de erro (5):** as ações destrutivas pedem confirmação com o foco no botão seguro. Exceção: "Cancelar pedido" fica perto do pagamento (tabela acima).
- **Reconhecimento (6):** os primeiros passos no Painel guiam a loja nova. O menu marca a tela atual.
- **Minimalismo (8):** as telas têm uma coluna de leitura e um botão principal por tela, depois das correções.

## Revisão de sentido (o que não faz sentido para o dono)

Leitura das capturas e do código, tela a tela, depois do teste automático. A nota vai de 1 a 4, como na tabela de gravidade.

### Nota 3

- **Cozinha e Entregas não conversam.** O "Pronto" da cozinha grava `pronta_em`, e Entregas tem o próprio "Começar preparo / Em preparo". O pedido pronto continua "Recebido" em Entregas.
- **Compra "Pago agora" não sai do Fluxo de caixa.** Só a compra a prazo vira conta. A paga na hora não vira saída, e o saldo aparece maior do que o dinheiro que sobrou.
- **O selo "Aberta" da barra não diz o quê.** Na tela Caixa, aparece "Aberta" ao lado de um caixa fechado. No Cardápio digital, aparece "Aberto agora" com o cardápio fora do ar.
- **Convidar pessoa começa com o perfil "Proprietário".** Um convite sem atenção dá acesso total.
- **Impressoras fala de técnico.** A tela cita "agente", "/dev/usb/lp0", "COM3" e "LANCHEIRO_SEGREDO_LOCAL". O pareamento, que é o primeiro passo, vem depois do formulário.

### Nota 2

- **PDV:** as formas de pagamento aparecem duas vezes: nas abas do pagamento e no rodapé. A faixa "Teste grátis" e "Escolher plano" aparece dentro do PDV. No celular, a barra da operação ocupa três linhas.
- **WhatsApp:** o texto de "API oficial" diz "cria o pedido sozinha", mas desde a D-127 a API responde com o link. "Pedidos pendentes" já não recebe nada. A conexão por QR Code aparece mesmo com o modo "Desligado".
- **Dois interruptores para a mesma coisa:** o módulo Entrega está ligado e a tela Entrega diz "Não faço entrega". O módulo Cardápio digital está ligado e o cardápio está fora do ar.
- **Módulos sem explicação:** "Pedido por link" se chama "Link de pagamento" no painel da plataforma.
- **Perfis:** com o módulo desligado, o formulário inteiro aparece ativo e só o botão fica travado. Não dá para ver o que cada perfil padrão pode fazer.
- **Entrega:** marcar "Por bairro" ou "Por distância" só mostra a tabela depois de salvar. Há duas tabelas de faixa de distância, uma para a taxa e outra para o tempo. O texto chama de "medido" o tempo que o dono digitou.
- **Configurações:** a página tem seis formulários com seis botões. "Modelo da loja", no fim, desfaz os módulos do topo. O placeholder "(11) 98765-4321" parece telefone já cadastrado (também em Clientes).
- **"Marcar retirado"** existe no Caixa e em Entregas.
- **Entregas:** a lista vem do mais novo ao mais antigo, e cada cartão tem um botão mostarda.
- **Menu:** "Entrega" e "Entregas" diferem por uma letra. "Painel" e "Painel de senha" também se confundem.
- **Fluxo de caixa:** despesa lançada não pode ser corrigida nem excluída.
- **Inventário:** "Começar inventário" funciona com zero insumos e cria um inventário vazio, sem saída.
- **Insumos:** o cadastro não pede a quantidade que existe hoje.
- **Categorias:** só na confirmação o dono descobre que a categoria com produtos não pode ser excluída.
- **Compras:** os pré-requisitos (fornecedor, depois insumo) aparecem um de cada vez. Não existe compra avulsa.
- **Impressões:** documento "Na fila" não tem ação nem motivo.
- **Cardápio digital:** o QR Code não tem "Imprimir" nem "Baixar", e o link mostra o identificador inteiro.
- **Documentos impressos:** a tela diz "Chega na Fase 13", jargão do projeto.
- **Relatório de vendas:** a opção "O Gerente também vê CMV e margem" fica no meio do relatório.

### Corrigido depois da revisão

- Convite sem perfil escolhido: a pessoa escolhe; antes vinha "Proprietário".
- WhatsApp: o texto de "API oficial" segue a D-127. "Pedidos pendentes" só aparece quando há pendente. Os textos da resposta automática aceitam `{loja}`, `{cliente}` e `{quando}`, com botões que põem cada um no texto, e o exemplo começa com "Exemplo:".
- Cardápio digital: o QR do balcão mostra o link, como o QR do delivery.
- Perfis: com o módulo desligado, o formulário some; fica só o aviso com "Abrir configurações".
- Entregas: as em andamento vêm da mais antiga para a mais nova.
- Inventário: sem insumos, a tela pede para cadastrar os insumos no lugar de "Começar inventário".
- PDV e cozinha: a faixa do teste grátis não aparece; atraso e restrição continuam.
- Telefone: o exemplo virou "DDD e número".
- Documentos impressos: "Chega junto com a nota fiscal (NFC-e)", sem "Fase 13".
- Trilha sem "/" no fim; textos da Cozinha e de Mesas vazias.

### Nota 1

- **Produto:** a trilha termina com "/" sobrando ("Produtos / X-Salada /").
- **Cozinha:** a tela vazia diz que só chegam pedidos do PDV, mas chegam também os do cardápio e das mesas.
- **Mesas:** a tela vazia não explica como o garçom entra.
