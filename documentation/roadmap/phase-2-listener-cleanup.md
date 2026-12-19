---
id: phase-2-listener-cleanup
kind: sub
title: Release window listeners, intervals, and observers on unmount
parent: phase-2
labels: roadmap, ux
order: 30
---

## Problem

Event listeners and timers are installed with `Closure::forget()`, so they are never removed when the
component or route goes away. Every navigation between routes leaks another set of handlers:

- `app/src/pages/home/hero.rs` (scroll listener and rotation interval)
- `app/src/components/header/view.rs` (scroll listener)
- `app/src/components/buttons/back_to_top.rs` (scroll listener)
- `app/src/components/search/hooks.rs` (two listeners)
- `app/src/theme/components/switcher.rs` (outside-click listener)
- `app/src/theme/utilities.rs` (load handler)

## Scope

Those six files. Prefer `on_cleanup` with a stored `Closure` that calls
`remove_event_listener_with_callback`, and `clear_interval` for timers. Keep the public component
props and markup unchanged.

Out of scope: introducing a new dependency (for example a use-event-listener helper) unless the
existing project already ships one.

## Acceptance criteria

- [ ] No `Closure::forget()` remains for listeners or timers in the files above.
- [ ] Handlers still fire while the component is mounted (scroll fade, back-to-top visibility, theme
      dropdown outside click, hero rotation).
- [ ] Navigating home → dev → home repeatedly does not increase the number of active handlers
      (verified in the browser or with a temporary counter).
- [ ] No console errors from removed nodes.

## Verification

- `nix develop --command bash scripts/ci.sh`
- Manual: navigate between routes with the devtools console open; the hero interval keeps a single
  timer after repeated visits, and the scroll-driven states still work.

## Context

Part of the Phase 2 parent.
