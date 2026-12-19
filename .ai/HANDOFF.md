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
  `documentation/roadmap/` (3 parents, 10 sub-issues); `scripts/roadmap-issues.py` applies them.
- Checklist dedupe in `README.md`, `CONTRIBUTING.md`, and `documentation/UPDATING_SITE.md`.
- Back-link rail in `style/base/_tokens.scss`; index/article alignment, `--spaced` cleanup in the two
  article navs, and an e2e assertion in `tests/specs/navigation.spec.ts`.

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
2. **Create the issue hierarchy** — `python3 scripts/roadmap-issues.py --dry-run`, then run it without
   `--dry-run`. It creates the three phase parents under milestones #1–#3, attaches the ten
   sub-issues, and regenerates the ROADMAP table. Re-run is safe.
3. **Close the Phase 1 parent** after #5 merges; there is no open Phase 1 work, and milestone #1 closes
   with it.
4. **Branch protection** — add the Playwright job to required checks when it lands (Phase 3 item). The
   integration token cannot change repository settings.
5. **Mark PR #5 ready** once `scripts/ci.sh` and the Playwright suite pass on a machine with the
   toolchain.

Note: GitHub reads issue and pull request templates from the **default branch**, so the new templates
only take effect after this PR merges to `main`.

## Verification actually run

- `sass style/main.scss` with Dart Sass 1.77.8: compiles with no warnings; computed paddings inspected
  in the output.
- `python3 scripts/roadmap-issues.py --dry-run`: parses all 13 files, correct order, milestones, and
  ROADMAP table.
- `python3 -m py_compile scripts/roadmap-issues.py`; issue forms structure-checked against the issue
  form schema.
- **Not available in this sandbox:** `nix`, the Rust toolchain, and Playwright browsers. `cargo check`,
  clippy, `scripts/ci.sh`, and the new e2e assertion were **not** executed.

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

Enable Issues, run the script, then verify with `nix develop --command bash scripts/ci.sh` and
`pnpm --filter end2end test`, mark #5 ready, and merge.
