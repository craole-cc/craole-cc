#![allow(clippy::must_use_candidate)]
use {
  crate::prelude::*,
  leptos_meta::Meta,
};

/// Format a page title the way the site signs itself: `Log · Craole.CC`.
///
/// One function, so a change of separator — or of the site name — cannot leave half the pages
/// signing themselves one way and half another.
pub fn page_title(page : &str,) -> String { format!("{page} · {SITE_NAME}") }

/// The `<title>` and description for one page.
///
/// Exactly one route renders at a time, so exactly one [`SiteHead`] renders at a time. That is why
/// this needs none of leptos_meta's de-duplication: the page on screen is the page that declares
/// the head. Before it existed, the shell declared one `<title>` for every route, so a shared
/// article previewed as the site name and search results read identically across the site.
#[component]
pub fn SiteHead(
  /// The page's own title, already formatted with [`page_title`] — or hand-written for the home
  /// page, which is the one page that names the site.
  #[prop(into)] title :       String,
  /// What this page is about, in one sentence. Read by search engines and link previews.
  #[prop(into)] description : String,
) -> impl IntoView {
  view! {
    <Title text=title />
    <Meta name="description" content=description />
  }
}