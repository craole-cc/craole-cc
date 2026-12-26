use crate::prelude::*;

struct Discipline {
  number :      &'static str,
  title :       &'static str,
  description : &'static str,
  path :        &'static str,
  /// Photograph slug, served from `/media/disciplines/` — never hotlinked, so a
  /// third party cannot take the card's background away and a canvas can read it.
  slug :        &'static str,
}

/// Card photographs, downloaded by `cargo xtask photos:fetch`.
const CARD_WIDTHS : &[u16] = &[600, 1000];

/// `/media/disciplines/<slug>-<width>.jpg`.
fn card_url(slug : &str, width : u16) -> String { format!("/media/disciplines/{slug}-{width}.jpg") }

/// Two declarations on purpose: a browser without `image-set` keeps the `url`,
/// and one with it picks by pixel density rather than viewport width. A 1x screen
/// downloads 600px for a card that is ~460 CSS px wide.
fn card_style(slug : &str,) -> String {
  format!(
    "background-image:url('{}');background-image:image-set(url('{}') 1x,url('{}') 2x)",
    card_url(slug, CARD_WIDTHS[1],),
    card_url(slug, CARD_WIDTHS[0],),
    card_url(slug, CARD_WIDTHS[1],),
  )
}

const DISCIPLINES: &[Discipline] = &[
  Discipline {
    number: "01",
    title: "Dev",
    description: "Architectural code built with precision and durability for complex problem-solving.",
    path: "/dev",
    slug: "dev",
  },
  Discipline {
    number: "02",
    title: "Art",
    description: "Visual narratives that transcend the screen. Exploring the intersection of digital medium and human emotion.",
    path: "/art",
    slug: "art",
  },
  Discipline {
    number: "03",
    title: "Log",
    description: "Documenting the journey. A technical repository of experiments, thoughts, and architectural insights.",
    path: "/log",
    slug: "log",
  },
];

#[component]
pub fn Disciplines() -> impl IntoView {
  view! {
    <section id="disciplines" class="disciplines" aria-labelledby="disciplines-title">
      // Every card is an h3; without this the first one follows the page h1.
      <h2 id="disciplines-title" class="sr-only">"Disciplines"</h2>
      {DISCIPLINES
        .iter()
        .map(|d| {
          view! {
            <article class="discipline">
              <a href=d.path>
                <div
                  class="discipline__bg"
                  style=card_style(d.slug)
                  data-card-src=card_url(d.slug, CARD_WIDTHS[1],)
                />
                <div class="discipline__inner">
                  <span class="discipline__number">{d.number}</span>
                  <div class="discipline__body">
                    <h3 class="discipline__title">{d.title}</h3>
                    <p class="discipline__description">{d.description}</p>
                  </div>
                </div>
              </a>
            </article>
          }
        })
        .collect_view()}
    </section>
  }
}
