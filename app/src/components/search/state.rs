use super::_prelude::*;

/// Whether the palette is open, shared through context.
///
/// The trigger belongs in the header and the overlay belongs at the root of the
/// shell. One component holding both was what put the overlay *inside* the
/// header — a fixed, `backdrop-filter`ed stacking context — where its dim layer
/// painted over the bar's own links and its panel was re-anchored to a 60px box.
/// A signal in context is what lets the two live apart.
#[derive(Clone, Copy)]
pub struct SearchContext {
  pub open : RwSignal<bool,>,
}

/// Provides [`SearchContext`] and mounts the palette beside the page.
///
/// Everything inside `children` can open the palette; only this layer renders
/// it, and it renders it as a sibling of the page rather than a descendant of
/// anything that could capture it.
#[component]
#[allow(clippy::must_use_candidate)]
pub fn SearchLayer(children : Children,) -> impl IntoView {
  let open = RwSignal::new(false,);
  provide_context(SearchContext { open },);

  view! {
    {children()}
    <SearchOverlay />
  }
}
