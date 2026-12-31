#!/usr/bin/env bash
# Runs BF-property on a real server. See docs/DEPLOY.md.
#
#   scripts/server.sh init example.com   write .env.production with new secrets
#   scripts/server.sh up                 build and start, or update a running server
#   scripts/server.sh admin a@b.com      give a registered account the admin role
#   scripts/server.sh backup             make a backup now
#   scripts/server.sh restore STAMP      put a backup back, for example 20270131-030000
#   scripts/server.sh logs | ps | down   passed on to Docker Compose
set -euo pipefail
cd "$(dirname "$0")/.."
env_file=${ENV_FILE:-.env.production}

compose() {
    [[ -f "$env_file" ]] || { echo "No $env_file yet. Run: scripts/server.sh init your-domain" >&2; exit 1; }
    docker compose --env-file "$env_file" -f docker-compose.yml -f docker-compose.prod.yml "$@"
}

# Without a terminal (cron, GitHub Actions), docker compose exec needs -T
exec_in() {
    if [[ -t 0 && -t 1 ]]; then compose exec "$@"; else compose exec -T "$@"; fi
}

value_of() { sed -n "s/^$1=//p" "$env_file" | tail -n 1; }

case "${1:-}" in
init)
    domain=${2:?Usage: scripts/server.sh init your-domain}
    [[ ! -e "$env_file" ]] || { echo "$env_file exists already. Edit it instead." >&2; exit 1; }
    umask 077
    sed -e "s/^DOMAIN=.*/DOMAIN=$domain/" \
        -e "s/^POSTGRES_PASSWORD=.*/POSTGRES_PASSWORD=$(openssl rand -hex 24)/" \
        -e "s/^JWT_SECRET=.*/JWT_SECRET=$(openssl rand -hex 32)/" \
        -e "s/^WEB_PROXY_SECRET=.*/WEB_PROXY_SECRET=$(openssl rand -hex 32)/" \
        .env.production.example >"$env_file"
    echo "Wrote $env_file. Fill in the SMTP lines, then run: scripts/server.sh up"
    ;;
up)
    dir=$(value_of BACKUP_DIR)
    mkdir -p "${dir:-./backups}"
    profiles=()
    [[ -z "$(value_of BACKUP_REMOTE)" ]] || profiles=(--profile offsite)
    compose "${profiles[@]}" up --build --detach --wait
    ;;
admin)
    exec_in api /app/bf-property-api make-admin "${2:?Usage: scripts/server.sh admin email}"
    ;;
backup)
    exec_in backup /bin/sh /scripts/backup.sh
    ;;
restore)
    stamp=${2:?Usage: scripts/server.sh restore 20270131-030000}
    [[ "$stamp" =~ ^[0-9]{8}-[0-9]{6}$ ]] || { echo "Not a backup time: $stamp" >&2; exit 1; }
    compose exec -T backup sh -c "ls /backups/db-$stamp.dump /backups/uploads-$stamp.tar.gz" >/dev/null
    if [[ "${3:-}" != "--yes" ]]; then
        read -rp "This replaces today's database and photos with the copy from $stamp. Type yes: " answer
        [[ "$answer" == yes ]] || exit 1
    fi
    # A copy of today first, so this step can be undone too.
    compose exec -T backup /bin/sh /scripts/backup.sh
    compose stop caddy web api
    compose exec -T backup sh -c \
        "pg_restore --clean --if-exists --no-owner --single-transaction --exit-on-error -d \"\$PGDATABASE\" /backups/db-$stamp.dump"
    compose run --rm --no-deps -T --user root --entrypoint sh -v "$(cd "$(value_of BACKUP_DIR | grep . || echo ./backups)" && pwd):/backups:ro" api -c \
        "find /app/uploads -mindepth 1 -delete && tar -xzf /backups/uploads-$stamp.tar.gz -C /app/uploads && chown -R bfapp:bfapp /app/uploads"
    compose up --detach --wait
    echo "Restored the copy from $stamp"
    ;;
logs | ps | down | pull | exec)
    compose "$@"
    ;;
*)
    sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'
    exit 1
    ;;
esac
