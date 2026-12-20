#![allow(clippy::must_use_candidate)]
use crate::prelude::*;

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
    <Stylesheet id="leptos" href="/pkg/craole-cc.css?v=brand-0193bc" />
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
/// `rel="preload"` asks for it first, but `as` and `type` are Rust keywords that
/// the `view!` macro rejects, so the tags go in as raw HTML the same way
/// `THEME_INIT` does. Browsers honour preload links in the body.
const FONT_PRELOADS : &str = concat!(
  r#"<link rel="preload" as="font" type="font/woff2" crossorigin="anonymous"
     href="/fonts/petrona-latin-variable-italic.woff2">"#,
  r#"<link rel="preload" as="font" type="font/woff2" crossorigin="anonymous"
     href="/fonts/petrona-latin-variable-normal.woff2">"#,
);

pub fn shell(options : LeptosOptions,) -> impl IntoView {
  view! {
    <!DOCTYPE html>
    <html lang="en">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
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
      </head>
      <body>
        <div class="sr-only" inner_html=FONT_PRELOADS></div>
        <App />
      </body>
    </html>
  }
}
