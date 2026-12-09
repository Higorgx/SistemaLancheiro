#!/usr/bin/env bash
# Suíte completa (definição de feito em docs/plano.md). Para no primeiro erro e mostra o tempo de
# cada etapa no fim (docs/relatorios/tempo-da-suite.md). O tempo de cada teste de navegador fica em
# test-results/tempos.json.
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

etapa "cargo fmt --check" cargo fmt --check
etapa "compilação dos testes Rust" cargo test --no-run --quiet
etapa "testes Rust" cargo test --quiet
etapa "verificação de tipos do frontend" npm run types:check
etapa "lint e formatação do frontend" npm run check
etapa "serviço de WhatsApp: tipos e testes" sh -c 'cd servicos/whatsapp && npm ci --silent && npm run --silent types && npm test --silent'
etapa "build do Vite" npm run build
etapa "testes de navegador (Playwright)" npx playwright test

printf '\nSuíte completa passou.\n\nTempo por etapa:\n'
printf '%s\n' "${tempos[@]}"
printf '%5ds  total\n' $((SECONDS - inicio_da_suite))
