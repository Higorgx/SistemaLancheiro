#!/usr/bin/env bash
# Suíte rápida, por história: formatação, testes Rust (que compilam tudo) e tipos do frontend.
# A completa (suite.sh) roda no fechamento de fase. No piloto, levou cada história de 11 para ~3 min.
# Argumento opcional: filtro dos testes Rust, como no cargo test (ex.: scripts/rapido.sh clientes).
set -euo pipefail
cd "$(dirname "$0")/.."

# shellcheck disable=SC1091
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

inicio=$SECONDS
cargo fmt --check
cargo test --quiet -- "$@"
npm run --silent types:check
printf '\nSuíte rápida passou em %ds.\n' $((SECONDS - inicio))
