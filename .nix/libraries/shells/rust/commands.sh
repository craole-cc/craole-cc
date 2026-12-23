#!/bin/sh
#shellcheck enable=all

set -eu

usage() {
  cat <<'EOF'
Usage: rust-commands <command> [args...]

Commands:
  bench        Run cargo bench
  check        Run cargo check
  clippy       Run cargo clippy with warnings denied
  coverage     Generate tarpaulin HTML coverage output
  fmt          Format the project with cargo fmt and treefmt
  info         Show codebase stats and repository summary
  lint         Run treefmt, cargo fmt check, and clippy
  run          Run cargo run
  serve        Start the site with cargo leptos watch (ports from Cargo.toml)
  web          Alias for serve
  test         Delegate to `cargo xtask test` when the workspace has an xtask crate
               (--build/--xtask/--e2e/--content/--ci/--pagespeed, report written to
               .ai/test-reports/);
               otherwise cargo nextest, with --ci = scripts/ci.sh and --export = export checks
  ci           Run the full project CI gate (scripts/ci.sh)
  version      Show rustc version
  port         Show the process listening on a TCP port (default: 3005)
  kill-port    Kill the process listening on a TCP port (default: 3005)
  kill-3000    Kill the process listening on TCP port 3000
  leptoswatch  Check/clear ports, then run cargo leptos watch (default: 3005)
  watch-check  Watch cargo check
  watch-run    Watch cargo run
  watch-test   Watch cargo nextest
EOF
}

cmd=${1:-}

if [ -z "$cmd" ]; then
  usage
  exit 0
fi

shift

case "$cmd" in
help | list | ls)
  usage
  ;;
bench)
  exec cargo bench "$@"
  ;;
check)
  exec cargo check "$@"
  ;;
clippy)
  exec cargo clippy --all-targets --all-features -- -D warnings
  ;;
coverage)
  exec cargo tarpaulin --out Html --output-dir coverage "$@"
  ;;
fmt)
  cargo fmt --all "$@"
  exec treefmt
  ;;
info)
  tokei
  exec onefetch
  ;;
lint)
  treefmt
  cargo fmt --all --check
  exec cargo clippy --all-targets --all-features -- -D warnings
  ;;
run)
  exec cargo run "$@"
  ;;
serve|web)
  # Finding out the port is taken used to cost a full debug build, then a
  # backtrace. Check first and name what holds it. Nothing is killed here:
  # deciding that is the operator's call.
  port="${PORT:-$(sed -n 's/.*site-addr *= *"[^"]*:\([0-9]\{1,\}\)".*/\1/p' Cargo.toml | head -n 1)}"
  port="${port:-3005}"
  if command -v ss >/dev/null 2>&1 && [ -n "$(ss -H -ltn "sport = :${port}" 2>/dev/null)" ]; then
    printf 'mc serve: port %s is already in use\n' "$port" >&2
    ss -H -ltnp "sport = :${port}" 2>/dev/null >&2 || true
    printf 'mc serve: stop that process, or set site-addr in Cargo.toml to a free port\n' >&2
    exit 1
  fi
  exec cargo leptos watch "$@"
  ;;
test)
  # A workspace with an xtask crate owns its own test matrix and report file.
  if [ -f xtask/Cargo.toml ]; then
    exec cargo xtask test "$@"
  fi
  want_ci=0
  want_export=0
  for arg in "$@"; do
    case "$arg" in
    --ci) want_ci=1 ;;
    --export) want_export=1 ;;
    esac
  done
  if [ "$want_export" = 1 ]; then
    bash scripts/ci.sh --export-only || exit 1
  fi
  if [ "$want_ci" = 1 ]; then
    exec bash scripts/ci.sh
  fi
  if [ "$want_export" = 1 ]; then
    exit 0
  fi
  exec cargo nextest run "$@"
  ;;
ci)
  exec bash scripts/ci.sh "$@"
  ;;
version)
  exec rustc --version
  ;;
port)
  port=${1:-3005}
  if ! lsof -nP -iTCP:"$port" -sTCP:LISTEN; then
    printf 'No process is listening on TCP port %s.\n' "$port"
  fi
  ;;
kill-port)
  port=${1:-3005}
  pids=$(lsof -tiTCP:"$port" -sTCP:LISTEN 2>/dev/null || true)
  if [ -z "$pids" ]; then
    printf 'No process is listening on TCP port %s.\n' "$port"
    exit 0
  fi
  printf 'Killing TCP port %s listener(s): %s\n' "$port" "$pids"
  kill $pids
  ;;
kill-3000)
  pids=$(lsof -tiTCP:3000 -sTCP:LISTEN 2>/dev/null || true)
  if [ -z "$pids" ]; then
    printf 'No process is listening on TCP port 3000.\n'
    exit 0
  fi
  printf 'Killing TCP port 3000 listener(s): %s\n' "$pids"
  kill $pids
  ;;
leptoswatch)
  port=${1:-3005}
  case "$port" in
    ''|*[!0-9]*)
      port=3005
      ;;
    *)
      # $1 may be unset when the default kicked in; only shift real args.
      if [ $# -ge 1 ]; then shift; fi
      ;;
  esac

  reload_port=$((port + 1))
  occupied_ports=""
  occupied_pids=""

  for check_port in "$port" "$reload_port"; do
    pids=$(lsof -tiTCP:"$check_port" -sTCP:LISTEN 2>/dev/null || true)
    if [ -n "$pids" ]; then
      occupied_ports="${occupied_ports}${occupied_ports:+ }$check_port"
      occupied_pids="${occupied_pids}${occupied_pids:+ }$pids"
      lsof -nP -iTCP:"$check_port" -sTCP:LISTEN || true
    fi
  done

  if [ -n "$occupied_pids" ]; then
    printf '\nPort(s) in use: %s\n' "$occupied_ports"
    printf 'Kill listener(s) and continue with cargo leptos watch? [y/N] '
    read -r answer || answer=""
    case "$answer" in
      y|Y|yes|YES)
        printf 'Killing listener PID(s): %s\n' "$occupied_pids"
        kill $occupied_pids
        for _ in 1 2 3 4 5 6 7 8 9 10; do
          remaining=""
          for check_port in "$port" "$reload_port"; do
            remaining="${remaining} $(lsof -tiTCP:"$check_port" -sTCP:LISTEN 2>/dev/null || true)"
          done
          # shellcheck disable=SC2086
          if [ -z "$(printf '%s' $remaining)" ]; then
            break
          fi
          sleep 1
        done
        ;;
      *)
        printf 'Aborted. Run `port %s` or `kill-port %s` to inspect/clear manually.\n' "$port" "$port"
        exit 1
        ;;
    esac
  fi

  printf 'Starting cargo leptos watch on http://127.0.0.1:%s (reload port %s)\n' "$port" "$reload_port"
  LEPTOS_SITE_ADDR="127.0.0.1:$port" \
    LEPTOS_RELOAD_PORT="$reload_port" \
    exec cargo leptos watch "$@"
  ;;
watch-check)
  exec cargo watch --quiet --clear --exec check "$@"
  ;;
watch-run)
  exec cargo watch --quiet --clear --exec run "$@"
  ;;
watch-test)
  exec cargo watch --quiet --clear --exec "nextest run" "$@"
  ;;
*)
  printf 'Unknown rust command: %s\n' "$cmd" >&2
  usage >&2
  exit 1
  ;;
esac
