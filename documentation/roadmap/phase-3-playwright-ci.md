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

## Current state (2026-12-19)

Full suite on `arena/d9a2f2a5-craole-cc`: **33 passed, 5 failed**. Each failure is traced, and the
fix is on the branch — re-run before wiring CI:

| Failure | Cause | Fix on the branch |
| --- | --- | --- |
| `accessibility.spec.ts` main landmark | two `<main>` elements: the page landmark in `app/src/base/index.rs` plus a second one in `app/src/pages/home/view.rs` | code — home renders `<div class="readable">`; the spec now asserts exactly one `<main>` |
| `accessibility.spec.ts` nav landmark | two legitimate navs (primary + footer), strict-mode violation | spec scopes to `getByRole("navigation", { name: "Primary" })` |
| `footer.spec.ts` facet links | stale `.footer__facet` selector; the footer renders `footer__pages` / `footer__page` | fixture key renamed to `footerPageLink` |
| `foundation.spec.ts` console errors | dev-only Leptos hot-reload socket (`ws://127.0.0.1:3006/live_reload`) refused | spec filters websocket/hot-reload noise |
| `navigation.spec.ts` logo mark | light and dark variants both ship, and from the `sm` breakpoint up the lockup replaces the mark, so no mark is displayed on desktop | spec counts marks *and* lockups and asserts exactly one brand image is displayed |

A later run against all three browsers produced 36 passed / 78 failed: 76 were `browserType.launch`
failures (firefox and webkit lack system libraries on NixOS, and `playwright install --with-deps` is
not an option here), and the two chromium failures came from a stale dev server serving the pre-fix
build.

Two consequences are on the branch:

- **Browser matrix:** `tests/playwright.config.ts` runs chromium by default and adds firefox/webkit
  only when `E2E_ALL_BROWSERS=1` (set by `--browser firefox,webkit`). The CI stage should keep the
  same default; the extra browsers need a runner that installs their libraries.
- **Server ownership:** `E2E_FRESH_SERVER=1` (set by `cargo xtask test --e2e`) makes Playwright start
  its own server instead of reusing one, so a stale build cannot produce a phantom failure again.

Re-run with `mc test --e2e`; the report lands in `.ai/test-reports/latest.md`.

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
