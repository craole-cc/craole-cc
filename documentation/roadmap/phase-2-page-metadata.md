---
id: phase-2-page-metadata
kind: sub
title: Per-page titles, meta descriptions, and a styled 404
parent: phase-2
labels: roadmap, ux
order: 40
---

## Problem

`app/src/base/index.rs` sets a single `<Title text="Craole-CC" />` for every route, there are no
per-page descriptions, and unknown URLs fall through to a bare
`<Routes fallback=|| "Page not found.">` string with no navigation back into the site.

## Scope

- `app/src/base/index.rs` (routes, title, fallback view)
- Page components that need to supply a title/description
- A small 404 view consistent with existing empty states

Out of scope: Open Graph images, sitemap generation, and structured data.

## Acceptance criteria

- [ ] Each route sets a specific title, for example `Dev — Craole-CC`, `Log — Craole-CC`,
      and `{title} — Craole-CC` for details and posts.
- [ ] Each route sets a meta description (page-specific where content exists, a sensible default
      otherwise).
- [ ] Unknown routes render a styled not-found view inside the normal layout, with a back link home
      and a way into Dev/Art/Log.
- [ ] If the backend can return a 404 status for unknown routes without breaking client-side routing,
      it does; otherwise the limitation is documented in the PR.
- [ ] The footer keeps a single `h2` for Contact and each page keeps exactly one `h1`.

## Verification

- `nix develop --command bash scripts/ci.sh`
- Visit every route and `/definitely-missing`; check the tab title, `meta[name=description]`, and the
  rendered 404.

## Context

Part of the Phase 2 parent. The footer `h1 → h2` change already landed in Phase 1.
