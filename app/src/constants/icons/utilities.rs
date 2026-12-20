use {
  super::{
    Icon,
    Source,
  },
  crate::prelude::*,
};

#[component]
#[allow(clippy::must_use_candidate)]
pub fn Render(
  icon : Icon,
  #[prop(optional, into)] class : Option<String,>,
  #[prop(optional)] hidden : bool,
) -> impl IntoView {
  let extra = class.unwrap_or_default();
  let iclass = icon.class;
  let final_class = if extra.is_empty() {
    icon.class.to_string()
  } else {
    format!("{iclass} {extra}")
  };

  match icon.source {
    // `icondata` renders `<svg role="img">` with no text alternative, so an
    // icon whose parent already has an accessible name has to be hidden here.
    | Source::Leptos(ico,) if hidden => view! {
      <div class=final_class aria-hidden="true" title=icon.tooltip>
        <LeptosIcon icon=ico />
      </div>
    }
    .into_any(),

    | Source::Leptos(ico,) => view! {
      <div class=final_class aria-label=icon.label title=icon.tooltip>
        <LeptosIcon icon=ico />
      </div>
    }
    .into_any(),

    | Source::Local(src,) => view! {
      <img
        src=src
        class=final_class
        alt=icon.label
        title=icon.tooltip
        loading="lazy"
        onerror="this.style.display='none'"
      />
    }
    .into_any(),

    | Source::Empty => view! { <span /> }.into_any(),
  }
}
