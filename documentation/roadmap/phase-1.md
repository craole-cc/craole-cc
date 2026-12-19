---
id: phase-1
kind: parent
title: Phase 1 — Homepage and navigation polish
milestone: 1
labels: roadmap, ux
---

## Goal

Land the owner-requested homepage and navigation polish from the 2026-12 repository review: one
shared back link, fewer boxed sections on the home page, an in-place contact flow, and a scroll hint
that disappears once the visitor starts scrolling.

## Delivered

- Shared `BackLink` component (`app/src/components/buttons/back_link.rs`) linking the Dev, Art, and Log
  index pages home, and every detail/article page back to its section — PR #4.
- Boxed "Areas" cards and the interim "Explore the work" invite band removed from the home page — PR
  #4.
- Contact nav scrolls to the footer form in place; typed fields persist in `sessionStorage` until sent
  — PR #4.
- Higher-contrast, focusable scroll hint that fades on first scroll — PR #4.
- E2E coverage for the scroll fade and the section back links — PR #4.
- Back-link rail alignment between section index pages and article pages, including the art detail
  overlay, with an e2e assertion — PR #5.

## Status

No open work. Close this parent once the back-link rail PR (#5) is merged, then close milestone #1.
