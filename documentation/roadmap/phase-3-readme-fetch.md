---
id: phase-3-readme-fetch
kind: sub
title: Move GitHub README fetching out of the request path
parent: phase-3
labels: roadmap, hardening
order: 30
---

## Problem

`fetch_github_readme` in `app/src/database/projects.rs` runs inside `get_project_by_slug`, so a page
GET can block for up to 10 seconds on a third-party request. The fetch happens only when
`readme_html` is empty, and the result never refreshes afterwards, so content goes stale and failures
are silent.

## Scope

- `app/src/database/projects.rs`
- Content sync/build tooling under `content/` if fetching moves there
- `app/src/pages/dev/detail.rs` only if the data shape changes

Out of scope: a general content cache or background job framework.

## Acceptance criteria

- [ ] A page render never performs an outbound HTTP request; detail pages return immediately.
- [ ] README content is fetched at content-sync/build time, or refreshed by a background task with a
      TTL — the chosen approach is documented in the PR and in `CONTRIBUTING.md` if it changes the
      workflow.
- [ ] Failures are logged and leave the last good HTML in place.
- [ ] Sanitisation and relative-image rewriting behave as before.

## Verification

- `nix develop --command bash scripts/ci.sh`
- Time `GET /dev/{slug}` with no cached README and with GitHub unreachable: it must respond promptly
  and keep rendering.

## Context

Part of the Phase 3 parent.
