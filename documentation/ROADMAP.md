# Roadmap

Work on this repository is tracked in **GitHub issues**, not in Markdown checklists. Each phase is one
**parent issue**; every unit of work is a **sub-issue** beneath it. Phases map to milestones #1–#3 on
`craole-cc/craole-cc`.

This file is the index: goals, delivered references, and links. The task list is the parent issue's
sub-issue list, and the definitions behind those issues live in [`roadmap/`](./roadmap/). If a task
list ever appears here again, it has drifted — delete it and link the issue.

**Imported 2026-12-19.** Issues are enabled and the roadmap lives in the tracker: three parents
(#49–#51) with ten sub-issues, attached through GitHub's own sub-issue relation rather than a
Markdown checklist.

To re-import, or to pick up a new `documentation/roadmap/*.md` file:

```sh
scripts/roadmap-issues.sh --dry-run      # print the plan, create nothing
scripts/roadmap-issues.sh                # create what is missing, attach it to its parent
scripts/roadmap-issues.sh --refresh-docs # and rewrite the table below
```

It reads the front matter as the source of truth, matches existing issues on their exact title so a
second run is a no-op, puts each phase on its milestone, and asks a child for its parent before
attaching it rather than taking a 422 for an answer. `--refresh-docs` only rewrites the rows between
`roadmap:index:begin` and `roadmap:index:end`, so the surrounding prose stays hand-written.

<!-- roadmap:index:begin -->
| Phase | Milestone | Parent issue | Open sub-issues |
| --- | --- | --- | --- |
| Phase 1 — Homepage and navigation polish | [#1](https://github.com/craole-cc/craole-cc/milestone/1) | [#49](https://github.com/craole-cc/craole-cc/issues/49) | 0 |
| Phase 2 — Correctness and UX states | [#2](https://github.com/craole-cc/craole-cc/milestone/2) | [#50](https://github.com/craole-cc/craole-cc/issues/50) | 3 |
| Phase 3 — Tests, DX and hardening | [#3](https://github.com/craole-cc/craole-cc/milestone/3) | [#51](https://github.com/craole-cc/craole-cc/issues/51) | 4 |
<!-- roadmap:index:end -->

## Phase 1 — Homepage and navigation polish

**Milestone:** [#1](https://github.com/craole-cc/craole-cc/milestone/1)

Goal: the owner-requested homepage and navigation polish — one shared back link, no boxed "Areas"
cards, an in-place contact flow, and a scroll hint that fades once scrolling starts.

Delivered in PR [#4](https://github.com/craole-cc/craole-cc/pull/4) and the back-link rail PR
[#5](https://github.com/craole-cc/craole-cc/pull/5). Parent [#49](https://github.com/craole-cc/craole-cc/issues/49)
and its milestone are closed — nothing here is outstanding.

Phase 1 is the phase this file exists to keep honest: it was written as a checklist, shipped, and the
checklist stayed behind. Its four units are facts about the code now, so the section records where
they landed rather than what remains.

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
