# Produto com cara de profissional

O usuário raramente pede estas coisas na entrevista, mas percebe na hora quando faltam. No projeto de origem desta seção, todas apareceram como pedido avulso depois que o sistema já funcionava, e cada uma custou retrabalho que um item no plano teria evitado.

Use esta lista em três momentos: na arquitetura (Gate 4), no plano (Gate 5) e na entrega de cada fase. O item que não se aplica fica registrado como "Não se aplica" em `docs/arquitetura.md`, com o motivo.

## Identidade visual desde a fase 0

- **Sistema de design antes da primeira tela.** Tokens de cor, tipografia, escala de texto, espaçamento e tema claro e escuro definidos em `docs/design.md` na arquitetura e implementados na fase 0, com uma direção visual ligada ao assunto do produto. Uma tela feita sem tokens vira dez telas para refazer. Como fazer: `design-de-interface.md`.
- **Marca do cliente.** Em sistema com várias empresas, cada empresa sobe logo e capa, que aparecem nas telas dela e nas páginas públicas (cardápio, vitrine, recibo).
- **Imagens.** Upload com redução no próprio aparelho antes de enviar, disco público separado, troca que apaga o arquivo antigo, e lugar reservado quando não há imagem (detalhes em `integracoes.md`).
- **Tela de entrada com identidade.** É a primeira coisa que o cliente vê.

## Navegação

- **Arquitetura de informação no mapa de rotas.** Até sete grupos, cada um com nome que o usuário reconhece, em ordem de uso.
- **Grupos aninhados e recolhidos.** Só o grupo da tela atual abre sozinho, e o aberto e o fechado ficam lembrados no aparelho. Menu com trinta itens abertos confunde.
- **Só o que a pessoa pode abrir.** Item some quando o perfil não tem permissão ou o módulo está desligado. O servidor recusa de qualquer forma.

## Telas de lista e de detalhe

- **Busca, filtro de período e paginação desde a primeira versão.** "As 50 mais recentes" esconde o registro de ontem, e o usuário só descobre no dia cheio.
- **Ligações entre telas.** Toda entidade citada vira link (cliente na venda, venda no cliente, conversa no cliente). Cada tela oferece o próximo passo provável.
- **Estados completos.** Vazio com convite para agir, carregando, erro com o que fazer, sucesso com o mesmo verbo do botão.

## Nada fixo na tela

- Indicador, painel e contador leem dado real. Enquanto não houver dado, a tela diz "ainda não disponível". Número fixo de mentira não pode chegar ao usuário: quando chega, vira relato de defeito ("abri o caixa e o painel diz fechado").
- Atalho deliberado que deixa um valor fixo leva comentário no código e entra em `docs/status.md` como pendência visível.

## Relatórios e leitura do negócio

- **O dono quer saber o que fazer, não só quanto vendeu.** Planeje no PRD uma área de relatórios com tendências: o que cresce e o que cai, horário e dia de pico, comparação com o período anterior, clientes que pararam de comprar, mudança na forma de pagamento.
- **Frases geradas por regra.** Cada achado vira uma frase curta com o número e a ação sugerida ("Sexta rende o dobro da terça: reforce a equipe"). Regras simples sobre consultas agregadas bastam; não precisa de serviço de IA.
- **Guarde o horário de cada etapa.** Criado, pronto, entregue, pago. Sem o horário gravado na hora, a métrica não existe depois.

## Dados de demonstração

- Um comando de console gera meses de dados realistas, com sazonalidade por dia e hora, tendência e clientes recorrentes. Isso permite testar relatórios e mostrar o sistema sem dado real.
- Os dados levam uma marca (um campo ou um valor reservado), e o mesmo comando apaga só eles.
- O comando recusa rodar em produção.

## Rotas públicas

Para cada rota sem login (link público, QR Code, webhook, formulário aberto), registre em `docs/rotas-e-paginas.md` quem pode chamar, o que ela cria ou altera e o limite.

- **QR Code e link não abrem estado sozinhos.** Exemplo: o pedido pelo QR da mesa só entra com a mesa aberta pela casa e para quando a conta fecha. Sem isso, quem fotografou o código pede de casa.
- **Webhook confere assinatura** e ignora repetição.
- **Limite de tentativas** em toda rota pública que cria registro ou envia mensagem.

## Administração da plataforma

Em sistema vendido para várias empresas, o administrador da plataforma existe desde a primeira versão. Ele vê as empresas, sem ver os dados delas, e é criado por comando de console, nunca por tela pública.

## Ambiente de desenvolvimento

- **Um comando sobe tudo:** servidor, fila, agendador, websocket, compilação do frontend e serviços auxiliares, cada um reiniciando sozinho quando o código muda. Processo de segundo plano que morre em silêncio parece defeito do produto ("mandei mensagem e não respondeu").
- **Testes isolados do ambiente de desenvolvimento.** A suíte não herda variáveis do `.env` de desenvolvimento, e os testes de navegador não dependem de serviço real ligado.

## Polimento e concorrentes

- **Fase de polimento no plano.** Antes de declarar uma versão pronta, use o sistema como cada perfil, num dia cheio simulado. Liste os atritos em `docs/relatorios/ideias-e-polimento.md` e transforme os principais em histórias.
- **Pesquisa de concorrentes na descoberta.** Funcionalidades que eles têm, reclamações mais comuns dos clientes deles e o que não copiar. Muitas vezes revela uma falha de segurança ou uma regra esquecida.
- **Integrações pagas.** Pesquise opções com ambiente de teste gratuito. Enquanto a conta não existe, a integração fica atrás de um adaptador com provedor falso, e a fase espera. Opções e armadilhas das mais comuns: `integracoes.md`.

## Mais de um agente no mesmo repositório

- Divida por arquivos e telas, não por camadas. Cada agente anuncia os arquivos que vai tocar.
- Reserve faixas de numeração: histórias (por exemplo, H104 em diante para um e H120 em diante para o outro) e migrations.
- Avise antes de rodar a suíte completa e não edite código enquanto a do outro roda.
- Achado no código do outro vai como mensagem para o dono do arquivo, com o teste que provaria a correção.
- Prefira um `git worktree` por agente. No mesmo diretório, faça commit só dos arquivos da própria história, listados um a um: no piloto, um commit com seleção parcial saiu sem as rotas da história.
- A faixa reservada vale também para decisões (`D-xx`) e para a numeração das migrations. No piloto, a faixa de migrations foi descumprida e as decisões ficaram com buraco na numeração.
