# Definição de arquitetura

Começa depois do PRD aprovado. Produz `docs/arquitetura.md`, o mapa `docs/rotas-e-paginas.md`, a matriz `docs/laravel-rust-capacidades.md` e o sistema de design `docs/design.md`.

## O que está fixado e o que se decide aqui

| Fixado pela Skill | Decidido por projeto, com o usuário |
|---|---|
| Laravel Rust full-stack: backend e frontend no mesmo projeto | Banco de dados |
| Frontend pelo caminho padrão do framework: Inertia com React, TypeScript, Vite | Hospedagem, deploy e custos |
| Tailwind CSS para estilos | Bibliotecas adicionais, uma a uma |
| Adaptador com provedor falso para todo serviço externo | Provedor de cada integração (`integracoes.md`) |
| Um repositório Git, com `docs/` dentro dele | Se haverá também uma API JSON para consumidores externos |

Um projeto único é o desenho que o framework propõe. Seguir o caminho padrão de um framework em beta reduz o risco: é o caminho mais testado e mais documentado.

## Ordem de trabalho

1. Faça a verificação de `laravel-rust.md` e monte a matriz de capacidades. O framework está em beta: registre o risco e leve ao usuário.
2. Cruze requisitos com capacidades; resolva conflitos com o usuário.
3. Modele o domínio: entidades, relacionamentos, regras que cada uma guarda.
4. Escolha o banco.
5. Defina autenticação e autorização.
6. Escreva o mapa de rotas e páginas.
7. Escolha o provedor de cada integração, com o caminho de teste sem custo e quem abre a conta (`integracoes.md`).
8. Escreva `docs/design.md` com o usuário: perguntas sobre uso, marca e gosto, duas ou três direções em texto, a escolhida vira tokens, molduras e telas principais em desenho de texto (`design-de-interface.md`, "Como escrever o `docs/design.md` com o usuário"). Não há modelo pronto.
9. Defina estrutura, ambientes, pipeline e deploy.
10. Liste riscos técnicos e como cada um será reduzido.
11. Peça o Gate 4.

## Separação dentro do projeto

Um repositório não significa tudo misturado. A separação que importa é de responsabilidades:

| Camada | Onde fica | O que faz | O que não faz |
|---|---|---|---|
| Página (React) | `resources/js/pages/` | Apresenta os dados recebidos; coleta entrada; estado de interface | Regra de negócio; decisão de permissão |
| Componentes e hooks | `resources/js/` | Interface e lógica de tela reutilizáveis | Acesso a dados fora do que a página recebeu |
| Handler | `src/http/handlers/` | Valida entrada, autoriza, chama o serviço, monta as props da página | Regra de negócio extensa; consulta complexa |
| Domínio | `src/<dominio>.rs` (por exemplo `caixa.rs`) | Regra de negócio, testável sem HTTP | Conhecer páginas ou formato de resposta |
| Model | `src/models/` | Entidade, relacionamentos, persistência | Regra que envolve várias entidades |

Os caminhos vêm do resumo da documentação; confirme-os (ver `laravel-rust.md`).

Regra de negócio fica no Rust. Se uma regra aparece só no React, ela não existe: qualquer requisição feita fora da tela a ignora.

## Mapa de rotas e páginas

No lugar de um contrato de API entre dois sistemas, o que liga o backend ao frontend são as **props** que cada handler entrega a cada página. Esse é o ponto em que um lado quebra o outro sem aviso, então é documentado e testado.

Mantenha `docs/rotas-e-paginas.md` (modelo em `assets/templates/rotas-e-paginas.md`) com, para cada rota: método e caminho, handler, página React, props (nome, tipo, origem), perfis autorizados e requisitos atendidos.

- **Tipos das props:** verifique na documentação se o framework gera tipos TypeScript a partir das structs Rust. Se gerar, use e não escreva tipos à mão. Se não gerar, o tipo TypeScript de cada página é escrito no mesmo commit que o handler, e um teste de integração confirma o formato das props (o resumo da documentação indica que os testes do framework verificam páginas Inertia).
- **Mudança de props** é feita nos dois lados na mesma história. Como o projeto é um só, não existe versão de contrato nem período de transição.
- **Convenções definidas uma vez:** formato de datas e fuso, valores monetários, paginação, mensagens de erro e de validação, mensagens de retorno após uma ação, dados compartilhados com todas as páginas (usuário logado, permissões).
- **Menu:** a arquitetura de informação (grupos, ordem, o que cada perfil vê) é definida aqui, com até sete grupos recolhíveis.
- **Rotas públicas:** cada rota sem login registra quem pode chamar, o que cria ou altera e o limite (ver `produto-profissional.md`).
- **Só o necessário nas props.** Tudo o que vai para a página chega ao navegador. Não envie o model inteiro; envie os campos que a tela usa.

### API JSON, se houver

Só crie rotas de API (`api.rs`) quando houver um consumidor que não seja o próprio frontend: aplicativo móvel, integração de terceiros, webhook. Nesse caso, documente essas rotas em OpenAPI, com versão, autenticação própria e testes, porque aí existe um contrato com alguém de fora. Sem esse consumidor, não crie API "para o futuro".

## Banco de dados

Escolha pela necessidade. Avalie e registre a resposta a cada item:

| Critério | Pergunta |
|---|---|
| Compatibilidade | A matriz de capacidades confirma, na documentação, o suporte do Laravel Rust a este banco? |
| Consistência | Há operações que precisam de transação (dinheiro, estoque, reserva de horário)? |
| Integridade | As regras de negócio dependem de chaves estrangeiras e restrições? |
| Desempenho | Qual o volume esperado e os padrões de consulta mais pesados? |
| Operação | Quem vai manter? Há serviço gerenciado dentro do orçamento? |
| Custo | Quanto custa no lançamento e no volume de um ano? |

Para a maioria dos sistemas de negócio com dados relacionais, PostgreSQL costuma atender, se a matriz confirmar o suporte. Isso é ponto de partida, não decisão: registre o motivo real da escolha. Não acrescente cache, busca ou banco secundário sem um requisito não funcional medido que os justifique.

## Autenticação e autorização

Com frontend e backend no mesmo projeto, use o mecanismo padrão das rotas web do framework (segundo o resumo: sessão, cookies e proteção CSRF). Confirme na página de autenticação da documentação e registre:

- como o login, o encerramento de sessão e a expiração funcionam;
- como a proteção CSRF se aplica às requisições feitas pelo Inertia;
- como o usuário logado e suas permissões chegam às páginas;
- como a matriz de permissões de `requisitos.md` é aplicada (middleware, políticas ou o que a documentação oferecer).

A autorização é sempre aplicada no backend. Esconder um botão na página é conveniência de interface.

## Proporcionalidade

Antes de adotar um padrão arquitetural, responda: que requisito confirmado isto atende, e o que acontece se não for adotado agora? Se a resposta for "pode ser útil no futuro", não adote. Comece pela estrutura que o Laravel Rust propõe e acrescente camadas quando um problema concreto as pedir. Os princípios estão em `engenharia.md`.

## Conteúdo de `docs/arquitetura.md`

Use `assets/templates/arquitetura.md`. Seções: visão geral; decisões `[D]` com motivo e alternativas descartadas; versão do framework e convenções verificadas; modelo de domínio; banco; autenticação e autorização; convenções de rotas e páginas; estrutura do projeto; ambientes e variáveis; pipeline e deploy; observabilidade; custos; riscos técnicos; pendências.

Cada decisão registra as alternativas consideradas e por que foram descartadas. Daqui a seis meses, é isso que evita refazer a discussão.
