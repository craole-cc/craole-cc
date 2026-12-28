#![allow(clippy::must_use_candidate)]
use {
  super::{
    Controls,
    Logo,
    PageNav,
  },
  crate::prelude::*,
};

#[component]
pub fn Header() -> impl IntoView {
  let location = use_location();
  let is_home = move || location.pathname.get() == "/";

  #[allow(unused_variables)]
  let (scrolled, set_scrolled,) = signal(false,);

  #[cfg(feature = "hydrate")]
  Effect::new(move || {
    let Some(vista,) = web_sys::window() else {
      return;
    };
    set_scrolled.set(vista.scroll_y().unwrap_or(0.0,) > 60.0,);
    let handler = Closure::<dyn Fn(),>::wrap(Box::new(move || {
      let y = window().and_then(|w| w.scroll_y().ok(),).unwrap_or(0.0,);
      set_scrolled.set(y > 60.0,);
    },) as Box<dyn Fn(),>,);
    let cb = handler.as_ref().unchecked_ref::<js_sys::Function>().clone();
    let _ = vista.add_event_listener_with_callback("scroll", &cb,);
    handler.forget();
  },);

  let (open, set_open,) = signal(false,);

  // The palette is open on top of the bar, so the bar says so: over the dim layer
  // its own translucent surface would read as a darker strip across the top.
  let SearchContext { open : palette, .. } = expect_context::<SearchContext,>();

  view! {
    <header class=move || {
      let mut class = String::from("site-nav");
      if scrolled.get() || !is_home() {
        class.push_str(" site-nav--scrolled");
      }
      if palette.get() {
        class.push_str(" site-nav--overlaid");
      }
      class
    }>
      <div class="site-nav__inner">
        <Logo />
        <PageNav open set_open />
        <Controls open set_open />
      </div>
    </header>
  }
}
