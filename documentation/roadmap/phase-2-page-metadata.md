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

- [x] Each route sets a specific title, for example `Dev — Craole-CC`, `Log — Craole-CC`,
      and `{title} — Craole-CC` for details and posts.
- [x] Each route sets a meta description (page-specific where content exists, a sensible default
      otherwise).
- [x] Unknown routes render a styled not-found view inside the normal layout, with a back link home
      and a way into Dev/Art/Log.
- [x] If the backend can return a 404 status for unknown routes without breaking client-side routing,
      it does; otherwise the limitation is documented in the PR.
- [x] The footer keeps a single `h2` for Contact and each page keeps exactly one `h1`.

## Verification

- `nix develop --command bash scripts/ci.sh`
- Visit every route and `/definitely-missing`; check the tab title, `meta[name=description]`, and the
  rendered 404.

## Context

Part of the Phase 2 parent. The footer `h1 → h2` change already landed in Phase 1.

## Delivered

- `SiteHead` (`app/src/components/meta.rs`) declares the `<title>` and `meta[name=description]` for
  one page; `page_title()` formats the `Page · Craole.CC` signature in one place. Home names the
  site, sections name themselves, and a post, project or artwork is titled with its own title and
  described by its own excerpt/summary.
- The shell's single `<Title>` and its static description are gone (`app/src/base/index.rs`); both
  copies would otherwise compete with the page's, and the shell's is the one a crawler reads.
- `NotFound` (`app/src/pages/not_found.rs`) replaces the bare fallback string: one `h1`, the site
  layout, a link home and links into Dev/Art/Log, with its own title and description.
- `tests/specs/metadata.spec.ts` asserts a per-route title and description, that a document has
  exactly one of each, that an article is titled with the article, and that an unknown address
  reaches the 404 view and back out again.

Status codes: unknown paths already answered `404` through the framework's fallback handler, so the
"second copy of the route table" worry that was written here first was both wrong and unnecessary.
The real gap was a valid URL shape with a missing record, which rendered "Post Not Found" with a
`200`. Fixed in the same PR: detail routes render in one sweep (`SsrMode::Async`) and their
not-found branch calls `mark_not_found()` (`app/src/base/status.rs`), which sets the status through
`ResponseOptions` before the response headers are written.
