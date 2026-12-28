use super::_prelude::*;

/// The palette's trigger, which lives in the header while the palette it opens
/// does not — see [`SearchContext`].
#[component]
#[allow(clippy::must_use_candidate)]
pub fn Trigger() -> impl IntoView {
  let SearchContext { open, .. } = expect_context::<SearchContext,>();

  view! {
    <button
      class="spotlight__trigger"
      title="Search (⌘K)"
      on:click=move |_| open.set(true,)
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
        <circle cx="11" cy="11" r="8" />
        <line x1="21" y1="21" x2="16.65" y2="16.65" />
      </svg>
      <span class="sr-only">"Search "</span>
      <span class="spotlight__shortcut">"⌘K"</span>
    </button>
  }
}
