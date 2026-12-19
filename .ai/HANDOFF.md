# Handoff

**Updated:** 2026-12-19
**Branch:** `arena/d9a2f2a5-craole-cc`
**Pull request:** [#5](https://github.com/craole-cc/craole-cc/pull/5) (draft)

The baton between sessions. Rewrite this file — do not append history: that belongs to the PR and
`CHANGELOG.md`. The ownership map for every other document is in
[`AGENTS.md`](../AGENTS.md#6-documentation-ownership).

## State

The GitHub-native workflow migration and the back-link alignment fix are committed and pushed onto the
draft PR above. Nothing is merged; `main` is untouched.

On this branch:

- `AGENTS.md` — branching, labels, issue hierarchy, PR rules, definition of done, docs ownership.
- `.github/pull_request_template.md` and `.github/ISSUE_TEMPLATE/` (task, bug, phase parent, config).
- `documentation/ROADMAP.md` rewritten as a milestone/parent index; issue definitions in
  `documentation/roadmap/` (3 parents, 10 sub-issues); `cargo xtask roadmap-issues` applies them
  (Rust crate `xtask/`, replacing the earlier Python script — Python is banned repo-wide).
- Checklist dedupe in `README.md`, `CONTRIBUTING.md`, and `documentation/UPDATING_SITE.md`.
- Back-link rail in `style/base/_tokens.scss`; index/article alignment, `--spaced` cleanup in the two
  article navs, and an e2e assertion in `tests/specs/navigation.spec.ts`.
- `cargo xtask test` / `mc test` — one runner for the whole test gate, with stage flags
  (`--build`, `--xtask`, `--e2e`, `--content`, `--ci`) and a report exported to
  `.ai/test-reports/latest.md` by default. Playwright now defaults to chromium and refuses to test a
  server it did not start.

## Blocked

**GitHub Issues is disabled** on `craole-cc/craole-cc` (`hasIssuesEnabled = false`). Verified from
this session:

- `POST /repos/craole-cc/craole-cc/issues` → `410 Gone` ("Issues has been disabled in this
  repository")
- `PATCH /repos/craole-cc/craole-cc {has_issues: true}` → `403 Resource not accessible by integration`

No parent issues or sub-issues exist yet. Labels (`roadmap`, `task`, `ux`, `dx`, `tests`,
`hardening`) were created successfully, and milestones #1–#3 already existed.

## Manual toggles (owner)

1. **Enable Issues** — Settings → General → Features → Issues.
2. **Create the issue hierarchy** — `cargo xtask roadmap-issues --dry-run`, then run it without
   `--dry-run`. It creates the three phase parents under milestones #1–#3,
   attaches the ten sub-issues, and regenerates the ROADMAP table. Re-run is safe.
3. **Close the Phase 1 parent** after #5 merges; there is no open Phase 1 work, and milestone #1 closes
   with it.
4. **Branch protection** — add the Playwright job to required checks when it lands (Phase 3 item). The
   integration token cannot change repository settings.
5. **Mark PR #5 ready** — the Rust/CI job is green; run `pnpm --filter end2end test` first, since the
   rail assertion has not been executed anywhere yet.

Note: GitHub reads issue and pull request templates from the **default branch**, so the new templates
only take effect after this PR merges to `main`.

## Verification actually run

- **GitHub Actions `Rust workspace` job: green** on the current head (9m, run
  [50430423048](https://github.com/craole-cc/craole-cc/actions/runs/50430423048) on `e957cf3`, which
  compiles and lints the new `cargo xtask test`), and earlier on `2b0dd53` (run 50424538061) and
  `575cd52` (run 50419162054). That
  job runs the Nix dev shell and `scripts/ci.sh` end to end: content validation, static export,
  `cargo leptos build` (including the Sass bundle), SQLx metadata check, `cargo check`, clippy with
  `-D warnings`, and the workspace tests.
- `sass style/main.scss` with Dart Sass 1.77.8: compiles with no warnings; computed paddings inspected
  in the output.
- `cargo xtask roadmap-issues` is covered by unit tests in `xtask/src/main.rs` (manifest parse,
  parent-before-child ordering, index table shape, front-matter fields); `cargo test` in CI runs them
  against the real `documentation/roadmap/` files. The `--dry-run` output was **not** executed in the
  authoring sandbox (no cargo there) — the owner runs it once Issues is enabled.
- Issue forms structure-checked against the issue form schema.

Owner-verified on their machine (2026-12-19), branch as pushed:

- `cargo run -p content -- sync-db . sqlite://database/data/portfolio.db` →
  `projects=12 posts=7 media=20`; `sqlite3` confirms 12 projects and 7 posts.
- Playwright, chromium only: **33 passed, 5 failed** — see the known-failure list below.
- Playwright, all three browsers (a later run): **36 passed, 78 failed**. 76 of those are
  `browserType.launch` — firefox and webkit are missing system libraries on NixOS. The two chromium
  failures were a stale server still serving the pre-fix `<main>`, which is why the browser matrix is
  now chromium-only and the suite insists on its own server.
- Rail position confirmed fixed on the index pages and articles.

### Known Playwright failures (5) — all recorded in the Phase 3 `playwright-ci` issue

| Spec | Cause | Owner |
| --- | --- | --- |
| `accessibility.spec.ts:4` main landmark | two `<main>`: `app/src/base/index.rs:14` and `app/src/pages/home/view.rs:9` | **code fix** — home should use a `<div class="readable">` |
| `accessibility.spec.ts:8` nav landmark | two legit navs (`#primary-nav`, `footer.footer__pages`) | test — scope to the primary nav |
| `footer.spec.ts:27` facet links | stale selector `.footer__facet`; footer renders `footer__pages`/`footer__page` | test — `tests/fixtures/base.ts` |
| `foundation.spec.ts:18` console errors | dev-only Leptos client error: ws `127.0.0.1:3006/live_reload` refused | test — ignore socket noise |
| `navigation.spec.ts:11` logo mark | two theme-swapped logo images match strictly | test — assert the visible brand image |

All five are fixed on the branch (one code change, four spec/fixture repairs). The results are also
recorded in `documentation/roadmap/phase-3-playwright-ci.md`.

### `mc test --e2e` — 38/38 pass (2026-12-19)

Run through the new runner (chromium, its own fresh server, 2m13s). The single remaining failure was
`navigation.spec.ts:11 logo mark is visible`: from the `sm` breakpoint up, `style/components/header/
_logo.scss` hides `.site-nav__logo-mark` entirely and shows `.site-nav__logo-lockup` instead, so the
count of visible *marks* on a desktop viewport is legitimately zero. The spec asserted one visible
mark. It now counts `.site-nav__logo-mark, .site-nav__logo-lockup` (the `SEL.navLogoImage` fixture
key) and asserts exactly one brand image. Everything else — the single `<main>`, the footer links,
the console filter, the back-link rail — passed.

Two runner fixes came out of that run:

- `PLAYWRIGHT_HTML_OPEN=never` is now set for the e2e stage: with `open: "on-failure"` the HTML
  reporter blocked the stage (and swallowed the report) until it was interrupted.
- The report is written after **every** stage, so an interrupted run still leaves what it reached.

The follow-up runs through the runner passed **38/38** twice (chromium, ~91s). The whole suite —
landmarks, footer links, console filter, back-link rail, theme, responsive — is green.

The report travels with the branch: the runner commits and pushes `.ai/test-reports/latest.md` on its
own (never from `main`), confirmed end to end — the owner's `--reuse-server` run published
`a4beee0 test: record run 20261219T034638Z (pass)`.

Before that, an occupied port 3005 stopped the run with instructions; it now asks instead
(`[k]` kill, `[r]` reuse, `[n]` stop), with `--kill-port` / `--reuse-server` answering in advance and
no killing at all when stdin is not a terminal.

### Deploy gate

`main` now has three jobs in `.github/workflows/ci.yml`: `rust` (hosted, clippy + tests), `e2e`
(self-hosted theoracle, `--content --build --e2e --no-publish`), and `deploy`, which needs both.

CI never touches port 3005. The runner account cannot kill — or even see, through `lsof` — a dev
server started by the desktop user, so the job sets `E2E_PORT=3105` and
`E2E_SERVER_CMD="cargo leptos serve"`: its own port, serving the build it just made, with no watcher
and no reload socket. `backend/src/main.rs` honours `PORT` for exactly this reason. A local run still
defaults to 3005 and `cargo leptos watch`.

### Operational notes (owner runs, 2026-12-19)

- The Playwright server timeout is 10 minutes and `E2E_SERVER_TIMEOUT=<ms>` overrides it. A toolchain
  bump rebuilds every dependency, and a cold `cargo leptos watch` blew past the old 180 s cap; run
  `mc test --build` once after a toolchain change to warm the target directory.
- Publishing the report needs push access. A rejected push keeps the commit local and ends the run
  with `the commit is in place but pushing … failed`; fix it with `gh auth setup-git`, then push.
- `pnpm install` can bump `@playwright/test`, after which every spec fails at launch with
  `Executable doesn't exist … chrome-headless-shell`. Fix with `pnpm exec playwright install chromium`
  (never `--with-deps` on NixOS). The runner now detects that case and prints the fix instead of
  leaving 38 identical launch errors.
- The busy-port question uses gum when it is on PATH, reading from `/dev/tty` with the menu on
  stderr. `--kill-port` / `--reuse-server` skip it entirely.

## Decisions

- **Roadmap shape:** one parent per phase; sub-issues only for open work. Delivered Phase 1 work is
  recorded in the parent body and `CHANGELOG.md` instead of synthetic closed issues.
- **Dependencies:** none of the open items block another. Playwright's prerequisite (green suite)
  lives inside its own issue rather than as a separate blocking edge.
- **Back-link rail:** 96 px — `size(header)` (64) plus `$back-link-rail` (32), the offset two of the
  three article pages already used. The roomier 128 px index rhythm was the other option; switching is
  a one-line change to `$back-link-rail` plus removing the article nav padding.
- **Art detail overlay** now aligns to the readable column horizontally; the photograph stays
  full-bleed.

## Next step

1. Enable Issues, run `cargo xtask roadmap-issues`, commit the regenerated ROADMAP table.
2. Mark PR #5 ready and merge (merge commit), then close the Phase 1 parent.
