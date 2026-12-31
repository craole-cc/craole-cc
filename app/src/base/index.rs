#![allow(clippy::must_use_candidate)]
use {
  crate::prelude::*,
  leptos_meta::HashedStylesheet,
};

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
    // No `<Title>` here. Each page declares its own through `<SiteHead>`, and a shell title
    // would be the one a crawler or a link preview reads on every route.
    <ThemeProvider>
      <Router>
        <SearchLayer>
          <HeaderShell />
          <main>
            <Routes fallback=NotFound>
              <Route path=StaticSegment("") view=HomePage />
              <Route path=StaticSegment("dev") view=DevPage />
              // Keep old bookmarks useful while consolidating Data into Dev.
              <Route path=StaticSegment("data") view=DevPage />
              // `ssr=Async` on the detail routes: the record decides the status, and the status is
              // written after the first streamed chunk. Out-of-order streaming would send the
              // "Loading…" shell first, so a missing post would answer 200 before its own render
              // could say otherwise. Rendering in one sweep also puts the article in the first byte.
              <Route path=(StaticSegment("dev"), ParamSegment("slug")) view=DevDetail ssr=SsrMode::Async />
              <Route path=StaticSegment("art") view=ArtPage />
              <Route path=(StaticSegment("art"), ParamSegment("slug")) view=ArtDetail ssr=SsrMode::Async />
              <Route path=StaticSegment("log") view=LogPage />
              <Route path=(StaticSegment("log"), ParamSegment("slug")) view=LogPost ssr=SsrMode::Async />

              <Route path=StaticSegment("admin") view=AdminPage />
            </Routes>
          </main>
          <Footer />
        </SearchLayer>
      </Router>
    </ThemeProvider>
  }
}

/// The pages that are not the home page get the header at the shell.
///
/// The home page does not: its header is rendered *inside* the hero, because a
/// fixed bar has no background of its own — its background is the page behind it,
/// and the page behind the bar at the top of the home page is the hero. Outside
/// the hero, contrast tooling resolves the bar against the document instead, where
/// a transparent header over a light page reads as white-on-white no matter what
/// photograph is actually under it. That is the whole reason the bar spent an
/// afternoon as a dark band and then a grey one.
#[component]
fn HeaderShell() -> impl IntoView {
  let location = use_location();
  let at_home = move || location.pathname.get() == "/";

  view! {
    <Show when=move || !at_home()>
      <Header />
    </Show>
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
        // The description lives on the page, not here: `<MetaTags />` below emits whatever the
        // route declared, and a second copy written into the shell would be the one a crawler
        // reads — the same generic sentence on every URL.
        // `HashedStylesheet`, not a hand-written `href`: cargo-leptos renames
        // the CSS to `craole-cc.<hash>.css` and records the hash in `hash.txt`
        // beside the server binary. This reads it and emits that URL, so a
        // deploy cannot pair new markup with a stylesheet a browser cached under
        // a token that never changed.
        <HashedStylesheet id="leptos" options=options.clone() />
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
