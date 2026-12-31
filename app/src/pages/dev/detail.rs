use super::_prelude::*;

// ── Helpers ───────────────────────────────────────────────────────────────────

fn status_class(status : &str,) -> &'static str {
  match status {
    | "active" => "dev-detail__status--active",
    | "building" => "dev-detail__status--building",
    | "archived" => "dev-detail__status--archived",
    | _ => "dev-detail__status--planning",
  }
}

fn status_label(status : &str,) -> &'static str {
  match status {
    | "active" => "Active",
    | "building" => "Building",
    | "planning" => "Planning",
    | "archived" => "Archived",
    | _ => "Unknown",
  }
}

// ── Sub-components ────────────────────────────────────────────────────────────

#[component]
#[allow(clippy::needless_pass_by_value)]
fn TechSection(icons : Vec<Icon,>,) -> impl IntoView {
  if icons.is_empty() {
    return None;
  }
  Some(view! {
    <section class="dev-detail__tech">
      <h2 class="dev-detail__section-title">"Tech Stack"</h2>
      <ul class="dev-detail__tech-list" role="list">
        {icons
          .into_iter()
          .map(|icon| {
            let brand_style = icon
              .class()
              .split_whitespace()
              .find(|c| c.starts_with("brand-"))
              .map(|c| format!("--badge-brand:var(--{c})"))
              .unwrap_or_default();
            view! {
              <li>
                <a
                  href=icon.link()
                  target="_blank"
                  rel="noopener noreferrer"
                  aria-label=icon.label()
                  title=icon.tooltip()
                  class="tech-badge"
                  style=brand_style
                >
                  <IconRender icon />
                  <span>{icon.label()}</span>
                </a>
              </li>
            }
          })
          .collect_view()}
      </ul>
    </section>
  },)
}

#[component]
fn Links(repo_url : Option<String,>, live_url : Option<String,>,) -> impl IntoView {
  view! {
    <div class="dev-detail__links">
      {repo_url
        .map(|url| {
          view! {
            <a href=url target="_blank" rel="noopener noreferrer" class="dev-detail__link">
              <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                fill="currentColor"
                aria-hidden="true"
              >
                <path d="M12 0C5.374 0 0 5.373 0 12c0 5.302 3.438 9.8 8.207 11.387.599.111.793-.261.793-.577v-2.234c-3.338.726-4.033-1.416-4.033-1.416-.546-1.387-1.333-1.756-1.333-1.756-1.089-.745.083-.729.083-.729 1.205.084 1.839 1.237 1.839 1.237 1.07 1.834 2.807 1.304 3.492.997.107-.775.418-1.305.762-1.604-2.665-.305-5.467-1.334-5.467-5.931 0-1.311.469-2.381 1.236-3.221-.124-.303-.535-1.524.117-3.176 0 0 1.008-.322 3.301 1.23A11.509 11.509 0 0 1 12 5.803c1.02.005 2.047.138 3.006.404 2.291-1.552 3.297-1.23 3.297-1.23.653 1.653.242 2.874.118 3.176.77.84 1.235 1.911 1.235 3.221 0 4.609-2.807 5.624-5.479 5.921.43.372.823 1.102.823 2.222v3.293c0 .319.192.694.801.576C20.566 21.797 24 17.3 24 12c0-6.627-5.373-12-12-12z" />
              </svg>
              "Source"
            </a>
          }
        })}
      {live_url
        .map(|url| {
          view! {
            <a
              href=url
              target="_blank"
              rel="noopener noreferrer"
              class="dev-detail__link dev-detail__link--live"
            >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
              >
                <path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
                <polyline points="15 3 21 3 21 9" />
                <line x1="10" y1="14" x2="21" y2="3" />
              </svg>
              "Live"
            </a>
          }
        })}
    </div>
  }
}

#[component]
fn Screenshots(#[allow(clippy::needless_pass_by_value)] shots : Vec<String,>,) -> impl IntoView {
  if shots.is_empty() {
    return None;
  }
  Some(view! {
    <section class="dev-detail__gallery">
      <h2 class="dev-detail__section-title">"Screenshots"</h2>
      <div class="dev-detail__screenshots">
        {shots
          .into_iter()
          .map(|url| {
            view! {
              <figure class="dev-detail__screenshot">
                <img src=url alt="Project screenshot" loading="lazy" decoding="async" />
              </figure>
            }
          })
          .collect_view()}
      </div>
    </section>
  },)
}

