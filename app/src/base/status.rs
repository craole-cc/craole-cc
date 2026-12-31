#![allow(clippy::must_use_candidate)]

/// Tell the server that this response is a `404`, not a `200`.
///
/// A page that says "Post Not Found" while answering `200` is a page a crawler will happily add to
/// the index, and a URL a link checker will call healthy. The router matched the shape of the URL
/// (`/log/<slug>`), so nothing upstream can tell that the record behind it is missing — only the
/// render knows, which is exactly where this is called.
///
/// This works because the framework reads `ResponseOptions` after the first chunk of the response
/// is rendered. Detail routes are declared `SsrMode::Async` for the same reason: out-of-order
/// streaming sends the shell with a "Loading…" fallback first, and the not-found branch would only
/// run after the status had already been sent.
pub fn mark_not_found() {
  #[cfg(feature = "ssr")]
  {
    use {
      http::StatusCode,
      leptos::prelude::use_context,
      leptos_axum::ResponseOptions,
    };

    if let Some(options,) = use_context::<ResponseOptions>() {
      options.set_status(StatusCode::NOT_FOUND,);
    }
  }
}
