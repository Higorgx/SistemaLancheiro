# Guia de usabilidade

Regras de boa prática de UX/UI que o Lancheiro segue, e como cada uma é conferida. O teste automático fica em `e2e/usabilidade.spec.ts`; o resultado vai para `docs/relatorios/usabilidade.md`.

Este guia completa o `docs/design.md` (identidade, componentes e estados). Quando os dois falam da mesma coisa, vale o número mais exigente.

## Fontes

- Nielsen Norman Group, [10 heurísticas de usabilidade](https://www.nngroup.com/articles/ten-usability-heuristics/), e a escala de gravidade de 0 a 4.
- W3C, [WCAG 2.2](https://www.w3.org/WAI/standards-guidelines/wcag/new-in-22/), nível AA, com os critérios novos 2.4.11, 2.5.7, 2.5.8, 3.2.6, 3.3.7 e 3.3.8.
- Vercel, [Web Interface Guidelines](https://github.com/vercel-labs/web-interface-guidelines): foco, formulários, toque, tema escuro e textos.
- Baymard Institute, [formulários](https://baymard.com/blog/form-design) e [validação na linha](https://baymard.com/research-articles/inline-form-validation).
- Apple Human Interface Guidelines (alvo de 44 pt) e Material Design (alvo de 48 dp).
- axe-core (Deque), motor das regras automáticas de WCAG.

## Como testar

1. **Automático, em toda tela.** O Playwright abre cada tela em computador (1366 × 820) e celular (390 × 844), nos temas claro e escuro. Ele roda o axe e as conferências da tabela abaixo marcadas com "auto".
2. **Tarefas.** O Playwright faz as tarefas principais como a pessoa faria: entrar, vender no PDV, cadastrar produto, errar um formulário e pedir pelo cardápio público. Ele conta passos e confere o retorno de cada ação.
3. **Revisão das capturas.** Uma pessoa (ou o agente) olha as capturas de `docs/relatorios/telas/` com as 10 heurísticas. Ela anota o que a máquina não vê: hierarquia, excesso de informação e termos estranhos.

## Gravidade

| Nota | Significado | O que fazer |
|---|---|---|
| 4 | Catástrofe: impede a tarefa ou perde dado | Corrigir antes de entregar |
| 3 | Grave: atrapalha muito ou exclui quem usa leitor de tela | Corrigir nesta fase |
| 2 | Menor: atrasa ou confunde | Corrigir quando passar pela tela |
| 1 | Cosmético | Anotar |

## Regras

### Acessibilidade (WCAG 2.2 AA)

| Id | Regra | Como confere |
|---|---|---|
| U-01 | Nenhuma violação do axe nas tags `wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa` e `wcag22aa` | auto |
| U-02 | Contraste de texto de pelo menos 4,5:1, e 3:1 em texto grande e bordas de controle, nos dois temas | auto (axe) |
| U-03 | Todo campo tem rótulo; todo botão só de ícone tem nome acessível | auto (axe) |
| U-04 | Uma página tem um `h1`, títulos sem pular nível e `<title>` próprio | auto |
| U-05 | Foco de teclado visível em todo elemento que recebe foco | auto (amostra pelo Tab) |
| U-06 | O foco não fica escondido atrás de barra fixa (2.4.11) | auto (amostra pelo Tab) |
| U-07 | Alvo de toque de pelo menos 24 × 24 px (2.5.8); no celular, 44 × 44 px (design.md, seção 4) | auto |
| U-08 | Zoom liberado: sem `user-scalable=no` nem `maximum-scale=1` | auto |
| U-09 | Nada depende só de cor; arrastar sempre tem outra forma (2.5.7) | revisão |
| U-10 | Entrar não exige teste de memória; colar senha e código funciona (3.3.8) | auto |
| U-11 | Respeita `prefers-reduced-motion` | auto |

### Layout e desempenho

| Id | Regra | Como confere |
|---|---|---|
| U-20 | Nada passa da borda direita; sem rolagem lateral da página | auto |
| U-21 | No celular, campo com letra de pelo menos 16 px (o iPhone não dá zoom sozinho) | auto |
| U-22 | Tela pronta (sem indicador de carregamento) em até 2,5 s no servidor de teste | auto |
| U-23 | Mudança de layout acumulada (CLS) abaixo de 0,1 | auto |
| U-24 | Nenhum erro no console nem requisição com falha | auto |
| U-25 | Imagem com `width` e `height` (evita salto de layout) | auto |

### Formulários

| Id | Regra | Como confere |
|---|---|---|
| U-30 | Rótulo acima do campo e visível enquanto digita; placeholder não substitui rótulo | auto (campo sem rótulo visível) |
| U-31 | Tipo certo de campo: `email`, `tel`, `inputmode="numeric"` ou `decimal` para CEP, CPF, telefone e valor | auto |
| U-32 | `autocomplete` nos campos de nome, e-mail, telefone, endereço e senha | auto |
| U-33 | Enviar vazio mostra erro embaixo do campo, e o foco vai para o primeiro erro | tarefa |
| U-34 | O erro diz o que fazer; o que a pessoa já digitou continua no campo | tarefa |
| U-35 | Campo obrigatório ou opcional está marcado | revisão |
| U-36 | O botão de enviar fica ativo até o envio começar, e mostra que está enviando | revisão |
| U-37 | Sair com alteração não salva pede confirmação | tarefa |

### Retorno e controle (heurísticas 1, 3, 5 e 9)

| Id | Regra | Como confere |
|---|---|---|
| U-40 | Toda ação salva confirma com o mesmo verbo do botão ("Salvar produto", "Produto salvo") | tarefa |
| U-41 | Ação destrutiva pede confirmação, e o foco começa no botão seguro | tarefa |
| U-42 | Lista vazia diz o que falta e oferece o próximo passo | revisão |
| U-43 | Estado do sistema visível: loja aberta ou fechada, conexão, caixa aberto | revisão |
| U-44 | Diálogo fecha com Esc e devolve o foco a quem o abriu | tarefa |

### Linguagem e consistência (heurísticas 2, 4 e 6)

| Id | Regra | Como confere |
|---|---|---|
| U-50 | Português do Brasil com acento; sem termo interno (tenant, payload, sync, id) | auto (lista de termos) + revisão |
| U-51 | Moeda `R$ 1.234,50`, data `07/12/2026` e hora `14:05` | auto (padrões errados) |
| U-52 | Reticências com `…` em "Carregando…", "Salvando…" | auto |
| U-53 | Botão diz o que acontece: nunca "OK", "Enviar" ou "Clique aqui" sozinhos | auto |
| U-54 | No máximo um botão principal (mostarda) por tela | auto |
| U-55 | Menu igual em todas as telas da retaguarda; a tela atual marcada | auto |

### Eficiência (heurística 7)

| Id | Regra | Como confere |
|---|---|---|
| U-60 | Vender um item no PDV em até 3 toques depois de o caixa estar aberto | tarefa |
| U-61 | PDV inteiro por teclado, com atalho escrito no botão | tarefa |
| U-62 | Cliente faz pedido no cardápio público sem criar conta | tarefa |
| U-63 | Link funciona como link: abre em outra aba com Ctrl+clique | revisão |
