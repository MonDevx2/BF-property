#!/usr/bin/env bash
# Checks a server started with scripts/server.sh the way a visitor would use it: pages, links,
# photos, mail, and a backup that is really put back. It adds a test account, so run it on a
# throwaway server only (GitHub Actions does).
#
#   scripts/smoke-test.sh https://localhost
set -euo pipefail
cd "$(dirname "$0")/.."
site=${1:-https://localhost}
api="$site/api/v1"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# -k: a test server on localhost has a certificate that Caddy signed itself
get() { curl -kfsS --max-time 30 "$@"; }
json() { python3 -c "import json,sys; d=json.load(sys.stdin); print(eval(sys.argv[1], {'d': d}))" "$1"; }
ok() { echo "ok: $1"; }
fail() { echo "FAILED: $1" >&2; exit 1; }

get "$site/" -o "$work/home.html"
grep -q '<html' "$work/home.html" || fail "the home page did not load"
ok "home page"

get "$site/robots.txt" | grep -qF "Sitemap: $site/sitemap.xml" || fail "robots.txt has another address"
get "$site/sitemap.xml" | grep -qF "<loc>$site/properties</loc>" || fail "the sitemap has another address"
get "$site/" | grep -qF "localhost:3000" && [[ "$site" != *localhost:3000* ]] && fail "the home page links to localhost:3000"
ok "links use $site"

email="smoke-$(date +%s)@example.com"
password="Smoke-Test-$(date +%s)!"
token=$(get "$api/auth/register" -H 'Content-Type: application/json' \
    -d "{\"email\":\"$email\",\"password\":\"$password\",\"display_name\":\"Smoke Test\"}" | json 'd["data"]["access_token"]')
scripts/server.sh admin "$email" >/dev/null
get "$api/admin/overview" -H "Authorization: Bearer $token" >/dev/null || fail "make-admin did not work"
ok "register, and the first admin"

photo=$(get "$api/uploads/images?category=outside" -H "Authorization: Bearer $token" \
    -F "file=@Backend/seed_assets/condo.jpg;type=image/jpeg" | json 'd["data"]["urls"][0]["original"]')
photo="/uploads/${photo#*/uploads/}"
type=$(get -o "$work/photo" -w '%{content_type}' "$site$photo")
[[ "$type" == image/* && -s "$work/photo" ]] || fail "photo $photo came back as $type"
# The same photo through the web server, which is how the pages ask for it without Caddy's shortcut
scripts/server.sh exec -T web wget -qO- "http://127.0.0.1:3000$photo" | cmp - "$work/photo" || fail "the web server cannot reach photos"
ok "photos"

if [[ -n "${MAILPIT_URL:-}" ]]; then
    get "$api/auth/forgot-password" -H 'Content-Type: application/json' -d "{\"email\":\"$email\"}" >/dev/null
    for _ in {1..20}; do
        got=$(curl -fsS "$MAILPIT_URL/api/v1/search?query=to:$email" | json 'd["messages_count"]')
        [[ "$got" -gt 0 ]] && break
        sleep 0.5
    done
    [[ "$got" -gt 0 ]] || fail "no password reset mail arrived"
    ok "mail"
fi

scripts/server.sh backup >"$work/backup.log"
stamp=$(sed -n 's/^backup done: .*db-\([0-9-]*\)\.dump.*/\1/p' "$work/backup.log")
[[ -n "$stamp" ]] || fail "no backup was made: $(cat "$work/backup.log")"
scripts/server.sh exec -T postgres sh -c 'psql -qU "$POSTGRES_USER" "$POSTGRES_DB" -c "DELETE FROM users"'
scripts/server.sh exec -T api rm "/app$photo"
scripts/server.sh restore "$stamp" --yes >"$work/restore.log" 2>&1 || { cat "$work/restore.log"; fail "restore"; }
get "$api/auth/login" -H 'Content-Type: application/json' \
    -d "{\"email\":\"$email\",\"password\":\"$password\"}" >/dev/null || fail "the account is not back"
get "$site$photo" | cmp - "$work/photo" || fail "the photo is not back"
ok "backup and restore"
echo "All good"
