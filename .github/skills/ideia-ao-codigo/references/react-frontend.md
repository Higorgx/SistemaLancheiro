# Frontend: Inertia + React + TypeScript + Vite + Tailwind CSS

O frontend é o que o projeto Laravel Rust traz por padrão: páginas React dentro do projeto, entregues por Inertia e compiladas por Vite, com TypeScript e Tailwind CSS já configurados. Não há aplicação separada nem API intermediária: o handler devolve uma página com suas props.

Segundo a verificação fornecida pelo autor da Skill, nada precisa ser adaptado: é o que `laravel new` cria. Confirme em https://laravel.com/rust/docs/inertia e no próprio projeto recém-criado (`package.json`, `vite.config.ts`, ponto de entrada em `resources/js/`), e registre as versões em `docs/arquitetura.md`. **Siga o que o projeto gerado mostrar**: onde este arquivo e o projeto divergirem, o projeto vence.

## Onde as coisas ficam (a confirmar no projeto gerado)

| Caminho | Conteúdo |
|---|---|
| `resources/js/pages/` | Uma página por tela; o nome corresponde ao que o handler retorna |
| `resources/js/` | Componentes, hooks, layouts, tipos |
| `resources/views/` | Documento HTML principal |
| `resources/css/` | Estilos |

Organização sugerida dentro de `resources/js/`, se o projeto gerado não impuser outra:

```
resources/js/
  pages/        # uma pasta por área do sistema
  layouts/      # estruturas comuns de página
  components/   # componentes reutilizáveis
  hooks/        # lógica reutilizável de tela
  types/        # tipos das props, um arquivo por área, espelhando as structs Rust
```

## Como pensar com Inertia

- **A navegação é do backend.** As rotas são declaradas no Rust; as páginas usam os links e visitas do Inertia. Não instale biblioteca de rotas no frontend.
- **Os dados vêm como props.** A página recebe o que o handler enviou. Não crie uma camada de chamadas HTTP, biblioteca de busca de dados nem cópias dos dados do servidor em estado global.
- **Formulários passam pelo Inertia**, que devolve os erros de validação do backend para a página. A validação que vale é a do backend; validação na tela é só para resposta rápida ao usuário.
- **Estado global é raro.** Usuário logado, permissões e mensagens de retorno chegam como dados compartilhados do Inertia. Estado de interface fica em `useState` no componente ou em contexto quando compartilhado por uma árvore; biblioteca de estado global só com motivo registrado em `docs/decisoes.md`.
- **Chamadas assíncronas fora do Inertia** (buscar sugestões enquanto digita, por exemplo) são exceção e ficam em hooks.

Confirme na documentação do adaptador React do Inertia os nomes atuais de componentes e hooks antes de usar.

## Convenções

- **Componentes de função com hooks**, em arquivos `.tsx`. Sem componentes de classe.
- **TypeScript em modo estrito.** `any` precisa de comentário explicando por quê.
- **Props de página tipadas.** O framework não gera tipos TypeScript a partir do Rust, segundo a verificação disponível. O tipo de cada página é escrito à mão em `resources/js/types/`, no mesmo commit do handler, com os mesmos nomes de campo da struct Rust, e coberto por teste (ver `arquitetura.md`).
- **Componentes pequenos e com uma responsabilidade.** Páginas orquestram; componentes apresentam; hooks guardam lógica reaproveitável.
- **Sem regra de negócio na página.** Cálculo de preço, verificação de prazo, decisão de permissão: tudo no Rust. A página pode esconder um botão com base em uma permissão recebida, e o backend recusa a ação de qualquer forma.
- **Efeitos com parcimônia.** `useEffect` é para sincronizar com algo externo ao React. Valor que pode ser calculado a partir de props e estado é calculado na renderização.
- **Listas com `key` estável** (identificador do registro, nunca o índice).
- **Tailwind com tokens de design** (cores, espaçamentos, tipografia) definidos na configuração do projeto, para que a identidade visual mude em um lugar.
- **Estados de interface tratados sempre:** carregando (durante visitas e envios), vazio, erro e sucesso.
- **Acessibilidade básica:** HTML semântico, rótulos em campos, navegação por teclado, contraste adequado. Requisitos adicionais vêm do PRD.
- **Responsivo a partir do celular**, salvo se o PRD disser que o uso é só em computador.

## Dependências

Cada dependência nova responde, em `docs/decisoes.md`: que problema resolve, por que não dá para resolver com o que já existe, qual o custo em tamanho do pacote, e se é mantida. Evite bibliotecas de componentes pesadas quando o projeto usa uma fração delas.

## Segredos

Tudo o que vai para o pacote do frontend ou para as props é público. Segredos ficam nas variáveis de ambiente do backend.

## Verificação e testes

Comandos citados no resumo da documentação (confirme no `package.json` do projeto): `npm run check` (verificação), `npm run check:fix` (correção automática), `npm run build` (compilação).

- **Toda história** termina com `npm run check` e `npm run build` sem erro, além dos testes Rust.
- **Formato das props e comportamento do servidor:** testes de integração do framework, que passam por rotas, middleware e handlers e conseguem verificar a página Inertia retornada.
- **Lógica de hooks e componentes com comportamento:** testes de unidade e de componente, se o projeto justificar; ferramenta e escopo são decisão do Gate 4.
- **Fluxos principais de cada perfil:** teste ponta a ponta em navegador; a ferramenta é decisão do Gate 4.

Cada história define quais desses níveis cobrem seus critérios de aceite.

## Templates nativos

O framework também renderiza HTML no servidor com templates no estilo Jinja (`resources/views/`). Use-os para o que não precisa de interatividade e não é tela do sistema: e-mails, páginas de erro, páginas públicas estáticas. Telas do produto são páginas React, para que o projeto tenha um jeito só de fazer tela.
