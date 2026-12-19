---
id: phase-2-loading-states
kind: sub
title: Dev and Log pages flash empty states while loading and stay empty on error
parent: phase-2
labels: roadmap, ux
order: 10
---

## Problem

`app/src/pages/log/view.rs` renders "Nothing here yet." whenever the posts signal is empty, including
while the resource is still pending, and keeps that copy forever if the query fails.
`app/src/pages/log/filter.rs` and `app/src/pages/dev/view.rs` / `dev/filter.rs` have the same shape:
the signal starts empty, so the empty state is indistinguishable from a loading or failed state.

The Art page already does this correctly in `app/src/pages/art/view.rs`: one `Resource` inside a
`Suspense` with explicit `None` (loading), `Err` (error), and `Ok` (content) arms.

## Scope

- `app/src/pages/log/view.rs`, `app/src/pages/log/filter.rs`
- `app/src/pages/dev/view.rs`, `app/src/pages/dev/filter.rs`

Follow the Art pattern; share the small state view if it stays clearer. Do not restyle the pages.

## Acceptance criteria

- [ ] While the first request is pending, Dev and Log show a loading state, never the empty state.
- [ ] On a database error, both pages show an explicit error state, and the failure is logged
      server-side.
- [ ] The empty state appears only for a successful, genuinely empty result.
- [ ] Cover images/cards do not shift more than before between states.
- [ ] `aria-busy` is set while loading.

## Verification

- `nix develop --command bash scripts/ci.sh`
- `cargo leptos watch` with `DATABASE_URL` pointed at an empty or unreachable database: both pages
  must report a failure, not "Nothing here yet."
- Throttle the network in devtools and reload `/dev` and `/log` to confirm the loading state.

## Context

Part of the Phase 2 parent. Art reference: `app/src/pages/art/view.rs`.
