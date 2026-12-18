# quix

`quix` is a Rust rewrite of the legacy `~/profile` bootstrap script.

## Scope

This crate is intentionally lean. It keeps the system-bootstrap logic and session detection,
without the extra web, database, AI, or nightly-template machinery from the original
comprehensive template.

## Current features

- session and environment detection
- monitor orchestration framework
- Hyprland monitor backend
- Tailscale bootstrap
- utility package bootstrap via `nix profile`
- Rust toolchain bootstrap
- clipboard bundling for source trees
- dry-run and verbosity controls

## Detected environments

- Hyprland
- Niri
- Sway
- River
- i3
- bspwm
- qtile
- awesome
- xmonad
- GNOME
- KDE Plasma
- Cinnamon
- XFCE
- LXQt
- MATE
- unknown / headless

## Commands

```bash
cargo run -- detect --json
cargo run -- all --dry-run
cargo run -- monitors --external-name HDMI-A-1 --external-res 1920x1080@100
cargo run -- clip src
cargo run -- tailscale
cargo run -- utilities
cargo run -- rust
```

## Notes

- `monitors` currently applies changes only for Hyprland.
- unsupported environments fail clearly instead of touching the wrong config.
- if you later want a GUI front-end, this crate can become the backend for Dioxus or Tauri.
