#!/usr/bin/env bash
# Suíte completa (definição de feito em docs/plano.md). Para no primeiro erro.
set -euo pipefail
cd "$(dirname "$0")/.."

# shellcheck disable=SC1091
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

etapa() { printf '\n==> %s\n' "$1"; }

etapa "cargo fmt --check"
cargo fmt --check

etapa "cargo test"
cargo test

etapa "verificação de tipos do frontend"
npm run types:check

etapa "lint e formatação do frontend"
npm run check

etapa "build do Vite"
npm run build

etapa "testes de navegador (Playwright)"
npx playwright test

printf '\nSuíte completa passou.\n'
