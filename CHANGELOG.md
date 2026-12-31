<!-- markdownlint-disable MD024 -->
# Changelog

All notable changes to Craole.CC are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Every route signs itself: per-page titles and descriptions, and a real 404 page.** The shell
  declared one `<title>` — `Craole-CC`, a crate name — and one description for every URL, so a
  shared article previewed as the site and search results read identically across the site. Each
  page now declares its own through `<SiteHead>` (`app/src/components/meta.rs`): the home page names
  the site, sections read `Dev · Craole.CC`, and a post or detail page is titled with the thing
  itself, described by its own excerpt or summary. Unknown addresses render a styled page with a
  heading, a link home and links into Dev/Art/Log, instead of the bare `Page not found.` string.
- **The roadmap lives in GitHub Issues.** Issues were enabled on the repository and
  `scripts/roadmap-issues.sh` imported `documentation/roadmap/` — three phase parents (#49–#51) on
  milestones #1–#3, each with its sub-issues attached through GitHub's own sub-issue relation rather
  than a Markdown checklist. The script reads the front matter as the source of truth, matches
  existing issues on exact titles so a re-run creates nothing twice, and `--refresh-docs` rewrites
  the index table in `documentation/ROADMAP.md`. Three sub-issues closed on import because they were
  already delivered (#55, #56, #61), and Phase 1's parent and milestone are closed with nothing
  outstanding.
- **A page that says "Not Found" now answers `404`.** Unknown paths already returned `404` through
  the framework's fallback handler — the earlier note here claiming otherwise was wrong, and this
  entry replaces it. What did answer `200` was a URL whose *shape* was valid but whose record was
  gone (`/log/<deleted-slug>`, `/dev/<slug>`, `/art/<slug>`), which puts the page in a crawler's
  index and passes a link checker. Those three routes now render before the response's headers are
  written (`SsrMode::Async`) and their not-found branch calls `mark_not_found()`, which sets the
  status through `ResponseOptions`. The same change puts the article's HTML in the first byte
  instead of a "Loading post…" shell.

### Changed

- **A project page no longer waits on GitHub.** `get_project_by_slug` fetched a missing README
  inside the request, with a ten-second timeout, which is why the detail route had to render on the
  client. It now reads only the stored copy and the fetch moved to `fetch_project_readme`, called
  after the page is up. The page renders on the server, which is also what lets it answer `404`.
  A bug fell out on the way: `update_readme.sql` is `SET readme_html = ? WHERE id = ?` and the old
  call passed the id first, so every fetch updated zero rows and failed silently — which is why a
  project's README was fetched from GitHub again on every visit.

- **The newest post is featured automatically.** `featured` was a front-matter flag and the query
  sorted it ahead of the publication date, so a new article could sit in the archive behind whatever
  had been ticked before it — the sandbox guide went live under two older posts, and did not appear
  in the home page's writing block at all. Ordering is now by publication date (creation timestamp,
  then id, breaking ties) in `list_posts` and `list_posts_by_kind`; `/log` features the three newest
  and the home page shows the same three. The `featured` column and front-matter field are still
  validated and stored, but nothing reads them for ordering any more.
- **Headings are Title Case throughout**, and the project's copy is normalised to it: seven UI
  headings in the project detail, the home page's featured blocks, the contact section, the workshop
  empty state and three empty/error headings, four sections of the CV post, one post title, and the
  connection diagram's box labels. Acronyms keep their capitals (`SSH`, `CLI`, `LMS`, `IQ`), commands
  keep the casing you would type and move to the sub-label (`sshd`, `socat`), and a line that reads as
  a sentence stays a `<p>`. The rule is written down in `documentation/brand.md` and `AGENTS.md` so it
  does not drift again.
- The monospace role is **Lilex** (variable 100–700, Latin subset, 39 KB) instead of Space Mono's two
  static faces. One master covers the weight range, so the 650 on markdown table headers and a bold run
  inside `code` resolve to a real weight rather than the nearest of two files, and it is 25 KB lighter
  than the pair it replaces. Ligatures are switched off in `code`, `kbd`, `samp` and `pre`: Lilex draws
  them through `calt`, and `--build` is not an em dash to the reader who copies it. The brand lockups
  are untouched — they are artwork with Space Mono Semibold outlines embedded, and its licence stays
  beside them for that reason.

### Added

- `.github/workflows/uptime.yml` checks the public endpoints every 15 minutes from a hosted runner —
  `craole.cc`, `liq.craole.cc`, `tword.craole.cc` — requiring a 200 *and* a marker string, writing a
  latency table to the run summary. `sot.craole.cc` is probed and reported without gating the run.

- Build stamp: the credit line names the commit the running site was built from, so a deploy can be
  identified from the page itself rather than from a runner's log.
- `cargo xtask photos:fetch` (also `.github/workflows/fetch-photos.yml`) fetches the photograph
  renditions into `assets/media/` — hero 828/1600 px, discipline cards 600/1000 px, art gallery
  800/1600 px — prunes files that leave the manifest, and writes `SOURCES.md` beside each group.
- Home page "Featured art" now draws four tiles at random per render, chosen on the server so the
  serialised HTML and the hydrated view agree.
- `tests/specs/home-media.spec.ts`: every photograph the home page shows must answer `200
  image/jpeg`, no image request may leave the origin, and each random art tile must decode.
- `tests/specs/hero-carousel.spec.ts`: the carousel must advance, and a failure names the slide state
  that stopped it.
- GitHub-native workflow documentation: `AGENTS.md` (branch, label, issue, and pull-request rules), a
  pull request template, issue forms, and `.ai/HANDOFF.md` for session state.
- `cargo xtask test` (also `mc test`): one test gate with stage flags (`--build`, `--xtask`,
  `--e2e`, `--content`, `--ci`). It exports a run report to `.ai/test-reports/latest.md`, keeps full
  logs in `target/test-reports/`, and commits and pushes the summary (never from `main`) so results
  travel as a file instead of a pasted terminal buffer.
- `documentation/roadmap/` issue definitions plus a new `xtask` crate: `cargo xtask roadmap-issues`
  creates the phase parent issues and their sub-issues under milestones #1–#3 and refreshes the
  roadmap index. Repository tooling is Rust only — no Python scripts.
- Shared `BackLink` component (`←` + label) used by the Dev, Art, and Log index pages to link back Home, and by all detail pages to link back to their section — replacing three hand-rolled back anchors.
- First unit tests in the `app` crate: OKLCH hue conversion, log read-time/article-body helpers, and Markdown sanitiser paths.
- `documentation/ROADMAP.md` tracking the repo-review follow-up against GitHub milestones #1–#3.
- `mc serve` (alias `mc web`) Mission Control commands that start the site with plain `cargo leptos watch`, bypassing the `leptoswatch` port pre-check prompt.

### Changed

- `documentation/UPDATING_SITE.md` documents adding a photograph to a `photos:fetch` group, and what
  a remote image gives up, instead of instructing authors to hotlink Unsplash.

- Photographs are served from this origin instead of a hotlinked CDN: the hero carousel, the
  discipline cards (small rendition declared through `image-set`), and the art gallery (800 px in the
  home grid, 1600 px on the art pages).
- Hero LCP went from 10.5 s to 0.9 s on mobile (Lighthouse mobile 46 → 71, desktop 100), and the page
  is under a 2.5 s LCP budget on desktop.
- Static assets are content-addressed through `hash.txt` and stylesheet URLs carry the revision, so a
  deploy cannot pair a page with CSS from another build.
- The footer names the branch only when it is not `main`.
- The deploy job refuses to run when `/usr/local/sbin/craole-cc-deploy` differs from
  `scripts/deploy-production.sh` — it fails in seconds with the install command instead of deploying
  with old rules — and verifies `https://craole.cc/` after installing.
- Project statuses are a claim about reality: retired work is `archived` and sorts last, genuine
  future work is `planning`, and That Word and Lignum IQ rank above wallter. LMS, gitsy, and say-data
  are archived; Advent of Code is planned.
- That Word is on the site, described from its README, with its live link and no `repo_url` (the
  repository is private).

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- `documentation/ROADMAP.md` is now an index of milestones, parent issues, and phase goals instead of
  the checklist of record; task detail lives in the parent issue's sub-issues.
- Duplicated setup, quality-gate, and content checklists in `README.md`, `CONTRIBUTING.md`, and
  `documentation/UPDATING_SITE.md` now link to the document that owns them.
- Removed the boxed "Areas" card grid (and the interim Explore invite band) from beneath the Dev/Art/Log homepage cards for a cleaner homepage.
- Contact nav now scrolls to the footer form in place (`#contact`) instead of navigating home, and typed name/email/subject/message persist across pages for the tab session (cleared on successful send).
- Dev project cards stretch to equal height per row, eliminating alignment gaps from varying description lengths.
- Homepage scroll hint is higher-contrast, is a focusable link to the content below, and fades out once scrolling starts; its line now stays at label brightness instead of pulsing to near-invisible.
- Footer Contact heading is now an `h2` so it no longer competes with each page's `h1`.
- Deleted dead code: the orphaned `components/footer/footer.rs` duplicate, unrendered home sections (About/Philosophy/Experience/Stacks/Projects), dead `constants/tech.rs` data, and the unused Log `Hero` component.
- Clarified dev-server ports in README/CONTRIBUTING and aligned the Playwright default `BASE_URL` to 3005; the Nix `leptoswatch` wrapper now also defaults to the `Cargo.toml` site port (3005) instead of overriding it with 3000.

### Fixed

- The hero no longer goes black between slides. A slide's background was set from `onload`, which means
  the bytes arrived, not that there is a bitmap to paint - and because the crossfade starts on the
  class change rather than on the paint, the incoming slide could be opaque and blank until the
  decoder caught up, showing the hero's own `#0d1117` for as long as a megabyte of JPEG takes on a
  phone. It now waits for `decode()` before painting and marking the slide ready, so the fade only
  ever starts towards something visible.

- `tests/specs/home-media.spec.ts` now asks for every hero rendition the carousel can request, at both
  widths. The discipline cards and art tiles were covered and the hero was not.

- The hero no longer dims between slides. The crossfade faded the outgoing slide out at the same time
  as the incoming one in, and stacked half-faded layers multiply: at the midpoint the backdrop showed
  0.75 of the photograph rather than all of it, over `.hero`'s own `#0d1117`. On a dark photograph
  that is a black hero for most of a second, every five seconds, and it is a quarter of the colour
  gone even on a bright one. The incoming slide now fades in *above* the outgoing one, which holds at
  full opacity until the change is over and is then dropped in a single frame underneath it. The
  stack is explicit rather than left to document order, because the carousel wraps: the slide after
  the last one is the first in the markup and would otherwise fade in beneath the photograph it
  replaces. `tests/specs/hero-carousel.spec.ts` now samples the backdrop's total coverage across a
  whole change and fails if it ever falls short of complete.

- The header is part of the hero on the home page, and the light theme's pale panel over the
  photograph is gone. The bar is a fixed element with no background of its own, so its background is
  whatever the page puts behind it — and outside the hero, contrast tooling resolves it against the
  cream page rather than the photograph, where white text measures 1.05:1. That is the whole reason
  the bar has spent this long as a surface: a dark band, then a lighter band, then a grey one, each
  one a workaround for where the bar sat in the document rather than for how it should look. It is
  rendered inside the hero now, over the hero's own `#0d1117`, so both themes are the same transparent
  bar over the same photograph with the hero's scrim carrying the text — its weakest point holds white
  at 4.8:1 across every width the site serves. One foreground system again: white over a photograph,
  ink over the scrolled surface.

- The header belongs to the dimmed scene while the search palette is open. The bar sits *above* the
  dim layer — the navigation is the thing the palette is for, so it has to stay clickable — which
  means it never sees the dim and its own surface has to be chosen for it. Left transparent, its
  foreground was a guess against a photograph, and it guessed white: in the light theme the logo and
  every link vanished into the page. Given the theme's white surface instead, it was a bright slab
  lying across the top of a dimmed page. It is dark glass now, at the dim's own weight, with the white
  foreground that goes with it — 7.5:1 even where the page beneath is at its brightest — so the bar
  reads as part of the modal and the panel stays the brightest thing on the screen.

- The palette's dim is a tinted veil rather than 50% black. Over a near-white page that wash left one
  flat grey with no page in it, so opening the palette looked like the site had been blanked instead of
  dimmed. The light theme gets ink at 40%, the dark theme black at 55%. `tests/specs/search.spec.ts`
  now checks that the bar, the panel and the dim all paint what they are supposed to while the palette
  is open.

- The search palette opens on `/` instead of `Cmd/Ctrl+K`. That combination is a window-manager and
  browser accelerator before it is ever the page's — on a tiling window manager it is a layout
  command, and the browser keeps it for the address bar — so the one advertised way into the palette
  was a key the page did not reliably get. `/` is the convention, and it is ignored while the visitor
  is typing into a field, so it never eats a character.

- The deploy script now verifies its own rollback. A failed health check still restores the previous
  release and database, but then waits for that release to answer `/` and `/dev` and says which of
  the two happened: **exit 1** means the deploy did not go out and the previous release is serving,
  **exit 2** means production is down and needs a human. Both used to exit 1, so a botched rollback
  was indistinguishable from a clean one in the run summary. The same verification now covers a
  failed `sync-db`, which previously restarted the unit and left it at that.

- The health window is 60 s instead of 30 — a cold start after the database swap is not instant, and
  rolling back a perfectly good release is its own outage. Every deploy also leaves a copy of the
  database it replaced; those are now pruned to the five newest, alongside a sweep of any staged copy
  an interrupted run left behind.

- The search palette no longer obscures the header. Its dim layer and panel were rendered *inside*
  `.site-nav` — a fixed, `backdrop-filter`ed stacking context — so the backdrop painted over the
  bar's own logo, links and trigger, leaving a grey strip where the navigation had been, and the
  `backdrop-filter` on the scrolled header re-anchored the fixed panel to a 60px box. The open flag
  now lives in context: the header renders only the trigger, and the overlay mounts at the root of
  the shell, above the page and below the header's new `layer(modal) + 1`. While the palette is open
  the bar drops its own surface, so the dim reads evenly across the top.

- Mobile main-thread cost: `--hue` was transitioned on `:root`, and every token derives from it —
  `--color-bg`, `--color-text`, `--color-border` and the rest — so each write (once at hydration,
  again on every carousel tick, every 5 s) bought 1.5 s of re-resolving **every element's** style. On
  a throttled phone that was 18 blocking tasks and 2,811 ms of Style & Layout against 661 ms of
  script. The easing now lives on `--hue-ease`, which only the hero inherits and only the hero's scrim
  gradients read, so the hue still rotates smoothly where it is visible and the rest of the page
  resolves once per change.

- `cargo xtask test --pagespeed` now prints the main-thread breakdown (top three categories) and the
  blocking-task shape — count, total, span, worst — beside the score, so a regression can be diagnosed
  from one run instead of by querying the report by hand.

- Contrast: the footer's "Built with Rust & Leptos" links failed WCAG AA as text — Rust's orange
  measured 4.28:1 and Leptos' red 4.08:1 on the light page background, against the 4.5:1 small text
  needs. They now use a text-safe variant of each brand (the same hue and chroma at the lightness that
  reaches 5:1), and the hover state trades its opacity fade (3.4:1) for an underline.
- The light theme's header is now frosted glass rather than a dark bar. It was transparent, and
  contrast tooling resolves a transparent element against the *page* background, where white measured
  1.05:1 — the fixed header is not a child of the hero, so no scrim on the photograph could answer it.
  0.45 white over that page background is about `#fbfbf8`; a `background-color` is computable, so the
  audit resolves it instead of guessing, and the curious band that replaced it is gone. Links sit at
  18.7:1 on that measurement. The bar is a wash rather than a panel — more than half of what it is made
  of is the photograph, where at the 0.72 it started at a dark slide turned it into a flat grey slab.
  It cannot go much thinner and stay legal: the hero scrim darkens the top of even a white photograph
  to about `#454545` behind the bar, where 0.30 of white leaves the links at 3.54:1 — `contrast.spec.ts`
  measures that strip and fails. At 0.45 they are 5.3:1, and on a dark slide, where no wash this thin
  can carry ink on its own, the bar's text and icons carry a light halo instead of a heavier panel. The
  ⌘K hint and, over a photograph, the theme icon also take the links' full ink — a muted tone is under
  3:1 there. On the opaque scrolled surface the icon gets its soft tone back.

- The bar's foreground is now two custom properties instead of five elements each deciding "white
  unless scrolled": `--nav-fg` and `--nav-muted` answer for the photograph, the scrolled surface, the
  glass, and the search palette's dim layer. Along the way this fixed three things the scrolled state
  had wrong — links at `--color-text-faint` are 2.8:1 on white, the theme icon was below the 3:1 a
  control needs, and the mobile menu button stayed white on a white bar.
- `tests/specs/contrast.spec.ts` measures all three things in the browser: the footer's brand links in
  each theme, the header's text against the composite an audit computes, and the rendered pixels over
  a deliberately white hero.

- Home page media paths: a content path naming a remote file rendered as `//host/…` — a different
  origin — and 404'd. `Media::src` now leaves an absolute URL absolute and gives a local path exactly
  one slash; `Media::thumbnail` derives the grid rendition from the same convention.
- The hero carousel no longer fades to a slide that never arrived: a failed slide is skipped instead
  of becoming an empty frame.

- Back link alignment: section index headers and article breadcrumbs now share one rail
  (`$back-link-rail` in `style/base/_tokens.scss`), so the button no longer jumps vertically between
  `/dev`, `/log`, `/art` and their articles. The art detail overlay also uses the readable column
  inset, so its back link matches the Art index horizontally. A Playwright assertion guards the rail.
- E2E suite: removed selectors for hero elements that no longer exist (CTA buttons, badge, stats panel), fixed the Playwright base URL port mismatch, ignored the generated `tests/playwright-report/`, and added specs for the scroll-hint fade, section back-links, and the explore invite.
- Site search: removed the FTS prefix query built and discarded in `sitewide_search` (each `search_*` function already builds its own).
- `mc leptoswatch` with no port argument died silently (`shift` with no arguments under `set -e`, and a `[y/N]` prompt that exited on EOF); it now defaults to port 3005 and always explains an occupied-port abort.
- Dev page: with an even featured-project count the featured grid left an empty cell beside the last card (e.g. ephelog); the last featured card now spans the full row instead.
- Contact form text was too small (12px labels and fields); labels are now 14px and fields 16px.
- Removed the accidentally-merged `quix` crate from the workspace; it now lives at github.com/Craole/quix.

## [0.2.24] - 2026-07-31

### Added

- Add a shared footer Contact section with a server-backed message form, private persistence, and a Contact menu anchor to `/#contact`.
- Feature three log entries on the homepage: the CV profile, the music-and-code essay, and the English-through-rhythm note.

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Make the homepage responsive on small screens with mobile-first featured grids and stacked Contact fields.
- Refine featured project cards with narrower proportions and restrained interaction states.
- Remove the standalone Contact page and the duplicate header Contact utility.
- Align the Contact section typography with the Dev page’s label and headline hierarchy.

## [0.2.23] - 2026-07-27

### Fixed

- Restore the twelve published Unsplash art entries from the original database seed as authored TOML content.
- Restore four archived log entries from the original seed with explicit notices where only opening notes survived in repository history.
- Keep remote Unsplash media external while preserving captions, dimensions, dates, tags, and alt text.

## [0.2.22] - 2026-07-27

### Fixed

- Regenerate SQLx offline query metadata for SQLx `0.9.0` so clean CI runners validate the production queries.
- Normalize the `web-sys` inline table to standards-compliant TOML.

## [0.2.21] - 2026-07-27

### Fixed

- Make Git-tracked TOML and Markdown the production content source of truth while retaining SQLite as the migrated runtime index.
- Preserve the eight canonical projects that previously existed only in the development database.
- Run content synchronization through SQLx migration tracking instead of replaying raw migration files.
- Back up, stage, synchronize, switch, and roll back the production database together with each versioned release.
- Restore the original checksum of applied migration `0005`.

## [0.2.20] - 2026-07-27

### Fixed

- Restore the original checksum of applied migration `0003` so production SQLx migrations remain compatible with the live database.
## [0.2.19] - 2026-07-27

### Fixed

- Track canonical PNG assets under `assets/` so clean CI checkouts and production deployments include the Art and LMS images.
- Remove the overly broad image ignore rules that caused public assets to remain local-only.

## [0.2.18] - 2026-07-26

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Update `pulldown-cmark`, `wasm-bindgen`, `wasm-bindgen-futures`, and `web-sys` to current compatible releases.
- Update the pinned Nixpkgs input and matching `wasm-bindgen` CLI for reproducible release builds.
- Remove tracked temporary diagnostics and normalize formatting after the dependency update.

## [0.2.17] - 2026-07-26

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Consolidated static assets into `assets/` and removed `public/`.
- Moved private content to `content/assets/` to protect TOML/Markdown files.
- Introduced project media bundles with auto-expansion and audio support.
- Normalized the LMS slug to `lms-analysis` and bundled its assets.

## [0.2.16] - 2026-07-26

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Flattened local image assets under `assets/media/images/`.
- Removed redundant avatar, art, and project image subdirectories.
- Served `assets/` directly without generating a `public/` copy.
- Isolated private metadata inside `content/assets/`, outside asset root.

## [0.2.15] - 2026-07-26

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Reorganized portfolio sources, moving material from `content/` to `assets/`.
- Renamed the content CLI crate from `contentctl` to `content`.
- Structured workspace so `assets/` holds raw data and `content/` holds code.
- Maintained existing validation, SQLite seed, export, and media workflows.

## [0.2.14] - 2026-07-26

### Added

- Support for external HTTPS URLs to avoid storing local binaries.
- Validation rules to enforce HTTPS and reject insecure HTTP links.

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Supported both local `assets/` and remote HTTPS media via `file_path`.
- Documented storage, hotlinking, attribution, and link-rot trade-offs.

## [0.2.13] - 2026-07-26

### Added

- Four bass artwork studies with metadata, alt text, and export files.

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Merged the Data page into the Dev project catalogue.
- Redirected `/data` to render the unified Dev catalogue.
- Removed the obsolete Data page from the sitemap and static exporter.

### Fixed

- Restored Art page media records and assets after data loss.
- Preserved all published project records in the Dev query.

## [0.2.8] - 2026-07-25

### Fixed

- Versioned stylesheet queries to bypass cached footer icon styles.

## [0.2.7] - 2026-07-25

### Fixed

- Set footer social icons to text colour while keeping hover styles intact.

## [0.2.6] - 2026-07-25

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Updated default footer social icons from muted to primary text colour.

## [0.2.5] - 2026-07-25

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Updated homepage Vision to focus on craft, music, and software systems.

## [0.2.4] - 2026-07-25

### Fixed

- Prevented hydration from overwriting Log posts with an empty state.

## [0.2.3] - 2026-07-24

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Served read-only pages via static export with Axum dynamic fallback.
- Replaced hero slideshow and heavy backgrounds with one 1200px image.
- Enabled compression and browser caching for static assets at proxy layer.

## [0.2.2] - 2026-07-24

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Updated profile copy on Craig Cole's music and software background.
- Included affiliations: Skygrass, No-Maddz, Stone Dub, Protoje, BLACK as COLE.
- Expanded About, Background, and CV entries with verified career history.
- Clarified links between music production, async work, and Rust dev.
- Updated teaching history details for Fluentbe and freelance work.

## [0.2.1] - 2026-07-24

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Removed obsolete deployment attribution from the footer.
- Stripped incremental/debug build storage to trim CI disk usage.
- Dropped Magic Nix Cache and duplicate branch triggers from CI.

### Fixed

- Defaulted CI target directory selection to the local Cargo path.

## [0.2.0] - 2026-07-24

### Added

- Local-first content pipeline for projects, posts, and media.
- Dedicated `content` CLI for validation, drafts, exports, and static builds.
- Data page, structured projects, and bass avatar variants.
- GitHub Actions workflows for CI and Pages deployment.
- Developer diagnostics and content pipeline documentation.

### Changed

- A push to `main` must now pass the Playwright suite before it deploys: the workflow gained an
  `e2e` job on the self-hosted runner that seeds the database, starts a fresh server, and runs the
  browser tests, and the deploy job depends on it.
- The Playwright browser is installed with `playwright install chromium` only. Both package scripts
  dropped `--with-deps` (it calls `apt`, which does not exist on NixOS), and the `install` lifecycle
  hook that silently triggered it is gone.

- Migrated portfolio to Leptos/Axum/SQLite with Markdown/TOML sources.
- Aligned static page shell with the main app interface.
- Restored local Leptos dev build workflow.
- Pointed project metadata to `craole-cc/craole-cc`.

### Fixed

- Fixed Data page render and removed unintended branding.
- Improved database sync and static export reliability.
- Test coverage for validation, export, and database sync in CI.

[Unreleased]: https://github.com/craole-cc/craole-cc/compare/v0.2.23...HEAD
[0.2.23]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.23
[0.2.22]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.22
[0.2.21]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.21
[0.2.20]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.20
[0.2.19]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.19
[0.2.18]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.18
[0.2.17]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.17
[0.2.16]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.16
[0.2.15]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.15
[0.2.14]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.14
[0.2.13]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.13
[0.2.8]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.8
[0.2.7]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.7
[0.2.6]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.6
[0.2.5]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.5
[0.2.4]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.4
[0.2.3]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.3
[0.2.2]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.2
[0.2.1]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.1
[0.2.0]: https://github.com/craole-cc/craole-cc/releases/tag/v0.2.0
