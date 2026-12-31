use crate::prelude::*;

/// The page a broken or retired link lands on.
///
/// It replaced a fallback that rendered the string `Page not found.` inside the site layout with no
/// title of its own, no way back, and a `<title>` inherited from the shell.
#[component]
pub fn NotFound() -> impl IntoView {
  // The fallback handler already answers 404 for an unrouted path; saying it here too means the
  // status follows the page rather than the route that happened to reach it.
  mark_not_found();

  view! {
    <SiteHead title="Page Not Found · Craole.CC" description="There is no page at this address." />

    <section class="readable page page--not-found">
      <header class="page__header">
        <h1 class="page__title">"Page Not Found"</h1>
        <p class="page__sub">
          "There is no page at this address. It may have moved, or it may never have existed."
        </p>
      </header>

      <BackLink href="/" label="Back to Home" />

      // One dead link should not be a dead end: the sections are listed here so a mistyped URL
      // costs a click instead of a back button and a guess.
      <nav class="page__links" aria-label="Sections">
        <BackLink href="/dev" label="Dev" />
        <BackLink href="/art" label="Art" />
        <BackLink href="/log" label="Log" />
      </nav>
    </section>
  }
}