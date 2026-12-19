#![allow(clippy::must_use_candidate)]
use super::_prelude::*;

#[component]
pub fn Home() -> impl IntoView {
  view! {
    <div id="home" class="home">
      <Hero />
      // The page landmark lives in `base::App`; a second `<main>` here broke the
      // single-landmark rule for assistive technology.
      <div class="readable">
        <Vision />
        <Disciplines />
      </div>
      <Highlights />
    </div>
  }
}
