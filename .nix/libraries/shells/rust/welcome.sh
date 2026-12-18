#!/bin/sh
#shellcheck enable=all

set -eu

header() {
  "${CMD_GUM}" style \
    --border double \
    --border-foreground 212 \
    --align center \
    --width 68 \
    --margin "1 2" \
    --padding "1 2" \
    "Rust Development Environment" \
    "Channel: $RUST_CHANNEL | Version: $(rustc --version | cut -d ' ' -f2)"
}

section() {
  title=$1
  shift

  "${CMD_GUM}" style --foreground 212 --bold " $title"
  for line in "$@"; do
    "${CMD_GUM}" style --foreground 250 "  $line"
  done
  printf '\n'
}

header

# Mission Control list is generated live from `mission-control list`
# (sourced from `missionCommands` in core.nix) so this banner can never
# drift out of sync with the commands the shell actually provides.
"${CMD_GUM}" style --foreground 212 --bold " Mission Control"
mission-control list | awk '/^  [^ ]/ {print}' | while IFS= read -r line; do
  "${CMD_GUM}" style --foreground 250 "  $line"
done
printf '\n'

section "Project Shortcuts" \
  "port [3005]             Show the process listening on a TCP port" \
  "kill-port [3005]        Kill the process listening on a TCP port" \
  "kill-3000               Kill the process listening on port 3000" \
  "leptoswatch [3005]      Check/clear ports, then cargo leptos watch" \
  "serve                   Start the site (cargo leptos watch)" \
  "reset-flake             Remove deployed templates and temp dirs"

section "Templates" \
  "Templates deploy automatically on shell entry" \
  "deploy-templates       Sync preferred template files" \
  "deploy-templates -f    Overwrite local template changes"

section "Context" \
  "Toolchain file: ${RUST_TOOLCHAIN_FILE:-"n/a"}" \
  "Commands alias: commands list"
