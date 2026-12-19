---
id: phase-2-silent-errors
kind: sub
title: Stop swallowing server errors in home highlights and search
parent: phase-2
labels: roadmap, ux
order: 20
---

## Problem

Failures are converted into empty content, so a broken query looks like an empty section:

- `app/src/pages/home/highlights.rs` uses `and_then(Result::ok).unwrap_or_default()` for projects,
  art, and posts (three call sites).
- `app/src/components/search/server.rs` calls `.ok()` on the tag and kind lookups, so a failed query
  returns "no tags" instead of surfacing the failure.

Nothing is written to logs, so a production failure is invisible until someone notices the missing
content.

## Scope

- `app/src/pages/home/highlights.rs`
- `app/src/components/search/server.rs`

Out of scope: the contact form's error handling (tracked in the contact-hardening issue) and new
global error UI.

## Acceptance criteria

- [ ] Every discarded `Result` either logs the error server-side (`tracing`/existing logging) or
      renders a visible failure state — no bare `.ok()` or `and_then(Result::ok)` remains in these
      files without a log line.
- [ ] The home page still renders when one section fails: the failing group is omitted or shows a
      short message, and the rest of the page is unaffected.
- [ ] Search still returns results when optional tag/kind metadata fails.
- [ ] No change to the successful-path markup.

## Verification

- `nix develop --command bash scripts/ci.sh`
- Force a failure (rename a table or point `DATABASE_URL` at an empty database) and confirm the server
  log records it while the home page and search stay usable.

## Context

Part of the Phase 2 parent.
