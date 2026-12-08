#!/usr/bin/env bash
# Servidor dos testes de navegador: recria o banco lancheiro_e2e com o papel dono (migrations e seed)
# e sobe a aplicação com os papéis de loja e de plataforma, como em produção (D-10).
# Usado pelo webServer do playwright.config.ts, na porta 8100. Os testes que desligam o servidor
# sobem outro com E2E_PORTA=8101 e E2E_SEM_MIGRAR=1 (mesmo banco, sem recriar).
set -euo pipefail
cd "$(dirname "$0")/.."

set -a
# shellcheck disable=SC1091
. ./.env
set +a

no_banco_e2e() { echo "${1%/*}/lancheiro_e2e"; }

cargo build --quiet --bin sistema-lancheiro
binario=target/debug/sistema-lancheiro

if [ -z "${E2E_SEM_MIGRAR:-}" ]; then
    DATABASE_URL="$E2E_DATABASE_URL" PLATFORM_DATABASE_URL="" "$binario" migrate:fresh --force --seed --quiet
fi

export DATABASE_URL PLATFORM_DATABASE_URL
DATABASE_URL="$(no_banco_e2e "$DATABASE_URL")"
PLATFORM_DATABASE_URL="$(no_banco_e2e "$PLATFORM_DATABASE_URL")"
export SERVER_HOST=127.0.0.1 SERVER_PORT="${E2E_PORTA:-8100}"
export APP_URL="http://127.0.0.1:${SERVER_PORT}"
# Nenhum serviço externo real nos testes de navegador: e-mail só no log, sem credencial do .env de
# desenvolvimento, provedores falsos (conferido em tests/servicos_externos.rs).
unset LANCHEIRO_EMAIL_REAL RESEND_API_KEY MAIL_USERNAME MAIL_PASSWORD MAIL_HOST
export QUEUE_CONNECTION=sync BROADCAST_CONNECTION=log CACHE_STORE=database SESSION_DRIVER=database MAIL_MAILER=log
export FISCAL_PROVEDOR=falso PAGAMENTO_PROVEDOR=falso

exec "$binario"
