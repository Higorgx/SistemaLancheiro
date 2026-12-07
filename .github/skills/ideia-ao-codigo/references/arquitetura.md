# Definição de arquitetura

Começa depois do PRD aprovado. Produz `docs/arquitetura.md`, o mapa `docs/rotas-e-paginas.md` e a matriz `docs/laravel-rust-capacidades.md`.

## O que está fixado e o que se decide aqui

| Fixado pela Skill | Decidido por projeto, com o usuário |
|---|---|
| Laravel Rust full-stack: backend e frontend no mesmo projeto | Banco de dados |
| Frontend padrão do framework: Inertia com React, TypeScript, Vite | Hospedagem, deploy e custos |
| Tailwind CSS para estilos | Bibliotecas adicionais, uma a uma |
| Um repositório Git, com `docs/` dentro dele | Se haverá também uma API JSON para consumidores externos |

Tudo isso é o que o projeto criado pelo framework já traz. Seguir o caminho padrão de um framework em beta reduz o risco: é o caminho mais testado e mais documentado.

## Ordem de trabalho

Antes do passo 1: se `frontend-design` e `web-design-guidelines` nao estiverem instaladas no projeto, instale com:

- `npx skills add anthropics/skills --skill frontend-design -a claude-code -y`
- `npx skills add vercel-labs/agent-skills --skill web-design-guidelines -a claude-code -y`

1. Faça a verificação de `laravel-rust.md` e monte a matriz de capacidades. O framework está em beta: registre o risco e leve ao usuário.
2. Crie um projeto Laravel Rust descartável em pasta temporária. Confirme versão, estrutura gerada, `Cargo.toml`, `Cargo.lock`, `package.json` e recursos críticos da arquitetura. Não use código desse projeto como justificativa sem também registrar o que foi observado nele.
3. Cruze requisitos com capacidades; resolva conflitos com o usuário.
4. Modele o domínio; execute a lista `multi-loja.md` antes de aprovar isolamento, RLS, contexto de tenant e RLS em jobs/webhooks.
5. Gere `docs/design.md` com `frontend-design` usando `assets/templates/design.md` como base, cobrindo: superfícies, público, ação principal, restrições, paleta, tipografia Archivo empacotada no build, wireframes ASCII, detalhe diferenciador, componentes base, regra de botão mostarda único, comanda e trilho.
6. Escolha o banco e prove o mecanismo crítico em transação no projeto descartável.
7. Defina autenticação, autorização, troca de loja e propriedade por loja.
8. Defina rotas web, rotas externas legítimas, consumidores de impressão/sync e canais de tempo real por tenant.
9. Escreva o mapa de rotas e páginas somente para a fase 0 e as fases seguintes que já possam ser decididas.
10. Defina estrutura, ambientes, pipeline e deploy.
11. Liste riscos técnicos e como cada um será reduzido.
12. Marque cada decisão `[D]` somente depois de registrar quem aprovou e a data. Decisões dependentes de fase 0 são `[A]` até serem comprovadas.
13. Peça o Gate 4.

## Separação dentro do projeto

Um repositório não significa tudo misturado. A separação que importa é de responsabilidades:

| Camada | Onde fica | O que faz | O que não faz |
|---|---|---|---|
| Página (React) | `resources/js/pages/` | Apresenta os dados recebidos; coleta entrada; estado de interface | Regra de negócio; decisão de permissão |
| Componentes e hooks | `resources/js/` | Interface e lógica de tela reutilizáveis | Acesso a dados fora do que a página recebeu |
| Handler | `src/http/handlers/` | Valida entrada, autoriza, chama o serviço, monta as props da página | Regra de negócio extensa; consulta complexa |
| Serviço | `src/services/` | Regra de negócio, testável sem HTTP | Conhecer páginas ou formato de resposta |
| Model | `src/models/` | Entidade, relacionamentos, persistência | Regra que envolve várias entidades |

Os caminhos vêm do resumo da documentação; confirme-os (ver `laravel-rust.md`).

Regra de negócio fica no Rust. Se uma regra aparece só na página, ela não existe: qualquer requisição feita fora da tela a ignora.

## Mapa de rotas e páginas

No lugar de um contrato de API entre dois sistemas, o que liga o backend ao frontend são as **props** que cada handler entrega a cada página. Esse é o ponto em que um lado quebra o outro sem aviso, então é documentado e testado.

Mantenha `docs/rotas-e-paginas.md` (modelo em `assets/templates/rotas-e-paginas.md`) com, para cada rota: método e caminho, handler, página React, props (nome, tipo, origem), perfis autorizados e requisitos atendidos.

- **Tipos das props:** o framework não gera tipos TypeScript a partir das structs Rust (reconfirme a cada versão; se passar a gerar, adote). Portanto: prefira structs serializáveis nomeadas a props montadas campo a campo, para que cada página tenha um tipo Rust com um tipo TypeScript correspondente; escreva os dois no mesmo commit; e um teste de integração confirma, para cada página, os nomes e os tipos dos campos enviados (o resumo da documentação indica que os testes do framework verificam páginas Inertia). Sem esse teste, um campo renomeado no Rust só aparece como tela quebrada.
- **Mudança de props** é feita nos dois lados na mesma história. Como o projeto é um só, não existe versão de contrato nem período de transição.
- **Convenções definidas uma vez:** formato de datas e fuso, valores monetários, paginação, mensagens de erro e de validação, mensagens de retorno após uma ação, dados compartilhados com todas as páginas (usuário logado, permissões).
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