#[component]
fn LmsShowcase() -> impl IntoView {
  view! {
    <>
      <section class="dev-detail__readme">
        <h2 class="dev-detail__section-title">"What This Project Demonstrates"</h2>
        <div class="dev-detail__readme-body markdown">
          <p>"LMS Analytics turns an irregular authenticated lesson export into a privacy-conscious analysis workflow. The public demo uses synthetic records only; real learner data remains local."</p>
          <ul>
            <li>"CLI ingestion and validation with last-known-good cache promotion"</li>
            <li>"Ratatui terminal dashboard for fast local investigation"</li>
            <li>"Leptos/Axum web interface with filters, date ranges, comparisons, and drill-down"</li>
            <li>"A shared analysis model that can evolve toward cross-platform clients"</li>
          </ul>
        </div>
      </section>
      <section class="dev-detail__gallery">
        <h2 class="dev-detail__section-title">"Interface Walkthrough"</h2>
        <div class="dev-detail__screenshots">
          <figure class="dev-detail__screenshot"><img src="/media/projects/lms-analysis/images/web-dashboard.png" alt="LMS Analytics web dashboard with metrics, filters, comparison controls, and lesson rows" loading="lazy" decoding="async" /></figure>
          <figure class="dev-detail__screenshot"><img src="/media/projects/lms-analysis/images/tui-dashboard.png" alt="Sanitized preview of the LMS Analytics Ratatui terminal dashboard" loading="lazy" decoding="async" /></figure>
        </div>
        <div class="dev-detail__media-links">
          <a class="dev-detail__link dev-detail__link--live" href="/media/projects/lms-analysis/video/demo-tour.mp4" target="_blank" rel="noopener noreferrer">"▶ Watch demo tour"</a>
          <a class="dev-detail__link" href="/media/projects/lms-analysis/video/demo-tour.gif" target="_blank" rel="noopener noreferrer">"View GIF"</a>
        </div>
      </section>
    </>
  }
}

#[component]
fn LignumShowcase() -> impl IntoView {
  view! {
    <>
      <section class="dev-detail__readme">
        <h2 class="dev-detail__section-title">"Why Lignum IQ Exists"</h2>
        <div class="dev-detail__readme-body markdown">
          <p>"Lignum IQ is a classroom-intelligence product for primary-school educators working with Jamaica's MOESYI curriculum. It is designed around a practical problem: attendance, assessment evidence, reporting, and student context often live in disconnected records, while teachers need a calm view of the current class and the decisions that need attention."</p>
          <p>"The product is intentionally private and privacy-first. The public portfolio shows the engineering approach and synthetic records, not a school, teacher, or learner dataset."</p>
        </div>
      </section>

      <section class="dev-detail__readme">
        <h2 class="dev-detail__section-title">"Product Approach"</h2>
        <div class="dev-detail__readme-body markdown">
          <ul>
            <li><strong>"Classroom-first: "</strong>"attendance, gradebook, Language Arts strands, reports, and a student Vitae are organized around the teacher's active class."</li>
            <li><strong>"Scoped by design: "</strong>"a role and school context determine which records a user can access; historical cohorts should not leak into the active roster."</li>
            <li><strong>"Evidence over decoration: "</strong>"weighted results, attendance summaries, and report views are derived from typed data and explicit rules rather than presentation-only mock values."</li>
            <li><strong>"Synthetic by default in demos: "</strong>"development and portfolio builds use deterministic district fixtures so the workflow can be demonstrated without exposing personal information."</li>
          </ul>
        </div>
      </section>

      <section class="dev-detail__readme">
        <h2 class="dev-detail__section-title">"Why These Technology Decisions"</h2>
        <div class="dev-detail__readme-body markdown">
          <ul>
            <li><strong>"Rust: "</strong>"provides one strongly typed language for domain models, validation, server boundaries, and client-facing data structures, reducing drift between classroom rules and the interface."</li>
            <li><strong>"Dioxus: "</strong>"supports a shared Rust UI model across the browser and the ARM64 mobile packaging path, while keeping the application close to the domain rather than splitting rules across separate clients."</li>
            <li><strong>"Axum: "</strong>"provides a small, explicit HTTP boundary for authentication, sessions, scoped reads, and future write operations without placing database access in the browser."</li>
            <li><strong>"libSQL/SQLite: "</strong>"keeps local development and synthetic demos simple and portable while leaving room for a managed libSQL deployment model. SQL lives in reviewable database assets so queries remain inspectable and IDE-friendly."</li>
            <li><strong>"Nix: "</strong>"pins the development environment, Rust/WASM tooling, native dependencies, and matching Dioxus CLI so setup is reproducible across development machines and CI."</li>
          </ul>
        </div>
      </section>

      <section class="dev-detail__readme">
        <h2 class="dev-detail__section-title">"Engineering and Privacy Boundary"</h2>
        <div class="dev-detail__readme-body markdown">
          <p>"The current foundation includes typed domain models, scoped repository reads, server-side sessions, normalized authorization identifiers, independent attendance sessions, weighted assessment calculations, and deterministic fixtures. A real deployment would still require hardened identity, secure cookie and secret handling, tenant isolation, audit logging, retention and deletion controls, account lifecycle management, monitoring, backup procedures, and a formal privacy review."</p>
          <p><strong>"Demo boundary: "</strong>"the public demo at liq.craole.cc runs on synthetic records only; no school, teacher, or learner dataset is reachable from it."</p>
        </div>
      </section>
    </>
  }
}

