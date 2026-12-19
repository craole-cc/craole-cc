---
id: phase-3
kind: parent
title: Phase 3 — Tests, DX and hardening
milestone: 3
labels: roadmap, hardening, tests, dx
---

## Goal

Turn the test suite into a real gate, harden the public write path and the `/admin` stub, and remove
the remaining performance and maintenance traps identified in the review.

## In scope

- Playwright wired into CI, after the suite is confirmed green locally.
- Contact endpoint hardening; guard or remove the public `/admin` stub.
- GitHub README fetching moved out of the request path.
- One shared Markdown → HTML + sanitise helper.
- A decided, documented formatting gate.
- Self-hosted, compressed hero and discipline imagery.

## Out of scope

- Feature work on the LMS analysis demo or the Lignum IQ product surfaces.
- Redesigns: this phase is about correctness, cost, and maintainability.

## Definition of done

- Every sub-issue closed or explicitly moved.
- CI runs the unit suite and the e2e suite.
- No request handler performs an outbound network fetch on the page-render path.

## Context

Each sub-issue carries the file-level detail and acceptance criteria. The phase index is
[`documentation/ROADMAP.md`](../ROADMAP.md).
