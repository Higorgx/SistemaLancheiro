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
