# Roadmap — repo review follow-up

Source: full-repo review of bugs, risky code, missing tests, documentation
gaps, and developer-experience fixes. Tracked as GitHub milestones on
`craole-cc/craole-cc`:

- [#1 Phase 1 - Homepage and Navigation Polish](https://github.com/craole-cc/craole-cc/milestone/1)
- [#2 Phase 2 - Correctness and UX States](https://github.com/craole-cc/craole-cc/milestone/2)
- [#3 Phase 3 - Tests, DX and Hardening](https://github.com/craole-cc/craole-cc/milestone/3)

> Note: GitHub Issues are currently disabled on this repo (enabling them
> needs a repo-admin settings change). Until then, this file is the
> checklist of record; convert each unchecked item to an issue under its
> milestone once Issues are enabled.

## Phase 1 — Homepage and Navigation Polish (milestone #1)

Owner-requested items:

- [x] Reusable `BackLink` component (`app/src/components/buttons/back_link.rs`)
      linking Dev/Art/Log index pages back Home; detail pages migrated from
      three hand-rolled back anchors to the same component.
- [x] Remove the boxed "Areas" cards under the Dev/Art/Log huge cards
      (`Areas`/`AREAS` deleted) — and, after review, the interim
      "Explore the work" invite band too. Homepage goes straight from the
      Dev/Art/Log cards to Highlights.
- [x] Contact link scrolls to the footer form in place (`#contact`);
      typed fields persist across pages in `sessionStorage` until sent.
- [x] Homepage scroll hint: higher contrast, focusable anchor to
      `#disciplines`, fades out (`hero__scroll--scrolled`) once scrolling
      starts.
- [x] E2E updates for the above (hero scroll-fade spec, back-link spec,
      explore-invite spec); stale hero selectors removed.

## Phase 2 — Correctness and UX States (milestone #2)

- [ ] Log/Dev pages flash their empty state while loading and show it
      forever on DB error (`app/src/pages/log/view.rs`,
      `app/src/pages/log/filter.rs`, `app/src/pages/dev/view.rs` — follow
      the Art page's Resource-inside-Suspense pattern).
- [ ] Stop swallowing server errors silently (`app/src/pages/home/highlights.rs`
      `and_then(Result::ok)`, `app/src/components/search/server.rs`).
- [ ] Clean up window scroll/keydown listeners and the hero interval on
      unmount instead of `forget()` (`hero.rs`, `header/view.rs`,
      `back_to_top.rs`, `search/hooks.rs`, theme switcher/utilities).
- [ ] Per-page `<Title>`/meta descriptions, styled 404 with a link home
      (`app/src/base/index.rs`). Footer Contact `h1 → h2` done in Phase 1.
- [x] Site search: remove the discarded FTS prefix query built in
      `sitewide_search` (each `search_*` fn builds its own).

## Phase 3 — Tests, DX and Hardening (milestone #3)

- [ ] Wire Playwright into CI (`.github/workflows/ci.yml` / `scripts/ci.sh`
      never run it). Selector/port/`end2end-dir` fixes done in Phase 1;
      the Nix dev shell now ships `nodejs` + `pnpm` for the suite.
- [ ] Harden the contact endpoint: generic client errors (log sqlx errors
      server-side), rate limiting, stricter email validation
      (`app/src/database/contact.rs`); guard or remove the public `/admin`
      stub route until auth exists (`app/src/base/index.rs`,
      `backend/src/main.rs` TODO).
- [ ] Move GitHub README fetching out of the request path
      (`fetch_github_readme` in `app/src/database/projects.rs`): fetch at
      content-sync/build time or background-refresh with a TTL instead of a
      synchronous 10s fetch on page GET that then never refreshes.
- [x] Delete dead code: orphaned `components/footer/footer.rs` duplicate,
      unrendered home sections (About/Philosophy/Experience/Stacks/
      Projects), dead `constants/tech.rs` data, unused Log `Hero`.
- [ ] Dedupe the two Markdown→HTML+sanitise implementations
      (`app/src/pages/log/utils.rs` vs `app/src/database/projects.rs`)
      behind one shared, tested helper.
- [x] Add unit tests for pure logic: OKLCH hue conversion, read-time /
      article-body helpers, Markdown sanitiser happy/sad paths. (More
      coverage welcome — `app`/`backend`/`frontend` had none.)
- [x] Document both dev-server port paths (Nix `leptoswatch` = 3000,
      plain `cargo leptos watch` = `Cargo.toml` site-addr 3005) in
      README/CONTRIBUTING; Playwright default aligned to 3005.
- [ ] Decide on the formatting gate: `scripts/ci.sh` skips `cargo fmt`
      unless `STRICT_FORMAT=1` because the tree is not rustfmt-clean.
- [ ] Self-host compressed hero/discipline imagery under `assets/`
      instead of hotlinking Unsplash (hero loads 14×1920w remote slides).
