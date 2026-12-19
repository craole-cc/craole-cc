---
id: phase-3-format-gate
kind: sub
title: Decide and document the formatting gate
parent: phase-3
labels: roadmap, dx
order: 50
---

## Problem

`scripts/ci.sh` skips `cargo fmt --check` unless `STRICT_FORMAT=1`, because the tree is not
rustfmt-clean. `.treefmt.toml` configures leptosfmt, rustfmt, shellcheck, shfmt, taplo, deno, and
actionlint, but the gate never enforces them. Contributors cannot tell whether formatting is a
requirement or a preference.

## Scope

- `scripts/ci.sh`, `CONTRIBUTING.md`, and `AGENTS.md` (one decision, one owner document)
- Formatting config only if a rule genuinely needs changing

Out of scope: unrelated refactors performed while reformatting.

## Options

1. **Enforce:** format the tree once (separate, reviewable commit), make the check unconditional, and
    document the local command.
2. **Opt-in forever:** keep the switch, and state plainly in `CONTRIBUTING.md` that formatting is a
    review preference and not a gate.

Pick one and record it. If enforcing, format in a dedicated commit so behavioural diffs stay
reviewable, and confirm `strategy = "..."`-style churn in `rustfmt.toml` is acceptable.

## Acceptance criteria

- [ ] The decision is recorded in `AGENTS.md` (§ Verify) and `CONTRIBUTING.md` (quality gate).
- [ ] `scripts/ci.sh` matches the decision.
- [ ] `STRICT_FORMAT=1` either disappears or still works as documented.
- [ ] A clean checkout passes the documented command locally.

## Verification

- `nix develop --command bash scripts/ci.sh`
- `STRICT_FORMAT=1 nix develop --command bash scripts/ci.sh` (while it exists)

## Context

Part of the Phase 3 parent.
