use crate::prelude::*;

struct Discipline {
  number :      &'static str,
  title :       &'static str,
  description : &'static str,
  path :        &'static str,
  image :       &'static str,
}

const DISCIPLINES: &[Discipline] = &[
  Discipline {
    number: "01",
    title: "Dev",
    description: "Architectural code built with precision and durability for complex problem-solving.",
    path: "/dev",
    image: "https://images.unsplash.com/photo-1587620962725-abab7fe55159?auto=format&fit=crop&w=1200&q=80",
  },
  Discipline {
    number: "02",
    title: "Art",
    description: "Visual narratives that transcend the screen. Exploring the intersection of digital medium and human emotion.",
    path: "/art",
    image: "https://images.unsplash.com/photo-1518998053901-5348d3961a04?auto=format&fit=crop&w=1200&q=80",
  },
  Discipline {
    number: "03",
    title: "Log",
    description: "Documenting the journey. A technical repository of experiments, thoughts, and architectural insights.",
    path: "/log",
    image: "https://images.unsplash.com/photo-1471107340929-a87cd0f5b5f3?auto=format&fit=crop&w=1200&q=80",
  },
];

#[component]
pub fn Disciplines() -> impl IntoView {
  view! {
    <section id="disciplines" class="disciplines">
      {DISCIPLINES
        .iter()
        .map(|d| {
          view! {
            <article class="discipline">
              <a href=d.path>
                <div class="discipline__bg" style=format!("background-image:url('{}')", d.image) />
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

/// Slim invite band that replaced the boxed "Areas" card grid.
///
/// Keeps the practice areas as one clean line of text and invites visitors
/// straight into the work, instead of repeating the Dev/Art/Log cards above
/// as another row of boxes.
#[component]
pub fn Explore() -> impl IntoView {
  view! {
    <section id="what-i-build" class="explore" aria-labelledby="explore-title">
      <h2 id="explore-title" class="explore__title">
        "Explore the work"
      </h2>
      <p class="explore__copy">
        "Full-Stack Development · Data and Business Intelligence · AI and Automation ·
        Infrastructure and systems."
      </p>
      <div class="explore__actions">
        <a class="explore__cta" href="/dev">
          "View projects →"
        </a>
        <a class="explore__link" href="/art">
          "Art"
        </a>
        <a class="explore__link" href="/log">
          "Log"
        </a>
      </div>
    </section>
  }
}
