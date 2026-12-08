# Diário de desenvolvimento — Sistema Lancheiro

Uma entrada por história, da mais recente para a mais antiga.

## 2026-12-07 — H06 Projeto real, versão fixada e suíte completa

O que foi feito:
- Projeto gerado com `laravel new` (Laravel for Rust 0.2.0, Inertia + React + TS + Vite + Tailwind) e trazido para a raiz, preservando `docs/`, `dashboard/`, `.github/` e `.claude/`.
- `Cargo.toml` fixa `laravel-rust = "=0.2.0"`; `Cargo.lock` versionado.
- Bancos `lancheiro_desenvolvimento`, `lancheiro_teste` e `lancheiro_e2e` e papéis `lancheiro_app_loja` e `lancheiro_app_plataforma` criados por `scripts/preparar-banco.sh` com o papel `lancheiro_dev` (senhas só no `.env`).
- Migration `papeis_da_aplicacao`: cria os papéis se faltarem e dá acesso às tabelas do framework (sessões, cache, filas; `users` só leitura para o papel de loja).
- `src/config/database.rs`: conexão `plataforma` registrada quando `PLATFORM_DATABASE_URL` existe (D-10, D-13).
- `scripts/suite.sh` (fmt, testes Rust, tipos, lint, build, Playwright) e `scripts/servidor-e2e.sh`.
- Playwright como dependência de desenvolvimento, com o Chrome da máquina (D-14).

Testes: `tests/projeto.rs` (5: `/up`, versão no `Cargo.toml` e no `Cargo.lock`, `.env` fora do Git e `.env.example` sem segredo, ordem e parada da suíte), `e2e/projeto.spec.ts` (abre a aplicação sem erro de script). Suíte completa passou.

Decisões: D-13 [A] (papéis por `SET LOCAL ROLE` nos testes), D-14 [A] (Chrome da máquina e servidor de e2e próprio).

Dúvidas: nenhuma. O CA3 do plano foi ajustado: a exigência de login na página inicial é da H09 (CA5).
