# Handoff

**Updated:** 2026-12-19
**Main:** `0c48265` — green end to end and deployed
**Pull requests:** [#5](https://github.com/craole-cc/craole-cc/pull/5)–[#23](https://github.com/craole-cc/craole-cc/pull/23), all squash-merged

The baton between sessions. Rewrite this file — do not append history: that belongs to the PR and
`CHANGELOG.md`. The ownership map for every other document is in
[`AGENTS.md`](../AGENTS.md#6-documentation-ownership).

## State

Nothing is in flight. Every push to `main` builds, passes the browser suite, and deploys; the last
eighteen pull requests are in and production carries them.

What the site does now that it did not when this file was first written:

- **Performance.** `craole.cc` is under a 2.5 s LCP on desktop, and the hero went from 10.5 s to
  0.9 s on mobile (Lighthouse mobile 46 → 71, desktop 100).
- **Build identity.** The credit line names the commit the site was built from, stylesheet URLs carry
  the revision, and static assets are content-addressed through `hash.txt` — a deploy cannot serve a
  page against CSS from a different build.
- **Photographs are served from this origin.** Three groups, all fetched by
  `cargo xtask photos:fetch` (also `.github/workflows/fetch-photos.yml`, dispatched by hand):

  | group | directory | renditions | files | weight |
  | --- | --- | --- | --- | --- |
  | hero carousel | `assets/media/hero/` | 828, 1600 | 28 | 6.2 MB |
  | discipline cards | `assets/media/disciplines/` | 600, 1000 | 6 | 328 KB |
  | art gallery | `assets/media/art/` | 800, 1600 | 24 | 3.8 MB |

  The fetch is idempotent, prunes renditions that leave the manifest, and writes `SOURCES.md` beside
  each group. Cards declare their small rendition through `image-set`; the home grid asks for the 800
  px gallery rendition while the art pages keep 1600.
- **`Media::src` and `Media::thumbnail`** (`app/src/database/media.rs`) own how a content path becomes
  a URL and how a rendition is derived. Remote paths stay absolute; local ones get exactly one slash.
- **Random featured art.** The home page's "Featured art" group draws four tiles per render, chosen
  on the server so the serialised HTML and the hydrated view agree.
- **Content.** That Word is on the site, described from its README; LMS, gitsy, and say-data are
  archived; Advent of Code is planned. Statuses are a claim about reality: retired work is
  `archived` and sorts last, genuine future work is `planning`, and That Word and Lignum IQ rank above
  wallter.
- **Tests that catch invisible failures.** `tests/specs/home-media.spec.ts` asserts that every
  photograph the home page shows answers `200 image/jpeg`, that no image request leaves the origin,
  and that all four random art tiles decode; `hero-carousel.spec.ts` proves the carousel advances and
  names the slide state that stopped it; `contrast.spec.ts` measures WCAG AA in the browser for the
  footer's brand links, for the header's text against the background an audit actually computes, and
  for the rendered pixels over a deliberately white hero.

## CI

`.github/workflows/ci.yml` has three jobs:

| job | runner | when |
| --- | --- | --- |
| `rust` — "Rust workspace" | hosted `ubuntu-latest`, runs `scripts/ci.sh` | every push and PR |
| `e2e` — "Browser suite" | `[self-hosted, linux, ARM64, theoracle]` | every push and PR |
| `deploy` — "Deploy production" | same self-hosted runner, `needs: [rust, e2e]` | `push` to `main` only |

A push to `main` that fails the browser suite does not reach production. `fetch-photos.yml` fetches
photographs on dispatch; `release.yml` publishes on a `v*.*.*` tag; `uptime.yml` checks the public
endpoints every quarter hour from a **hosted** runner — a check on TheOracle would be down exactly when
TheOracle is — and writes a latency table to the run summary.

Two facts about the self-hosted path that cost real time to learn:

- **`/usr/local/sbin/craole-cc-deploy` is a root-owned copy, not a symlink into a runner-writable
  tree** — CI must not be able to install itself as root. The cost is that the copy does not update
  itself, so the deploy job diffs it against `scripts/deploy-production.sh` and fails in seconds,
  printing the `sudo install` command, instead of deploying with old rules. A stale copy once shipped
  a release without `hash.txt`, leaving every hashed asset a 404.
- **The deploy job verifies `https://craole.cc/` after installing**, so "deployed" means the public
  endpoint answered, not that a copy succeeded.

## Blocked

**GitHub Issues is still disabled** on `craole-cc/craole-cc` (`has_issues = false`, an integration
token gets `403` trying to change it). Milestones #1–#3 exist and hold no issues; there are no parent
issues and no sub-issues, so `cargo xtask roadmap-issues` has never been run against this repository.
Roadmap status therefore lives in [`documentation/ROADMAP.md`](../documentation/ROADMAP.md), and what
shipped lives in `CHANGELOG.md`.

**The roadmap is imported (2026-12-19).** Issues were enabled by the owner and
`scripts/roadmap-issues.sh` created the three phase parents (#49–#51) under milestones #1–#3 and
attached the ten sub-issues through GitHub's sub-issue relation. Three sub-issues closed immediately
because they were already delivered (#55 per-page metadata, #56 Playwright in CI, #61 hero assets),
and Phase 1's parent #49 and milestone #1 are closed with no sub-issues outstanding.

The importer is `scripts/roadmap-issues.sh`, not a `cargo xtask` subcommand — that promise was written
before the subcommand existed and never kept, so it is now a script that was actually run. It reads the
front matter as the source of truth, matches existing issues on exact titles (a second run is a no-op),
and `--refresh-docs` rewrites only the rows between the `roadmap:index` markers in `ROADMAP.md`.

## Open work

Nothing is queued or scheduled. These are the loose ends the last sessions left, in the order they
would bite:

- **Mobile TBT is 3.5–5 s.** The LCP work is done; total blocking time is what remains. Measure with
  `mc test --pagespeed`; it is the only open Lighthouse finding left, since both contrast audits are
  now fixed and guarded by `tests/specs/contrast.spec.ts`.
- **Deploy-script rollback safety.** The script itself needs another `sudo install` as root to take a
  change; until then a rollback path can only be reasoned about, not exercised.
- **`sot.craole.cc` is still unverified.** It resolves, and nobody has confirmed it is meant to
  render. `uptime.yml` now probes it and reports the status in the run summary without gating; read
  that table, and move the probe into the gated list once the answer is known.

## Verification actually run

- `main` run [51964007009](https://github.com/craole-cc/craole-cc/actions/runs/51964007009):
  Rust ✓ (fmt, clippy `-D warnings`, unit tests, sqlx check), **Browser suite ✓ 57 passed (2.2 m)**,
  **Deploy production ✓**.
- The browser suite is the gate, not a courtesy: it runs against its own port and its own server, and
  it has caught three real regressions during this work — a slide fade to a photograph that never
  arrived, a deploy-script copy that no longer matched the repo, and a random art tile rendering as
  `//host/…` (404).

## Decisions

- **Squash merges, conventional commit titles, one PR per request.** Every PR from #5 to #23 landed
  this way.
- **No Python, ever.** Repository tooling is `cargo xtask`; the one remaining `python3` call is inside
  `scripts/ci.sh` and predates the rule.
- **Anything repeatable belongs in `mc test --<stage>`**, not prose to copy: `mc test` from the repo
  root (never `cd tests`); stages include `--e2e`, `--build`, `--xtask`, `--pagespeed`, `--content`,
  `--ci`. Every run writes `.ai/test-reports/latest.md` and pushes it to the current branch — never
  from `main`, because a push to `main` deploys production.
- **No new SQL unless the offline cache can be regenerated.** `.sqlx/` is committed and CI runs
  `cargo sqlx prepare --check`; a new `query_file_as!` fails until `mise run db-prepare` runs against a
  real database. Shape the data in Rust instead — that is why the random draw is Fisher–Yates over
  `list_media` rather than `ORDER BY RANDOM()`.
- **Self-hosting over hotlinking.** The reasons are concrete: the CDN was unreachable from the
  development sandbox, so neither the tests nor the build could verify those bytes, and a hotlinked
  tile looks fine until the day it does not.
- **A random selection is not asserted in tests.** Four of fifteen can repeat by chance; what is
  asserted is the count and that whichever four are drawn render locally.
- **`onload` is not "can paint".** An `Image.onload` fires when the bytes are in, and a background set
  there can be assigned to an opaque element that has nothing to draw until the decoder finishes —
  which reads as a black hero between slides. Wait for `HtmlImageElement::decode()` before painting
  or before marking a slide ready.
- **A rollback nobody verified is not a recovery.** `deploy-production.sh` exits 1 when production
  is serving the previous release and 2 when it is serving nothing, and it waits for the unit to
  answer both `/` and `/dev` after restoring it. `fail()` therefore means "the old release is
  up", never "the box is down" — and the script is root-owned at
  `/usr/local/sbin/craole-cc-deploy`, so any change to it must be installed before the deploy job
  will accept a release (it diffs the two first).
- **An overlay belongs to the page, not to the component that opens it.** The header is `position:
  fixed` with a `z-index`, so it is a stacking context: anything rendered inside it can only stack
  against its siblings, and `backdrop-filter` (the scrolled state) additionally adopts fixed
  descendants and anchors them to the header's box. The palette therefore keeps its open flag in
  context (`SearchContext`), renders its trigger in the header, and mounts its overlay at the shell —
  with the header one layer *above* the dim, because the navigation is what the palette is for.
- **The bar's foreground is a token, not a per-element decision.** `--nav-fg` and `--nav-muted` on
  `.site-nav` answer for all four states it can be in (over a photograph, over the scrolled surface,
  over the light theme's frosted glass, over the search palette's dim layer). A new element in the
  bar inherits the right colour; it does not guess white. The glass's alpha is a *look* the owner keeps
  pushing down — 0.72 read as a grey slab over a dark slide, and 0.30 is too thin to be legal. The
  floor is set by pixels, not by the audit: the hero scrim darkens the top of even a white photograph
  to ~`#454545`, and 0.30 white over that leaves ink at 3.54:1 (`contrast.spec.ts` catches it). 0.45
  reads 5.3:1 there with 55% of the photograph coming through, and on dark slides — where no wash this
  thin carries ink — the bar's text and icons carry a light halo instead. The audit reads 18.7:1 at
  any of these alphas, because it resolves a fixed header against the *page* background and cannot see
  a background-image: that is the blind spot that made white-on-transparent fail, so trust the rendered
  pixels here and not the audit. Anything muter than `--color-text` cannot be used over the glass.
  Because the properties switch instantly while
  the *surface* transitions over `duration(xslow)`, anything that flips `data-theme` and then measures must
  wait out that transition — measured inside it, the bar is white text on the previous theme's glass.
- **A crossfade of two half-faded layers is not a crossfade of a photograph.** Stacked alpha
  multiplies: the outgoing slide at 0.5 over the incoming at 0.5 shows 0.75 of the picture, over
  `.hero`'s own `#0d1117`. Every change dimmed the hero by a quarter for most of a second, and over a
  dark photograph that reads as black — which is what "the slideshow goes black" turned out to be, not
  a missing image. The outgoing now holds full opacity underneath the arriving slide and is dropped in
  a single frame once covered. The stack is explicit (`--active` 1, `--entering` 2, `--retiring` 0)
  because the carousel wraps: the slide after the last is the *first* in the markup, so document order
  would put the newcomer underneath the photograph it replaces. `hero-carousel.spec.ts` samples total
  coverage across a change and fails below complete.
- **A fixed element's background is the page's, in the DOM as well as on screen.** The header floats
  over the hero, but it was not *in* the hero, so contrast tooling resolved it against the document's
  cream background instead of against the photograph, and every fix from there was a surface painted
  onto the bar: a dark band, a lighter one, a grey one — none of them what the design wanted, which is
  a transparent bar with white text and the photograph showing through. Rendering the bar inside the
  hero gives it the hero's own `#0d1117` as its background and lets it stay transparent in both
  themes. If something floats over an image, the image has to be an ancestor, not just underneath.
- **Anything above a dim needs its own surface.** The palette's dim is `z-index: layer(modal)`, the
  bar is one above it and the panel two above — so the bar never sees the dim, it sees the *page*,
  whose brightness at the top of a page is a photograph. A transparent bar there is a foreground
  guessed against an unknown background, and it guessed white: in the light theme the whole navigation
  disappeared the moment the palette opened. `--overlaid` therefore paints the same surface and takes
  the bar takes the dim's own darkness in glass (dark, translucent, white foreground: 7.5:1), not the
  theme's page surface — a white surface above a dimmed page is a bright slab lying across the top of
  a modal. The same reasoning applies to any future overlay: a dim is not a background for anything
  that sits above it, and what that element paints should belong to the dimmed scene.
- **A dim that erases the page is not a dim.** 50% black over a near-white page is one flat grey, and
  the palette read as the site being blanked. The veil is tinted and lighter (ink 40% in the light
  theme, black 55% in the dark), which keeps the page legible behind the panel.
- **`Cmd/Ctrl+K` is not the page's key.** It is a window-manager layout command on a tiling WM and the
  browser's address-bar accelerator elsewhere, so the advertised way into the palette was a keystroke
  the page did not reliably receive. `/` is the web convention, and the handler ignores it while the
  visitor is typing in a field (`INPUT`, `TEXTAREA`, `SELECT`, `contenteditable`) so it never eats a
  character.
- **Never transition an inherited custom property that tokens derive from.** `--hue` feeds every
  colour token, so `transition: --hue 1.5s` on `:root` is a 1.5 s promise to restyle the entire
  document on every frame — invisible on a laptop, 2.7 s of blocking on a phone. Animate a second,
  narrow property that only the elements which *show* the value inherit (`--hue-ease` on `.hero`), and
  the same easing costs nothing.
- **Text over imagery needs a background the tooling can compute.** An audit resolves a transparent
  element against the page background, not the photograph behind it — so a fixed header over a hero
  reads as white on `#f8f9f5` however dark the scrim is. Legibility and the audit are two different
  problems, and the header now solves both: its own `rgb(0 0 0 / 0.58)` background for the audit, the
  hero's scrim for the photograph.
- **Playwright is chromium-only.** firefox and webkit need system libraries this flake does not ship,
  and `playwright install --with-deps` is banned on NixOS — plain `install chromium`.
  `pnpm install` can bump `@playwright/test`; if every spec fails at launch, that is the fix.
- **No redesign, no copy edits, no route changes** unless the owner asks for them.
- **Private repositories get no `repo_url`** — Lignum IQ and That Word are live links only.

## Next step

Nothing is queued. When the owner names the next request: fetch `origin`, branch from `main`, one PR,
squash merge, then watch the `main` run through Deploy.
