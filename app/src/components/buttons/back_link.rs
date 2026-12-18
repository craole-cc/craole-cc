#![allow(clippy::must_use_candidate)]
use crate::prelude::*;

/// Inline "back" link with a left arrow (e.g. "← Home", "← Back to Dev").
///
/// Shared replacement for the per-page back anchors that detail pages used
/// to hand-roll. Section index pages (Dev/Art/Log) link back to `/` with
/// this; detail pages link back to their section index.
#[component]
pub fn BackLink(
  /// Destination URL.
  #[prop(default = "/")]
  href : &'static str,
  /// Visible label (the arrow is rendered for you).
  #[prop(default = "Home")]
  label : &'static str,
  /// Extra class(es), e.g. `back-link--spaced` or `back-link--on-photo`.
  #[prop(default = "")]
  extra_class : &'static str,
) -> impl IntoView {
  let class = if extra_class.is_empty() {
    "back-link".to_string()
  } else {
    format!("back-link {extra_class}")
  };

  view! {
    <a class=class href=href>
      <span class="back-link__arrow" aria-hidden="true">
        "←"
      </span>
      <span>{label}</span>
    </a>
  }
}
