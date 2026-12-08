# Sistema Lancheiro

SaaS para lanchonetes: PDV de balcão, comandas, caixa, estoque, cardápio digital e delivery próprio.
Laravel for Rust 0.2.0 com Inertia + React + TypeScript + Vite + Tailwind e PostgreSQL 18.

Documentação do produto em [`docs/`](docs/) (comece por [`docs/status.md`](docs/status.md)); painel em [`dashboard/index.html`](dashboard/index.html).

## Preparar o ambiente

1. Copie `.env.example` para `.env` e preencha as URLs, as senhas e `APP_KEY` (`laravel key:generate`).
2. `scripts/preparar-banco.sh` cria os bancos `lancheiro_*` e os papéis da aplicação com o papel de `MIGRATION_DATABASE_URL`.
3. Crie `.env.testing` com `DATABASE_URL` igual a `TEST_DATABASE_URL` e `PLATFORM_DATABASE_URL` vazio.
4. `npm install` e `cargo build`.
5. Migrations e dados de demonstração: `DATABASE_URL="$MIGRATION_DATABASE_URL" laravel migrate --force --seed`.

## Rodar

- Aplicação: `npm run dev` (servidor Rust, fila e Vite).
- Suíte completa: `scripts/suite.sh` (formatação, testes Rust, tipos, lint, build e testes de navegador).
