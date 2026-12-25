#!/usr/bin/env bash
#shellcheck enable=all
set -euo pipefail

# Production deployment helper. It is intentionally root-owned and invoked by
# the dedicated GitHub Actions runner through a narrow sudoers rule.

APP_ROOT=/opt/craole-cc
RELEASES="$APP_ROOT/releases"
CURRENT="$APP_ROOT/current"
WORKSPACE=/opt/actions-runner/_work/craole-cc/craole-cc
SERVICE=craole-cc.service
DATABASE=/var/lib/craole-cc/portfolio.db

fail() {
  printf 'deployment error: %s\n' "$*" >&2
  exit 1
}

[ "$(id -u)" -eq 0 ] || fail 'must run as root'
[ -d "$WORKSPACE" ] || fail "workspace missing: $WORKSPACE"
[ -x "$WORKSPACE/target/release/backend" ] || fail 'release backend missing'
[ -x "$WORKSPACE/target/debug/content" ] || fail 'content sync binary missing'
[ -f "$DATABASE" ] || fail "production database missing: $DATABASE"
# `hash-files` renames these to craole-cc.<hash>.{js,wasm}.
[ -n "$(find "$WORKSPACE/target/site/pkg" -maxdepth 1 -name 'craole-cc.*.js' -print -quit)" ] \
  || fail 'release JavaScript missing'
[ -n "$(find "$WORKSPACE/target/site/pkg" -maxdepth 1 -name 'craole-cc.*.wasm' -print -quit)" ] \
  || fail 'release WASM missing'
# `hash-files` writes the asset hashes beside the server binary; the shell reads
# them at request time to build /pkg/ URLs. Without this file the app emits
# unhashed URLs for files that were renamed, which is a 404 on every asset.
[ -f "$WORKSPACE/target/release/hash.txt" ] || fail 'asset hash file missing: is hash-files enabled?'
[ -f "$WORKSPACE/.deploy-static/index.html" ] || fail 'static export missing'

# The hashes in hash.txt must describe files that are actually in the release,
# and this is checked *before* the symlink moves: a mismatch would otherwise go
# live as 404s on every asset, and the verification step runs after the switch.
while IFS=: read -r extension expected; do
  expected="${expected# }"
  [ -n "$expected" ] || continue
  [ -n "$(find "$WORKSPACE/target/site/pkg" -maxdepth 1 -name "craole-cc.$expected.$extension" -print -quit)" ] \
    || fail "hash.txt names craole-cc.$expected.$extension, which the build did not produce"
done < "$WORKSPACE/target/release/hash.txt"

sha="$(git -C "$WORKSPACE" rev-parse --short=12 HEAD)"
timestamp="$(date -u +%Y%m%dT%H%M%SZ)"
release="$RELEASES/$timestamp-$sha"
old_release="$(readlink -f "$CURRENT" 2>/dev/null || true)"

mkdir -p "$release/site" "$release/static"
cp -a "$WORKSPACE/target/site/." "$release/site/"
cp -a "$WORKSPACE/.deploy-static/." "$release/static/"
install -m 0755 "$WORKSPACE/target/release/backend" "$release/backend"
# Beside it, because `HydrationScripts` and `HashedStylesheet` read
# `current_exe().parent()/hash.txt` while rendering the shell.
install -m 0644 "$WORKSPACE/target/release/hash.txt" "$release/hash.txt"
chown -R caddy:caddy "$release"

database_backup="$DATABASE.backup-$timestamp-$sha"
staged_database="$DATABASE.stage-$timestamp-$sha"

systemctl stop "$SERVICE"
cp --reflink=auto --preserve=mode,ownership,timestamps "$DATABASE" "$database_backup"
cp --reflink=auto --preserve=mode,ownership,timestamps "$DATABASE" "$staged_database"

if ! "$WORKSPACE/target/debug/content" sync-db "$WORKSPACE" "sqlite://$staged_database"; then
  rm -f -- "$staged_database"
  systemctl start "$SERVICE"
  fail 'content database synchronization failed'
fi

chown caddy:caddy "$staged_database"
chmod 0640 "$staged_database"
rm -f -- "$DATABASE-wal" "$DATABASE-shm"
mv -f -- "$staged_database" "$DATABASE"
ln -sfn "$release" "$APP_ROOT/current.next"
mv -Tf "$APP_ROOT/current.next" "$CURRENT"
systemctl start "$SERVICE"

healthy=0
for _ in {1..15}; do
  if systemctl is-active --quiet "$SERVICE" \
    && curl --fail --silent --show-error http://127.0.0.1:3000/ >/dev/null \
    && curl --fail --silent --show-error http://127.0.0.1:3000/dev >/dev/null; then
    healthy=1
    break
  fi
  sleep 2
done

if [ "$healthy" -ne 1 ]; then
  printf 'new release failed health check; rolling back release and database\n' >&2
  systemctl stop "$SERVICE" || true
  cp --reflink=auto --preserve=mode,ownership,timestamps "$database_backup" "$DATABASE"
  rm -f -- "$DATABASE-wal" "$DATABASE-shm"
  if [ -n "$old_release" ] && [ -d "$old_release" ]; then
    ln -sfn "$old_release" "$APP_ROOT/current.next"
    mv -Tf "$APP_ROOT/current.next" "$CURRENT"
  fi
  systemctl start "$SERVICE" || true
  exit 1
fi

# Keep the active release and the previous rollback target. Pruning is best
# effort and never makes a healthy deployment fail.
find "$RELEASES" -mindepth 1 -maxdepth 1 -type d -printf '%T@ %p\n' \
  | sort -nr \
  | awk 'NR > 5 {sub(/^[^ ]+ /, ""); print}' \
  | while read -r candidate; do
      [ "$candidate" = "$release" ] && continue
      [ "$candidate" = "$old_release" ] && continue
      rm -rf -- "$candidate"
    done

printf 'deployed %s\n' "$release"
