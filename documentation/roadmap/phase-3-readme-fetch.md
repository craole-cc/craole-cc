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

## Delivered (partly)

The request path is clear: `get_project_by_slug` reads only the stored `readme_html`, so a page
render makes no outbound request. A project whose README has never been stored asks for it from the
client after the page is up — `fetch_project_readme` (`#[server]`) fetches from GitHub, stores the
result and returns it. The detail page also renders on the server now, which it could not do while
the fetch lived in the GET.

A second bug fell out of this: `update_readme.sql` is `SET readme_html = ? WHERE id = ?`, and the old
call passed the id first. Every fetch therefore updated zero rows — silently, because the `Err` was
dropped — so the README was re-fetched from GitHub on every visit. The arguments are now in the
query's order.

Still open on this issue: there is no refresh. A stored README is served forever, and a project with
no stored README pays one GitHub round trip (10 s timeout) on the first visit after it renders. A
TTL or a content-sync step is the remaining work, so the item stays open.