#[component]
#[allow(clippy::needless_pass_by_value)]
fn Content(p : ProjectDetail,) -> impl IntoView {
  let icons = p.icons();

  // The README is the only part of this page that needs the network, and it is the only reason the
  // page used to be rendered on the client. It is fetched here instead, after the page is up: the
  // stored copy comes back without a request, and a project whose README has never been stored
  // fills in when it arrives.
  let readme_source = (p.slug.clone(), p.readme_html.clone());
  let readme = LocalResource::new(move || {
    let (slug, stored,) = readme_source.clone();

    async move {
      if stored.is_some() {
        return stored;
      }
      fetch_project_readme(slug,).await.unwrap_or(None,)
    }
  },);

  view! {
    <SiteHead title=page_title(&p.title) description=p.description.clone() />
    <article class="dev-detail readable">
      <nav class="dev-detail__nav" aria-label="Breadcrumb">
        <BackLink href="/dev" label="Dev" />
      </nav>

      <header class="dev-detail__header">
        <div class="dev-detail__title-row">
          <h1 class="dev-detail__title">{p.title.clone()}</h1>
          <span class=format!(
            "dev-detail__status {}",
            status_class(&p.status),
          )>{status_label(&p.status)}</span>
        </div>
        <p class="dev-detail__desc">{p.description.clone()}</p>
      </header>

      {(p.slug == "lms-analysis").then(|| view! {
        <aside class="dev-detail__app-callout">
          <div>
            <span class="dev-detail__app-kicker">"PUBLIC ANALYSIS DEMO"</span>
            <h2>"Explore the LMS Lesson-Data Analysis"</h2>
            <p>"Inspect the questions, workflows, and privacy-safe product built around a real operational data shape."</p>
          </div>
          <a class="dev-detail__app-link" href="/demos/lms-analysis">
            "Open analysis app →"
          </a>
        </aside>
      })}

      {(p.slug == "lms-analysis").then(|| view! { <LmsShowcase /> })}

      {(p.slug == "lignum-iq").then(|| view! { <LignumShowcase /> })}

      <TechSection icons />
      <Links repo_url=p.repo_url live_url=p.live_url />
      <Screenshots shots=p.screenshots />

      {move || {
        readme
          .get()
          .flatten()
          .map(|html| {
            view! {
              <section class="dev-detail__readme">
                <h2 class="dev-detail__section-title">"README"</h2>
                <div class="dev-detail__readme-body markdown" inner_html=html />
              </section>
            }
          })
      }}

      <footer class="dev-detail__footer">
        <BackLink href="/dev" label="Back to Dev" />
      </footer>
    </article>
  }
}

// ── Root component ────────────────────────────────────────────────────────────

#[component]
pub fn Detail() -> impl IntoView {
  let params = use_params_map();
  let slug = move || params.with(|p| p.get("slug",).unwrap_or_default(),);

  // A server resource, not a local one: the record decides whether this page is a `404`, and a
  // status can only come from a render that happened on the server.
  let project = Resource::new(slug, |slug| async move {
    if slug.is_empty() {
      return Ok(None,);
    }
    get_project_by_slug(slug,).await
  },);

  view! {
    <Suspense fallback=move || {
      view! {
        <p class="dev-loading readable" aria-busy="true">
          "Loading project…"
        </p>
      }
        .into_any()
    }>
      {move || {
        project
          .get()
          .map(|res| match res {
            Ok(Some(p)) => view! { <Content p /> }.into_any(),
            Ok(None) => {
              mark_not_found();
              view! {
                <div class="dev-empty readable">
                  <h2>"Project Not Found"</h2>
                  <BackLink href="/dev" label="Back to Dev" />
                </div>
              }
                .into_any()
            }
            Err(e) => {
              view! {
                <div class="dev-empty readable">
                  <h2>"Something Went Wrong"</h2>
                  <p>{e.to_string()}</p>
                </div>
              }
                .into_any()
            }
          })
          .into_any()
      }}
    </Suspense>
  }
}
