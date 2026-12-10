#!/usr/bin/env bash
# Suíte completa, no fechamento de fase. Para no primeiro erro e mostra o tempo de cada etapa, que vai
# para o relatório da fase. Acrescente uma etapa por serviço auxiliar (por exemplo, um serviço em Node).
set -euo pipefail
cd "$(dirname "$0")/.."

# shellcheck disable=SC1091
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

tempos=()
inicio_da_suite=$SECONDS
etapa() {
    local nome=$1 inicio=$SECONDS
    shift
    printf '\n==> %s\n' "$nome"
    "$@"
    tempos+=("$(printf '%5ds  %s' $((SECONDS - inicio)) "$nome")")
}

etapa "formatação Rust" cargo fmt --check
etapa "compilação dos testes Rust" cargo test --no-run --quiet
etapa "testes Rust" cargo test --quiet
etapa "tipos do frontend" npm run types:check
etapa "lint e formatação do frontend" npm run check
etapa "build do frontend" npm run build
etapa "testes de navegador" npx playwright test

printf '\nSuíte completa passou.\n\nTempo por etapa:\n'
printf '%s\n' "${tempos[@]}"
printf '%5ds  total\n' $((SECONDS - inicio_da_suite))
