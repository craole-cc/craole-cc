# Roadmap

Work on this repository is tracked in **GitHub issues**, not in Markdown checklists. Each phase is one
**parent issue**; every unit of work is a **sub-issue** beneath it. Phases map to milestones #1–#3 on
`craole-cc/craole-cc`.

This file is the index: goals, delivered references, and links. The task list is the parent issue's
sub-issue list, and the definitions behind those issues live in [`roadmap/`](./roadmap/). If a task
list ever appears here again, it has drifted — delete it and link the issue.

> **Staged, not published (2026-12-19).** GitHub Issues is currently disabled on this repository
> (`has_issues = false`), so the parent issues and sub-issues below are defined but not yet created.
> Enable **Settings → General → Features → Issues**, then run:
>
> ```sh
> cargo xtask roadmap-issues --dry-run   # preview what will be created
> cargo xtask roadmap-issues             # create parents, then sub-issues
> ```
>
> `roadmap-issues` lives in the `xtask` crate (no Python anywhere in this repository), is idempotent
> (it matches on exact titles), attaches each sub-issue to its parent, and refreshes the table below.
> Current state and outstanding manual steps are recorded in
> [`.ai/HANDOFF.md`](../.ai/HANDOFF.md).

<!-- roadmap:index:begin -->
| Phase | Milestone | Parent issue | Open sub-issues |
| --- | --- | --- | --- |
| Phase 1 — Homepage and navigation polish | [#1](https://github.com/craole-cc/craole-cc/milestone/1) | pending (`phase-1`) | 0 |
| Phase 2 — Correctness and UX states | [#2](https://github.com/craole-cc/craole-cc/milestone/2) | pending (`phase-2`) | 4 |
| Phase 3 — Tests, DX and hardening | [#3](https://github.com/craole-cc/craole-cc/milestone/3) | pending (`phase-3`) | 6 |
<!-- roadmap:index:end -->

## Phase 1 — Homepage and navigation polish

**Milestone:** [#1](https://github.com/craole-cc/craole-cc/milestone/1)

Goal: the owner-requested homepage and navigation polish — one shared back link, no boxed "Areas"
cards, an in-place contact flow, and a scroll hint that fades once scrolling starts.

Delivered in PR [#4](https://github.com/craole-cc/craole-cc/pull/4) and the back-link rail PR
[#5](https://github.com/craole-cc/craole-cc/pull/5). There is no open work: close the parent issue when
#5 merges, then close the milestone.

## Phase 2 — Correctness and UX states

**Milestone:** [#2](https://github.com/craole-cc/craole-cc/milestone/2)

Goal: a slow or failing database must never look like an empty site, and client-side listeners and
timers must not leak between routes.

The sub-issues cover: real loading and error states on Dev and Log, server errors no longer swallowed
by highlights and search, listener/interval cleanup on unmount, and per-page titles, descriptions,
and a styled 404.

## Phase 3 — Tests, DX and hardening

**Milestone:** [#3](https://github.com/craole-cc/craole-cc/milestone/3)

Goal: make the test suite a real gate, harden the public write path and the `/admin` stub, and remove
the remaining performance and maintenance traps.

The sub-issues cover: Playwright in CI, contact endpoint hardening plus the `/admin` guard, GitHub
README fetching out of the request path, one shared Markdown/sanitise helper, the formatting-gate
decision, and self-hosted hero imagery.

## Dependencies

Only real dependencies are recorded. An item is blocked when it cannot start until another item
lands; phase numbers are not a dependency.

No open item currently blocks another, so any sub-issue can start. The Playwright item carries its
prerequisite inside its own issue (confirm the suite is green locally before adding the CI stage)
rather than as a separate blocking edge.

When a real dependency appears, write `Blocked by #N` in the sub-issue body and add GitHub's
"blocked by" relationship. Do not add phase-level ordering to make the roadmap look sequential.

## Maintaining this index

- **New work:** add `documentation/roadmap/<id>.md`, run `cargo xtask roadmap-issues`, commit the
  manifest with the change.
- **Finished work:** close the sub-issue from the pull request (`Closes #N`), update `CHANGELOG.md`.
  Touch this file only when a phase goal, phase list, or dependency changes.
- **Never** restate task lists here, in `CONTRIBUTING.md`, or in `.ai/HANDOFF.md` — link the issue.
