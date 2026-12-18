use crate::prelude::*;

#[component]
#[must_use]
pub fn Vision() -> impl IntoView {
  view! {
    <section class="vision">
      <div class="vision__inner">
        <div class="vision__label">
          <span>"The Vision"</span>
        </div>
        <div class="vision__statement">
          <p>
            "Raised on rhythm, shaped by design, and grounded in craft, I carried the habits of a professional musician, listening closely, practicing deliberately, and collaborating under pressure, into every role since, and now reliable software and data systems. Same motifs, different arrangements."
          </p>
        </div>
      </div>
    </section>
  }
}
