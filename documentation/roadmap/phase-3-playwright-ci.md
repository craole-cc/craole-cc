---
id: phase-3-playwright-ci
kind: sub
title: Run the Playwright suite in CI
parent: phase-3
labels: roadmap, tests
order: 10
---

## Problem

`.github/workflows/ci.yml` and `scripts/ci.sh` never run the Playwright suite in `tests/`.

The selector, base-URL, working-directory, and port problems were fixed in Phase 1, but the suite has
not been confirmed green locally since (noted in PR #4). Wiring a red suite into CI would block every
merge, so the suite must be verified first.

## Scope

- `.github/workflows/ci.yml` (a Playwright job or stage)
- `scripts/ci.sh` only if the local gate should run e2e too (decide and document)
- `tests/` for any remaining selector drift

Out of scope: new test coverage beyond making the existing specs pass.

## Prerequisite

Run the suite locally against a dev server on the configured port and fix what fails **before**
adding the CI stage. Record the result in the PR.

## Acceptance criteria

- [ ] `pnpm --filter end2end test` passes locally against `cargo leptos watch` on the default port.
- [ ] CI installs browsers, builds the site, and runs the suite in a job that reports failures.
- [ ] The job is bounded: browsers cached or installed with `--with-deps`, server start timeout and
      traces/screenshots uploaded as artifacts on failure.
- [ ] The e2e job is listed as a requirement for merging (report the branch-protection change if the
      token cannot make it).

## Verification

- `nix develop --command bash scripts/ci.sh`
- `pnpm --filter end2end test`
- A pull request that shows the e2e job passing, and a deliberately broken selector proving it fails.

## Context

Part of the Phase 3 parent. Config: `tests/playwright.config.ts` (port 3005, `cwd: ".."`).
