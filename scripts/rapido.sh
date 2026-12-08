#!/usr/bin/env bash
# Conjunto rápido, por história (docs/relatorios/tempo-da-suite.md): formatação, testes Rust de
# unidade e de integração (que compilam tudo, como o cargo check) e verificação de tipos do frontend.
# O conjunto completo, com navegador e capturas, é o scripts/suite.sh, no fim da fase.
# Argumento opcional: filtro dos testes Rust, como no cargo test (ex.: scripts/rapido.sh clientes).
set -euo pipefail
cd "$(dirname "$0")/.."

# shellcheck disable=SC1091
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

inicio=$SECONDS
cargo fmt --check
cargo test --quiet -- "$@"
npm run --silent types:check
printf '\nConjunto rápido passou em %ds.\n' $((SECONDS - inicio))
