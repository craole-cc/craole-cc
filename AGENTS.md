# AGENTS.md

Working agreement for AI agents (and humans) contributing to `craole-cc`.

This repository is two things at once: the GitHub profile README shown at
[github.com/craole-cc](https://github.com/craole-cc), and the source of the
[craole.cc](https://craole.cc) portfolio site (Leptos + Axum + SQLite, with a Git-tracked content
fallback path).

This file owns **how work moves through the repository**. It deliberately does not repeat setup
steps or command lists — those have a single home, listed in
[§ Documentation ownership](#6-documentation-ownership). If you are about to write the same
instruction in a second file, link instead.

## 1. Non-negotiables

- **Content is authored in Git.** `content/assets/**` is the source of truth; SQLite is a migrated,
  derived index. Never add or edit content through `database/migrations/*.sql`, and never touch
  `/var/lib/craole-cc/portfolio.db` by hand.
- **Applied migrations are checksum-sensitive** (comments included). Fix schema mistakes with a new
  migration, never by editing an applied one.
- **Keep `.sqlx/` in sync** with every query, migration, or result-shape change, and commit the
  regenerated metadata.
- **Rust only — no Python anywhere in this repository.** A task that needs scripting becomes a
  `cargo xtask` subcommand in `xtask/` (run it as `cargo xtask <command>`), or a Rust binary under
  `scripts/`. Shell stays for CI glue. Do not add a `.py` file, a Python heredoc, or a `python3 -c`
  one-liner; port the existing ones instead of extending them.
- **Never commit** `database/data/**`, `.env`, `target/`, generated Playwright output, or secrets.
  Served files live under `assets/`; private or raw data never does.
- **Claims must be true.** The README, CV post, project copy, and captions describe real work. Do not
  invent metrics, employers, clients, or deployments.
- **Headings are Title Case, never sentence case or lowercase.** Capitalise every word except the
  small connectors (`a an and as at by for into in of on or the to via vs with`), which stay
  lowercase unless they open or close the heading; acronyms keep their capitals (`SSH`, `CLI`, `FAQ`,
  `README`); no trailing full stops. Applies to page headings, post and project titles, figure labels
  and empty states, in `content/` and in components. A command keeps its typed casing (`sshd`,
  `socat`) — put it in the sub-label, which is prose. See `documentation/brand.md`.
- **A push to `main` deploys production** (see
  [`documentation/UPDATING_SITE.md`](./documentation/UPDATING_SITE.md)). Treat `main` as a release
  branch, not scratch space. The deploy job waits on the Rust job *and* the Playwright browser
  suite, so a red spec blocks the release.

## 2. Repository map

| Path | What lives there |
| --- | --- |
| `app/` | Shared Leptos UI: routes, pages, components, theme, SQL query wrappers (`app/sql/`) |
| `backend/` | Axum entry point and database bootstrap |
| `frontend/` | WASM hydration entry point |
| `content/` | Content CLI and authored `content/assets/**`; `content/SCHEMA.md` is the field reference |
| `database/` | Durable migrations; the SQLite database file itself is generated and ignored |
| `assets/` | Publicly served images, audio, fonts, and icons |
| `style/` | SCSS design system and Tailwind input |
| `tests/` | Playwright end-to-end specs and fixtures |
| `xtask/` | `cargo xtask` maintenance commands (roadmap issues, self-hosted photographs, repo chores) — never Python |
| `scripts/` | Dev/CI helpers, including the quality gate |
| `documentation/` | Runbooks, the roadmap index, and `roadmap/` issue definitions |
| `.ai/` | Live session handoff state |

## 3. Set up, run, verify

Setup, ports, the SQLx workflow, and troubleshooting are owned by
[`CONTRIBUTING.md`](./CONTRIBUTING.md) — follow it instead of guessing:

- Fresh checkout and dev server: [CONTRIBUTING.md § Fresh Checkout Setup](./CONTRIBUTING.md#fresh-checkout-setup)
- SQLx metadata and offline builds: [CONTRIBUTING.md § Database and SQLx Workflow](./CONTRIBUTING.md#database-and-sqlx-workflow)
- Content authoring and publishing: [`documentation/UPDATING_SITE.md`](./documentation/UPDATING_SITE.md)

The quality gate is the script, not a hand-maintained list:

```sh
nix develop --command bash scripts/ci.sh
```

`STRICT_FORMAT=1` opts into the rustfmt/treefmt stage (the tree is not rustfmt-clean yet). Format
the files you touch; do not reformat unrelated code inside a behavioural change.

Local testing has one entry point, from the repository root — never `cd tests`:

```sh
mc test                  # build + Rust tests + Playwright (chromium); report in .ai/test-reports/latest.md
mc test --e2e            # browser suite only
mc test --build          # compile and check the artifacts
mc test --xtask          # Rust workspace tests only
mc test --pagespeed      # build + serve the release app, then Lighthouse both viewports
mc test --pagespeed --path /log/hello-craole-cc  # measure one route, not the root
cargo xtask test --help  # the same stages, plus --content, --ci, --pagespeed, --browser, --keep-going
```

Every run writes `.ai/test-reports/latest.md` (verdict, per-stage result, failing tests, log paths)
and `target/test-reports/<stamp>/*.log`. The summary is then committed and pushed to the current
branch on its own — only that file is staged — so another session reads the result from the diff
instead of a pasted terminal buffer. It is never published from `main`, because a push to `main`
deploys production; `--no-push`, `--no-publish`, and `--no-export` narrow that behaviour.

The e2e stage owns its server. If port 3005 is taken it asks — `gum choose` when gum is on PATH,
otherwise a plain prompt — with `[k]` kill, `[r]` reuse, `[n]` stop; `--kill-port` / `--reuse-server`
answer in advance. A non-interactive run never kills anything.
`mc serve` is `cargo xtask serve` and asks the same question before building: an occupied port costs
a prompt (`--kill-port` or `--restart` answers in advance), not a full build followed by a backtrace.
Keep dev-server logic in `xtask`, not `commands.sh`: that script is baked into a Nix store path at
shell entry, so edits to it are invisible until the devshell is rebuilt and re-entered.
Playwright is chromium-only here: firefox and webkit need system libraries this flake does not ship,
and `playwright install --with-deps` is banned on NixOS.

## 4. GitHub-native workflow

### Issues

- Roadmap work is tracked as GitHub issues, not as Markdown checklists. Each phase has one **parent
  issue**; every unit of work is a **sub-issue** beneath it. Phases map to milestones #1–#3.
- [`documentation/ROADMAP.md`](./documentation/ROADMAP.md) is the index: phase goals, milestone and
  parent-issue links. It must not grow a second task list.
- Issue and parent-issue definitions live in [`documentation/roadmap/`](./documentation/roadmap/).
  Apply them with `cargo xtask roadmap-issues` (`--dry-run` first). It is idempotent and safe to
  re-run.
- Link work in both directions: a PR that finishes an issue writes `Closes #123`; a PR that advances
  a parent writes `Part of #123`. Sub-issues are attached to their parent, not to a milestone of
  their own.
- Do not open placeholder issues for work already shipped in a PR or `CHANGELOG.md`.

### Branches and commits

- Branch from `main`: `feat/<slug>`, `fix/<slug>`, `docs/<slug>`, `chore/<slug>`. Agent sessions stay
  on the branch name they were given (`arena/<id>`) and never create a second one.
- Conventional commits in the imperative mood: `feat:`, `fix:`, `docs:`, `chore:`, `content:`,
  `test:`.
- Keep content, migrations, `.sqlx/` metadata, and the docs that own a changed fact in the same
  commit as the code they describe.

### Pull requests

- [`.github/pull_request_template.md`](./.github/pull_request_template.md) is the body contract:
  summary, linked issue, verification, deploy notes.
- Open early as a **Draft** while work is in progress; mark ready only when the gate is green.
- State the exact verification you ran and its result. "Should work" is not verification.
- One PR = one concern. If the diff grows a second concern, split it.
- Merge (merge commit, as previous phase PRs did) once review and checks pass, then delete the
  branch.

### Labels and milestones

- Milestones are phases: #1 Homepage/navigation, #2 Correctness/UX, #3 Tests/DX/hardening.
- Labels describe the kind of work: `roadmap`, `task`, `ux`, `dx`, `tests`, `hardening`, plus
  GitHub's built-ins (`bug`, `documentation`, `enhancement`, `good first issue`).
- A new roadmap item needs a file in `documentation/roadmap/`; touch `ROADMAP.md` only when a phase's
  goal changes, never to duplicate its tasks.

## 5. Definition of done

A change is done when:

1. behaviour matches the issue's acceptance criteria;
2. `scripts/ci.sh` passes, or the PR states exactly which stage is unavailable and why;
3. UI changes were checked at 375 px, 768 px, and 1280 px in both themes, with visible keyboard focus;
4. copy is accurate and every document that owns a changed fact was updated;
5. the PR links its issue and CI is green.

## 6. Documentation ownership

One fact, one home. A second document that needs the fact links to the owner.

| Fact | Owner |
| --- | --- |
| Toolchain setup, ports, SQLx, troubleshooting, PR quality gate | [`CONTRIBUTING.md`](./CONTRIBUTING.md) |
| Content authoring and production publishing | [`documentation/UPDATING_SITE.md`](./documentation/UPDATING_SITE.md) |
| Content field schema and validation rules | [`content/SCHEMA.md`](./content/SCHEMA.md) |
| Visual identity, fonts, logo suite | [`documentation/brand.md`](./documentation/brand.md) |
| Roadmap status, milestones, phase goals, issue links | [`documentation/ROADMAP.md`](./documentation/ROADMAP.md) |
| Issue and parent-issue definitions | [`documentation/roadmap/`](./documentation/roadmap/) |
| Released changes | [`CHANGELOG.md`](./CHANGELOG.md) |
| Agent working agreement | `AGENTS.md` (this file) |
| Live session state and handoff | [`.ai/HANDOFF.md`](./.ai/HANDOFF.md) |

## 7. Handoff

[`.ai/HANDOFF.md`](./.ai/HANDOFF.md) is the baton between sessions. At the end of a session, update:

- the branch and pull request the work lives on;
- what landed and what is still open;
- what is blocked, on what (missing permission, failing gate, owner decision);
- manual toggles or checks a human still has to perform;
- the verification actually run in this session;
- the next concrete step.

Keep it current instead of appending history — `CHANGELOG.md` and the PR record history.

## 8. Guardrails

- Do not force-push shared branches, rewrite `main`, or delete tags.
- Do not silently disable or alter CI checks, branch protection, or repository settings. If a setting
  is missing, report it in the handoff and PR instead of working around it.
- Prefer the smallest change that satisfies the issue: no drive-by refactors, renames, or formatting
  sweeps.
- Accessibility and weight are part of correctness: labels, focus rings, alt text, image payloads.
- When a request conflicts with these rules, say so and ask — do not quietly break the contract.
