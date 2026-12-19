---
id: phase-3-hero-assets
kind: sub
title: Self-host compressed hero and discipline imagery
parent: phase-3
labels: roadmap, ux
order: 60
---

## Problem

The home page hero hotlinks remote Unsplash sources and loads up to 14 slides at 1920 px wide. That
costs a third-party round trip per slide, leaks visitor requests to Unsplash, and makes the first
paint depend on an external CDN.

## Scope

- `app/src/pages/home/hero.rs` and `app/src/pages/home/disciplines.rs`
- `assets/media/` (source images) and any build step that produces compressed derivatives
- `documentation/UPDATING_SITE.md` if image handling rules change

Out of scope: redesigning the hero or disciplines sections.

## Acceptance criteria

- [ ] Hero and discipline images are served from `assets/`, not Unsplash.
- [ ] Derivatives are compressed (AVIF/WebP with fallback), correctly sized, and declare
      `width`/`height` to avoid layout shift.
- [ ] Slides that are not visible are not eagerly fetched (`loading="lazy"` or equivalent), and the
      first slide is prioritised.
- [ ] Attribution for the original photographs is preserved where the licence requires it.
- [ ] Mobile payload for the hero drops measurably (record before/after transfer size).

## Verification

- `nix develop --command bash scripts/ci.sh`
- Lighthouse or devtools network panel on `/` at 375 px and 1280 px: no `images.unsplash.com`
  requests, transfer size reduced.

## Context

Part of the Phase 3 parent. Existing assets live under `assets/media/`; content references are
validated by the `content` crate.
