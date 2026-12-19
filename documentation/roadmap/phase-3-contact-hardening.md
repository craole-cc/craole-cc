---
id: phase-3-contact-hardening
kind: sub
title: Harden the contact endpoint and guard the public /admin route
parent: phase-3
labels: roadmap, hardening
order: 20
---

## Problem

`app/src/database/contact.rs` returns raw database errors to the client, accepts unlimited
submissions, and validates email loosely. Separately, `/admin` is a public stub route
(`app/src/base/index.rs`) wired to an unauthenticated placeholder view; `backend/src/main.rs` carries
a commented-out auth plan.

## Scope

- `app/src/database/contact.rs` and the contact form's error handling
- `app/src/base/index.rs`, `backend/src/main.rs`, `app/src/pages/admin/` for the `/admin` stub

Out of scope: building a real admin product or authentication system.

## Acceptance criteria

- [ ] Client errors are generic ("Could not send right now, please try again"); the sqlx error is
      logged server-side with enough context to debug.
- [ ] Submissions are rate limited (per IP and/or per session) with a clear client message and a
      bounded table growth story.
- [ ] Email validation rejects malformed addresses beyond a substring check, and field lengths are
      bounded server-side.
- [ ] `/admin` is either removed or returns 404/401 until authentication exists; no public stub page
      remains.
- [ ] Tests or a documented manual check cover the rejection paths.

## Verification

- `nix develop --command bash scripts/ci.sh`
- Submit the form successfully, then with a malformed email, an oversized body, and repeated rapid
  posts; inspect the server log for the logged error and the rate-limit response.
- `curl -i http://127.0.0.1:3005/admin` shows the guarded response.

## Context

Part of the Phase 3 parent.
