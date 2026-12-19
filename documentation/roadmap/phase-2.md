---
id: phase-2
kind: parent
title: Phase 2 — Correctness and UX states
milestone: 2
labels: roadmap, ux
---

## Goal

Close the correctness and UX-state gaps found in the review so that a slow or failing database never
looks like an empty site, and so that scroll listeners and timers do not leak between routes.

## In scope

- Real loading and error states on the Dev and Log pages.
- Server errors surfaced or logged instead of silently rendered as empty content.
- Listener, interval, and observer cleanup on unmount.
- Per-page titles and descriptions, plus a styled 404.

## Out of scope

- New features, new pages, or a visual redesign beyond state presentation.
- Test/CI wiring and hardening work — that is milestone #3.

## Definition of done

- Every sub-issue closed or explicitly moved to a later phase.
- `nix develop --command bash scripts/ci.sh` green on `main`.
- No user path shows "Nothing here yet." when the cause was a database error.

## Context

Each sub-issue carries the file-level detail and acceptance criteria. The phase index is
[`documentation/ROADMAP.md`](../ROADMAP.md).
