# Padrão de interface

Leitura obrigatória antes de qualquer código de tela, em qualquer projeto feito com esta skill. Vale junto com `docs/design.md` do projeto, que traz a identidade própria dele. Onde o `docs/design.md` do projeto for mais específico, ele prevalece.

## 1. Antes de começar

- Carregue as skills `frontend-design` e `web-design-guidelines` antes de qualquer código de tela. Se não existirem no projeto, instale (comandos em `SKILL.md`, "Regras extras de arquitetura").
- Use a `frontend-design` para definir e construir; use a `web-design-guidelines` para revisar cada tela ao final e registre o que ela apontou e o que foi corrigido.

## 2. Identidade

- A identidade sai do assunto do produto: materiais, objetos e vocabulário do lugar onde ele é usado. Nunca um visual genérico de painel administrativo.
- Evitar: fundo creme com laranja ou terracota, gradiente, cartões idênticos em grade para conteúdos diferentes, texto cinza claro sobre branco, texto sem acentuação.

## 3. Estrutura do aplicativo

- Barra superior fixa, igual em todas as telas logadas.
- Menu lateral recolhível, com grupos, e com o estado lembrado por usuário.
- Cabeçalho de página com título, caminho de navegação e a ação principal.
- Conteúdo usando a largura disponível; nada de coluna estreita centralizada com a tela sobrando.
- No celular, o menu vira gaveta.
- Sem link morto: item de funcionalidade ainda não construída não aparece.
- Menu filtrado pelo que o perfil pode acessar e pelos módulos ativos.
- Telas de uso intenso (caixa, operação, cozinha) usam modo de operação em tela cheia, com a mesma navegação acessível por uma gaveta.

## 4. Temas

- Tema claro e escuro completos, por tokens semânticos em um único arquivo. Nenhuma tela usa cor fixa.
- Opção de seguir o sistema, além de claro e escuro.
- Escolha guardada por usuário e aplicada antes de a página aparecer, sem piscar.
- Contraste mínimo de 4,5:1 nos dois temas, conferido por teste automático.

## 5. Acabamento

- Um único conjunto de ícones, de traço consistente, com rótulo nas ações principais.
- Painel inicial com indicadores reais; com a conta vazia, lista de primeiros passos com progresso.
- Todo aviso de vazio traz o botão do próximo passo, se o perfil tiver permissão.
- Listagens com busca, filtro, ordenação por coluna, paginação, ações por linha e estado vazio.
- Formulários em seções, erro junto ao campo, barra de salvar visível e aviso ao sair com alteração não salva.
- Avisos rápidos de sucesso e erro, confirmação antes de ação destrutiva e esqueleto de carregamento no lugar de tela em branco.
- Moeda, data e hora no formato local.
- Login com a identidade do sistema, páginas próprias de erro (403, 404, 500), título da aba por página e ícone do site.
- Estados de cursor, pressionado, foco e desativado em todo controle, com o desativado legível.

## 6. Movimento

Princípios:
- O movimento mostra o que mudou e de onde veio. Não é enfeite.
- Nunca bloqueia a ação seguinte.
- Só opacidade e transformação.
- Durações: 120 ms para resposta a toque; 180 a 240 ms para elementos que entram ou saem; no máximo 300 ms para troca de tela. Aceleração suave, nunca linear.
- Respeitar `prefers-reduced-motion`: tudo vira troca direta ou esmaecimento curto.
- Em telas de operação, movimento mais curto e discreto.
- Durações e curvas como tokens, no mesmo arquivo dos tokens de cor.

Onde aplicar:
- Navegação: menu lateral recolhendo e expandindo; grupos abrindo com seta girando; indicador do item ativo deslizando; gaveta deslizando com o fundo escurecendo; menus suspensos surgindo a partir do botão; conteúdo novo entrando com esmaecimento curto enquanto barra e menu ficam parados.
- Controles: resposta ao cursor e leve compressão ao pressionar; transição em borda e foco de campos; indicador deslizante em alternadores e abas; troca de tema com transição das cores.
- Retorno: avisos que entram, somem sozinhos e podem ser dispensados; diálogos e painéis com escala ou deslize curto e fundo escurecendo; esqueleto com brilho; linha nova com destaque que se apaga e linha removida que recolhe; indicadores do painel subindo até o valor uma única vez.
- Telas de operação: item que entra no pedido desliza e pisca; total muda com transição no número; item removido recolhe; confirmação visual clara ao concluir; mudança de conexão com um único pulso de cor.

## 7. Bibliotecas

- Permitidas quando ajudam a chegar em um resultado profissional.
- Tudo empacotado no build, sem CDN, e com versões fixadas.
- Componentes sem estilo próprio (acessíveis, "headless") em vez de kit visual pronto que imponha a própria aparência.
- Cada escolha registrada em `docs/decisoes.md` com a alternativa descartada.

## 8. Dados de exemplo

- Realistas: pessoas com nome de pessoa (não nome de cargo) e catálogo preenchido, para nenhuma tela ser avaliada vazia.
- Ampliados a cada fase com os dados novos daquela fase.
