---
id: phase-3-markdown-dedupe
kind: sub
title: Dedupe the Markdown to HTML and sanitise implementations
parent: phase-3
labels: roadmap, dx
order: 40
---

## Problem

Two near-identical pipelines exist:

- `app/src/pages/log/utils.rs` — `pulldown-cmark` options, table/heading extensions, ammonia
  allowlist, `UrlRelative::PassThrough` for post bodies.
- `app/src/database/projects.rs` — a second copy for README HTML, with a different ammonia tag set
  and `src` rewriting for relative images.

The duplicated allowlists drift, and only the post path currently has unit tests.

## Scope

- One shared helper (for example `app/src/utils/markdown.rs` or similar) exporting parse + sanitise
  with an explicit allowlist parameter
- Both call sites migrated
- Unit tests for the shared helper's happy and hostile paths

Out of scope: changing how content is stored, or the rendered design of posts and READMEs.

## Acceptance criteria

- [ ] Exactly one place constructs `ammonia::Builder` and one place runs `pulldown-cmark`.
- [ ] Post rendering and README rendering keep their current allowlists (image tags, relative URL
      handling, `src` rewriting) through explicit options, not copy-paste.
- [ ] Unit tests cover script stripping, `javascript:` URLs, relative links, images, tables, and
      headings.
- [ ] No visible change to existing posts or READMEs.

## Verification

- `nix develop --command bash scripts/ci.sh`
- Compare a post page and a project README before and after (markup diff or screenshots).

## Context

Part of the Phase 3 parent. Phase 1 already added the first unit tests for the log helpers.
