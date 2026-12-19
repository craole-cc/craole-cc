#![allow(clippy::must_use_candidate)]
use crate::prelude::*;

#[component]
pub fn App() -> impl IntoView {
  provide_meta_context();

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
        // The hero headline is the first text painted; fetch its face alongside
        // the document instead of after the stylesheet parses.
        <link
          rel="preload"
          href="/fonts/petrona-latin-variable-normal.woff2"
          as="font"
          type="font/woff2"
          crossorigin="anonymous"
        />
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
        <App />
      </body>
    </html>
  }
}
