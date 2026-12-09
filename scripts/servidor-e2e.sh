#!/usr/bin/env bash
# Servidores dos testes de navegador (docs/relatorios/tempo-da-suite.md). Usado pelo webServer do
# playwright.config.ts.
#
# Migra e semeia uma vez o banco modelo lancheiro_e2e_modelo, com o papel dono, e copia o modelo para
# um banco por processo do Playwright (lancheiro_e2e_0, _1, ...). Cada processo tem o próprio servidor,
# na porta 8100 + índice, com os papéis de loja e de plataforma, como em produção (D-10). Nenhum estado
# é compartilhado entre processos.
#
# Com E2E_SEM_MIGRAR=1, sobe só um servidor sobre um banco que já existe (E2E_PORTA e E2E_BANCO): é o
# servidor próprio dos testes que desligam o servidor (e2e/servidor.ts).
set -euo pipefail
cd "$(dirname "$0")/.."

set -a
# shellcheck disable=SC1091
. ./.env
set +a

no_banco() { echo "${1%/*}/$2"; }

# O servidor próprio (E2E_SEM_MIGRAR) usa o binário que o webServer acabou de compilar: o cargo, mesmo
# sem nada a compilar, gasta segundos em cada subida.
[ -n "${E2E_SEM_MIGRAR:-}" ] || cargo build --quiet --bin sistema-lancheiro
binario=target/debug/sistema-lancheiro

# Nenhum serviço externo real nos testes de navegador: e-mail só no log, sem credencial do .env de
# desenvolvimento, provedores falsos (conferido em tests/integracao/servicos_externos.rs).
unset LANCHEIRO_EMAIL_REAL RESEND_API_KEY MAIL_USERNAME MAIL_PASSWORD MAIL_HOST
export QUEUE_CONNECTION=sync BROADCAST_CONNECTION=log CACHE_STORE=database SESSION_DRIVER=database MAIL_MAILER=log
export FISCAL_PROVEDOR=falso PAGAMENTO_PROVEDOR=falso
# Senhas com custo baixo, como nos testes Rust: o custo 12 do .env leva segundos por login no build de depuração.
export BCRYPT_ROUNDS=4

# Raiz espelhada sem public/hot: com o Vite de desenvolvimento ligado (npm run dev), o hot desviaria os
# assets dos testes para localhost:5173. Os testes usam sempre o build; o servidor de dev segue ligado.
raiz_sem_hot() {
    local raiz=target/e2e-raiz
    rm -rf "$raiz"
    mkdir -p "$raiz/public"
    for nome in * .env .env.*; do
        [ -e "$nome" ] && [ "$nome" != public ] && [ "$nome" != target ] && ln -s "$PWD/$nome" "$raiz/$nome"
    done
    for nome in public/* public/.[!.]*; do
        [ -e "$nome" ] && [ "${nome#public/}" != hot ] && ln -s "$PWD/$nome" "$raiz/$nome"
    done
    echo "$PWD/$raiz"
}

subir() {
    local porta=$1 banco=$2
    APP_BASE_PATH="${APP_BASE_PATH:-$RAIZ_E2E}" \
    DATABASE_URL="$(no_banco "$DATABASE_URL" "$banco")" \
        PLATFORM_DATABASE_URL="$(no_banco "$PLATFORM_DATABASE_URL" "$banco")" \
        SERVER_HOST=127.0.0.1 SERVER_PORT="$porta" APP_URL="http://127.0.0.1:$porta" \
        exec "$binario"
}

if [ -n "${E2E_SEM_MIGRAR:-}" ]; then
    RAIZ_E2E="$PWD/target/e2e-raiz"
    subir "${E2E_PORTA:?}" "${E2E_BANCO:?}"
fi

RAIZ_E2E=$(raiz_sem_hot)
servidores=${E2E_SERVIDORES:-1}
dono() { psql "$E2E_DATABASE_URL" --quiet --no-psqlrc -v ON_ERROR_STOP=1 -c "$1" >/dev/null; }

dono "DROP DATABASE IF EXISTS lancheiro_e2e_modelo WITH (FORCE)"
dono "CREATE DATABASE lancheiro_e2e_modelo"
DATABASE_URL="$(no_banco "$E2E_DATABASE_URL" lancheiro_e2e_modelo)" PLATFORM_DATABASE_URL="" \
    "$binario" migrate:fresh --force --seed --quiet
for ((i = 0; i < servidores; i++)); do
    dono "DROP DATABASE IF EXISTS lancheiro_e2e_$i WITH (FORCE)"
    dono "CREATE DATABASE lancheiro_e2e_$i TEMPLATE lancheiro_e2e_modelo"
done

# O Playwright espera a porta 8100: ela sobe por último, depois de as outras responderem.
trap 'kill $(jobs -p) 2>/dev/null' EXIT
for ((i = 1; i < servidores; i++)); do
    subir $((8100 + i)) "lancheiro_e2e_$i" &
done
for ((i = 1; i < servidores; i++)); do
    until curl -sf "http://127.0.0.1:$((8100 + i))/up" >/dev/null; do
        [ -z "$(jobs -rp)" ] && exit 1
        sleep 0.1
    done
done
subir 8100 lancheiro_e2e_0 &
wait -n
