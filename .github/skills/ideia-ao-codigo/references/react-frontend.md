# Frontend: Inertia + React + TypeScript + Vite + Tailwind CSS

O frontend é o que o próprio Laravel Rust propõe: páginas React dentro do projeto, entregues por Inertia e compiladas por Vite. Não há aplicação separada nem API intermediária: o handler devolve uma página com suas props.

O framework integra Inertia com React, Vue ou Svelte. Esta Skill usa **React**, o adaptador que o modelo inicial do framework traz configurado. Confirme em https://laravel.com/rust/docs/inertia o que o projeto criado já traz (TypeScript, Tailwind, ferramenta de verificação) e registre as versões em `docs/arquitetura.md`. Se Tailwind não vier configurado, a instalação é uma tarefa da fase 0.

## Onde as coisas ficam (a confirmar na documentação)

| Caminho | Conteúdo |
|---|---|
| `resources/js/pages/` | Uma página por tela; o nome corresponde ao que o handler retorna |
| `resources/js/app.tsx` | Entrada do Inertia: resolve as páginas e o layout padrão |
| `resources/views/` | Documento HTML principal |
| `resources/css/` | Estilos e tokens de design |

Organização sugerida dentro de `resources/js/`, se o framework não impuser outra:

```
resources/js/
  pages/        # uma pasta por área do sistema
  layouts/      # molduras (retaguarda, operação, página pública)
  components/   # componentes reutilizáveis
  types/        # tipos das props compartilhadas e das páginas
  *.ts          # lógica de tela sem JSX (formatos, fila local, impressão), um arquivo por assunto
```

## Como pensar com Inertia

- **A navegação é do backend.** As rotas são declaradas no Rust; as páginas usam `Link` e `router` do Inertia. Não instale React Router.
- **Os dados vêm como props.** A página recebe o que o handler enviou. Não crie uma camada de chamadas HTTP, nem React Query, nem cópia dos dados do servidor em store.
- **Formulários passam pelo Inertia** (`Form` ou `useForm`), que devolve os erros de validação do backend para a página. A validação que vale é a do backend; validação na tela é só resposta rápida ao usuário.
- **Estado global é raro.** Usuário logado, permissões, empresa ativa e mensagens de retorno chegam como props compartilhadas (`usePage().props`), tipadas num arquivo só (`types/inertia.d.ts`). Contexto do React ou biblioteca de estado só para estado de interface realmente global que não venha do servidor; registre o motivo em `docs/decisoes.md`.
- **Chamadas assíncronas fora do Inertia** (sugestões enquanto digita, CEP, mapa) são exceção e ficam num hook próprio, com cancelamento (`AbortController`) quando o valor muda.

Confirme na documentação do adaptador React do Inertia os nomes atuais de componentes e funções antes de usar.

## Convenções

- **Componentes de função com hooks.** Um estilo só no projeto; nada de classe.
- **TypeScript em modo estrito.** `any` precisa de comentário explicando por quê.
- **Props de página tipadas.** Tipos gerados a partir do Rust, se o framework oferecer; senão, escritos no mesmo commit do handler e cobertos por teste (ver `arquitetura.md`).
- **Componentes pequenos e com uma responsabilidade.** Páginas orquestram; componentes apresentam; hooks e módulos `.ts` guardam lógica reaproveitável.
- **Estado derivado se calcula, não se guarda.** O que sai das props ou de outro estado é calculado no render; `useEffect` só para sincronizar com algo de fora (rede, temporizador, armazenamento do navegador).
- **Sem regra de negócio na página.** Cálculo de preço, verificação de prazo, decisão de permissão: tudo no Rust. A página pode esconder um botão com base em uma permissão recebida, e o backend recusa a ação de qualquer forma.
- **Tailwind com tokens de design** (cores, espaçamentos, tipografia, movimento) num arquivo só, para que a identidade visual mude em um lugar. Componentes base (botão, campo, aviso, selo) num arquivo de UI, usados por todas as telas. Regras de tokens, temas, estados e acessibilidade: `design-de-interface.md` e `docs/design.md` do projeto.
- **Estados de interface tratados sempre:** carregando (durante visitas e envios), vazio, erro e sucesso.
- **Acessibilidade básica:** HTML semântico, rótulos em campos, navegação por teclado, contraste adequado. Requisitos adicionais vêm do PRD.
- **Responsivo a partir do celular**, salvo se o PRD disser que o uso é só em computador.
- **Carregamento sob demanda** das páginas (`import.meta.glob` sem `eager`), se a configuração do framework permitir.

## Dependências

Cada dependência nova responde, em `docs/decisoes.md`: que problema resolve, por que não dá para resolver com o que já existe, qual o custo em tamanho do pacote, e se é mantida. Evite bibliotecas de componentes pesadas quando o projeto usa uma fração delas; um pacote de ícones e o que o navegador já oferece cobrem a maior parte.

## Segredos

Tudo o que vai para o pacote do frontend ou para as props é público. Segredos ficam nas variáveis de ambiente do backend.

## Verificação e testes

Comandos do modelo do framework (confirme no `package.json` do projeto): `npm run check` (formatação, lint e tipos), `npm run check:fix` (correção automática), `npm run types:check` (só tipos), `npm run build` (compilação).

- **Toda história** termina com `npm run check` e `npm run build` sem erro, além dos testes Rust.
- **Formato das props e comportamento do servidor:** testes de integração do framework, que passam por rotas, middleware e handlers e conseguem verificar a página Inertia retornada.
- **Lógica de tela sem JSX** (formatos, cálculos de exibição, fila local): testes de unidade, se o projeto justificar; a decisão é do Gate 4.
- **Fluxos principais de cada perfil:** teste ponta a ponta em navegador (Playwright); serviço externo chamado pelo navegador é interceptado no teste, nunca chamado de verdade.

Cada história define quais desses níveis cobrem seus critérios de aceite.
