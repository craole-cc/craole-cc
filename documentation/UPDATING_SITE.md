# Updating Craole.CC

This is the owner runbook for adding or changing projects, logs/blog posts, and media on
[craole.cc](https://craole.cc).

## The important rule

Edit the Git-tracked source files—not SQLite and not production files:

```text
content/assets/posts/*.md                 blog, note, and profile content
content/assets/projects/*.toml            project catalogue
content/assets/media/*.toml               standalone art/media metadata
content/assets/media/projects/*/config.toml
                                             project media metadata
assets/media/images/*                     local standalone images
assets/media/projects/*                   local project images/audio/video
```

`content/assets/` is private authored metadata and prose. Top-level `assets/` contains files the
website may serve. Never put private/raw data in `assets/`.

A push to `main` runs CI, builds the site, exports the fallback, backs up and synchronizes the
production database, switches the versioned release, and checks the public site. Do not edit
`/var/lib/craole-cc/portfolio.db` manually.

## Standard publishing workflow

Run commands from the repository root:

```sh
cd /home/craole-cc/Projects/cole-bassed/craole.cc
git pull --ff-only
nix develop
```

After adding or editing content:

```sh
# Validate authored Markdown/TOML and referenced local files.
cargo run -p content -- validate .

# Update the local development database.
cargo run -p content -- sync-db . sqlite://database/data/portfolio.db

# Preview the real application (3005 avoids the production backend on 3000).
leptoswatch 3005
```

Open these pages while previewing:

- `http://127.0.0.1:3005/dev` for projects
- `http://127.0.0.1:3005/log` for blogs and notes
- `http://127.0.0.1:3005/art` for published media

Before publishing, run the repository quality gate — stages and options are documented once in
[CONTRIBUTING.md § Quality Gate Before a PR](../CONTRIBUTING.md#quality-gate-before-a-pr) — then
inspect exactly what is about to be committed:

```sh
bash scripts/ci.sh   # or, from outside the shell: nix develop --command bash scripts/ci.sh
git diff --check
git status --short
git diff
```

Commit only reviewed content and public assets:

```sh
git add content/assets assets CHANGELOG.md
git commit -m "content: add <short description>"
git push origin main
```

Pushing `main` automatically deploys after CI succeeds. Follow it with:

```sh
gh run list --branch main --limit 1
gh run watch <run-id> --exit-status
```

Then verify the affected public page and any local assets:

```sh
curl --fail https://craole.cc/dev >/dev/null
curl --fail https://craole.cc/log >/dev/null
curl --fail https://craole.cc/art >/dev/null
curl --fail https://craole.cc/media/path/to/file.webp >/dev/null
```

A version bump and Git tag are optional for routine content updates. Use them when the change should
be a named release; deployment itself is triggered by the push to `main`.

## Add a blog or log entry

Create a safe unpublished template:

```sh
cargo run -p content -- new post my-post-slug
```

Edit `content/assets/posts/my-post-slug.md`:

```markdown
---
title: "Human-readable title"
slug: "my-post-slug"
kind: "blog"
published: false
published_at: "2026-07-27"
cover_url: "https://images.unsplash.com/photo-example?auto=format&fit=crop&w=1200&q=80"
tags: ["rust", "data"]
excerpt: "A short summary used on the log index and in search results."
---

# Human-readable title

Write the complete Markdown body here.
```

Use:

- `kind: "blog"` for articles;
- `kind: "note"` for shorter logs;
- `kind: "cv"` for the profile/CV entry.

Keep `published: false` while drafting. Set it to `true` only when the body, excerpt, date, links,
and cover are ready. Published posts require a non-empty body. The filename and `slug` must match.

For a local cover, put the image under top-level `assets/` and use its public path, for example:

```yaml
cover_url: "/media/images/my-post-cover.webp"
```

## Add a project

Create a template:

```sh
cargo run -p content -- new project my-project
```

Edit `content/assets/projects/my-project.toml`:

```toml
title = "My Project"
slug = "my-project"
status = "building"
description = "A concise, truthful summary suitable for the project card."
repo_url = "https://github.com/craole-cc/my-project"
live_url = "https://example.com"
featured = false
published = false
sort_order = 50
tags = ["Rust", "Leptos"]
screenshots = ["/media/projects/my-project/images/dashboard.webp"]
```

Allowed statuses are `active`, `building`, `planning`, and `archived`.

If screenshots are listed, add the actual files at the matching served location:

```text
assets/media/projects/my-project/images/dashboard.webp
```

The validator fails if a referenced local file is missing. Set `published = true` when ready.
`featured = true` is only valid for a published project. Use `sort_order` instead of renaming files
to control ordering.

Do not copy another project's source into the portfolio. Link to its canonical repository and live
application.

## Add standalone art or media

Create a template:

```sh
cargo run -p content -- new media my-art-slug
```

### Local image

Put the image at a public path such as:

```text
assets/media/images/my-art-slug.webp
```

Then edit `content/assets/media/my-art-slug.toml`:

```toml
title = "My Art Title"
slug = "my-art-slug"
caption = "A truthful description or attribution."
media_type = "photo"
file_path = "/media/images/my-art-slug.webp"
alt_text = "A useful visual description for someone who cannot see the image."
published = false
sort_order = 130
taken_at = "2026-07-27"
width = 1600
height = 900
tags = ["art", "illustration"]
```

The schema currently uses `media_type = "photo"` for still images, including illustrations. Describe
illustrations as illustrations in the title, caption, alt text, or tags; do not call them photographs.

### Adding a photograph to a fetched group

The hero carousel, the discipline cards and the art gallery are served from this origin. Their
renditions are downloaded by `cargo xtask photos:fetch` from `xtask/src/photos.rs`, which holds one
`Group` per directory — `HERO`, `DISCIPLINES`, `ART` — each listing `(slug, unsplash photo id)` and the
widths to render.

1. Add `("my-art-slug", "photo-1234567890-abcdef")` to the group's `photos` list.
2. Run `cargo xtask photos:fetch`. It writes `assets/media/<group>/<slug>-<width>.jpg` at the quality
   that width deserves, writes `SOURCES.md` beside them (the attribution), and prunes any file that is
   no longer in the list.
3. Point the template's `file_path` at the widest rendition, which is the one the art pages and the
   detail view use:

```toml
file_path = "/media/art/my-art-slug-1600.jpg"
```

The home grid asks for the 800 px rendition of each tile through `Media::thumbnail`, which derives it
from the same `-<width>.jpg` convention. A file that does not follow the convention — the older 1024 px
PNG bass studies, for example — is used exactly as written.

Fetching happens once, in the commit that adds the photograph; the files are then normal assets and
the site has no third party on its image path. `cargo xtask photos:fetch --force` re-downloads.

### A remote image, if it really must be remote

`Media::src` leaves an absolute URL absolute, so a template may still point at
`https://images.unsplash.com/...` and the page will render. Understand what that gives up: the
photograph is not in the repository or the server backups, `tests/specs/home-media.spec.ts` fails the
home page because an image request leaves the origin, and when the CDN stops answering nothing reports
an error — the picture is simply absent. Prefer a fetched group.

## Add project-specific media

Store served files beneath the canonical project directory:

```text
assets/media/projects/my-project/images/
assets/media/projects/my-project/audio/
assets/media/projects/my-project/video/
```

Create `content/assets/media/projects/my-project/config.toml`:

```toml
project_slug = "my-project"

[[assets]]
title = "My Project dashboard"
slug = "my-project-dashboard"
caption = "Synthetic demonstration dashboard."
media_type = "photo"
file_path = "/media/projects/my-project/images/dashboard.webp"
alt_text = "Dashboard showing synthetic metrics and filters."
published = false
sort_order = 10
width = 1600
height = 1000
tags = ["dashboard", "synthetic-data"]
```

Repeat `[[assets]]` for additional images, audio, or video. Use `media_type = "audio"` or
`media_type = "video"` where appropriate. Never place private source data, unsanitized exports, API
keys, or credentials in the served asset tree.

## Edit or remove existing content

- Edit the canonical file under `content/assets/` and keep its slug stable when possible.
- To hide an item without deleting its history, set `published = false` and deploy.
- To remove it entirely, delete its authored file and any unneeded served asset, validate, sync the
  local database, preview all affected pages, and deploy.
- Do not add ordinary content by changing `database/migrations/*.sql`. Applied migrations are
  checksum-sensitive, including comments.

## What deployment does

The production workflow:

1. validates content and runs the Rust/SQLx test suite;
2. runs the Playwright browser suite against a freshly built local server on the same machine
   (`.github/workflows/ci.yml` → `e2e`), so a broken interface blocks the release;
3. builds the Leptos release and static fallback;
4. creates a timestamped copy of `/var/lib/craole-cc/portfolio.db`;
5. applies migrations and synchronizes authored content into a staged database;
6. atomically switches the database and versioned `/opt/craole-cc/releases/...` release;
7. restarts `craole-cc.service` and verifies local and public HTTP endpoints;
8. restores the previous database and release if health checks fail.

A successful Git push is not enough by itself: wait for the GitHub Actions deployment to finish and
check the public route.

## Monitoring

`.github/workflows/uptime.yml` checks the public endpoints every 15 minutes from a **hosted** runner,
not the self-hosted one: a check that runs on TheOracle is down at exactly the moment TheOracle is, and
from outside the reverse proxy and public TLS are exercised the way a visitor exercises them.

| site | must answer |
| --- | --- |
| `https://craole.cc/` | 200 and `Creative engineering` |
| `https://liq.craole.cc/` | 200 and `Lignum` |
| `https://tword.craole.cc/` | 200 and `That Word` |

A 200 by itself is not health — a parked domain, a default Caddy page and a half-provisioned service
all answer 200 — so each site must also contain a marker string. Markers are brand strings rather than
sentences, so an ordinary copy edit does not read as an outage. Every run writes a latency table to the
workflow summary; a failure arrives through the normal GitHub Actions notifications.

`https://sot.craole.cc/` is probed and reported in the same table but does not fail the run: it
resolves, and nobody has confirmed it is meant to render yet. Once that is settled, move it into the
gated list.

Run it by hand with `gh workflow run uptime.yml`, or `gh run list --workflow uptime.yml` to see history.

## Common mistakes

- Editing SQLite or seed migrations instead of `content/assets/`.
- Forgetting `published = true` when expecting an item publicly.
- Forgetting to run `sync-db` before local preview.
- Putting authored/private TOML or Markdown under top-level `assets/`.
- Referencing a local file that is ignored by Git or was never committed.
- Hotlinking a photograph when it belongs to a `photos:fetch` group — the home page's suite checks
  that no image request leaves the origin.
- Editing `assets/media/` by hand: `photos:fetch` prunes anything that is not in the group's list.
- Exposing private/raw analytics data in a public asset or release.
- Claiming deployment success before CI and public route checks finish.

For every field and validation rule, see [the content schema](../content/SCHEMA.md). For development
and SQLx details, see [CONTRIBUTING.md](../CONTRIBUTING.md).
