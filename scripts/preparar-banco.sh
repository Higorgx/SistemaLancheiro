#!/usr/bin/env bash
# Cria os bancos de desenvolvimento, de teste e de testes de navegador e os papéis de login da aplicação,
# usando o papel administrativo de MIGRATION_DATABASE_URL (D-10, D-11).
# Pode rodar mais de uma vez: só cria o que falta e atualiza as senhas a partir do .env.
set -euo pipefail
cd "$(dirname "$0")/.."

set -a
# shellcheck disable=SC1091
. ./.env
set +a

admin_base="${MIGRATION_DATABASE_URL%/*}"
manutencao="${LANCHEIRO_BANCO_MANUTENCAO:-lancheiro_bootstrap}"

psql_admin() {
    psql "$admin_base/$manutencao" -v ON_ERROR_STOP=1 -qtA "$@"
}

for banco in lancheiro_desenvolvimento lancheiro_teste lancheiro_e2e; do
    existe=$(psql_admin -c "SELECT 1 FROM pg_database WHERE datname = '$banco'")
    if [ -z "$existe" ]; then
        psql_admin -c "CREATE DATABASE $banco"
        echo "banco criado: $banco"
    fi
done

psql_admin \
    -v senha_loja="$LANCHEIRO_APP_LOJA_SENHA" \
    -v senha_plataforma="$LANCHEIRO_APP_PLATAFORMA_SENHA" <<'SQL'
SELECT format('CREATE ROLE %I NOLOGIN NOINHERIT', papel)
FROM unnest(ARRAY['lancheiro_app_loja', 'lancheiro_app_plataforma']) AS papel
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = papel)
\gexec
ALTER ROLE lancheiro_app_loja LOGIN PASSWORD :'senha_loja';
ALTER ROLE lancheiro_app_plataforma LOGIN PASSWORD :'senha_plataforma';
SQL

echo "papéis lancheiro_app_loja e lancheiro_app_plataforma prontos"
