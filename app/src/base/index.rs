#![allow(clippy::must_use_candidate)]
use crate::prelude::*;

/// The stylesheet URL carries a token, and `/pkg/` URLs with `?v=` are served
/// `immutable` (see `cache_policy` in the backend). A hand-written token froze
/// every returning browser at whatever deploy last edited it: the HTML grew new
/// hero markup while the CSS stayed old, and the hero rendered as a black block
/// because no rule gave `.hero__slide` a position or a background size.
///
/// Release builds therefore version the stylesheet by revision, so every deploy
/// is a new URL. Debug builds keep a fixed token: `cargo leptos watch` rebuilds
/// the CSS constantly, and an immutable URL would serve the first copy of the
/// session for the rest of it.
#[cfg(not(debug_assertions))]
const STYLESHEET_HREF : &str = concat!("/pkg/craole-cc.css?v=", env!("BUILD_REVISION"));
#[cfg(debug_assertions)]
const STYLESHEET_HREF : &str = "/pkg/craole-cc.css?v=dev";

#[component]
pub fn App() -> impl IntoView {
  provide_meta_context();

  // Tell the outside world the page is interactive. The browser tests wait for
  // this instead of guessing when hydration finished; a click that lands before
  // it is simply lost, which is how a passing suite becomes flaky.
  #[cfg(feature = "hydrate")]
  Effect::new(|_| {
    if let Some(html,) = window()
      .and_then(|w| w.document(),)
      .and_then(|d| d.document_element(),)
    {
      let _ = html.set_attribute("data-hydrated", "true",);
    }
  });

  view! {
    <Stylesheet id="leptos" href=STYLESHEET_HREF />
    <Title text="Craole-CC" />
    <ThemeProvider>
      <Router>
        <Header />
        <main>
          <Routes fallback=|| "Page not found.".into_view()>
            <Route path=StaticSegment("") view=HomePage />
            <Route path=StaticSegment("dev") view=DevPage />
            // Keep old bookmarks useful while consolidating Data into Dev.
            <Route path=StaticSegment("data") view=DevPage />
            <Route path=(StaticSegment("dev"), ParamSegment("slug")) view=DevDetail />
            <Route path=StaticSegment("art") view=ArtPage />
            <Route path=(StaticSegment("art"), ParamSegment("slug")) view=ArtDetail />
            <Route path=StaticSegment("log") view=LogPage />
            <Route path=(StaticSegment("log"), ParamSegment("slug")) view=LogPost />

            <Route path=StaticSegment("admin") view=AdminPage />
          </Routes>
        </main>
        <Footer />
      </Router>
    </ThemeProvider>
  }
}

/// The headline is the largest paint, and it swaps to Petrona when the font
/// arrives - which, on a slow link, is after the WASM has taken the bandwidth.
/// Preloading asks for it first. It has to be scripted: `as` and `type` are Rust
/// keywords the `view!` macro rejects, and a `<div>` carrying the tags as raw
/// HTML shifts the hydration cursor, which takes the whole app down.
const FONT_PRELOADS_JS : &str = r#"
for (const href of [
  "/fonts/petrona-latin-variable-italic.woff2",
  "/fonts/petrona-latin-variable-normal.woff2",
]) {
  const link = document.createElement("link");
  link.rel = "preload";
  link.as = "font";
  link.type = "font/woff2";
  link.crossOrigin = "anonymous";
  link.href = href;
  document.head.appendChild(link);
}
"#;

pub fn shell(options : LeptosOptions,) -> impl IntoView {
  view! {
    <!DOCTYPE html>
    <html lang="en">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="build:version" content=VERSION />
        <meta name="build:branch" content=BRANCH />
        <meta name="build:revision" content=REVISION />
        <link rel="icon" type="image/svg+xml" href="/icons/brand/favicon.svg" />
        <link rel="icon" href="/icons/brand/favicon.ico" sizes="any" />
        <link rel="apple-touch-icon" href="/icons/brand/apple-touch-icon.png" />
        <meta
          name="description"
          content="Craig “Craole” Cole — creative engineering and visual narrative. Projects, writing, and art."
        />
        <AutoReload options=options.clone() />
        <HydrationScripts options />
        <MetaTags />

        // ? inner_html is required — text nodes inside view! are
        // ? HTML-escaped, so plain string content never executes
        <script inner_html=THEME_INIT />
        <script inner_html=FONT_PRELOADS_JS />
      </head>
      <body>
        <App />
      </body>
    </html>
  }
}
