use super::_prelude::*;

const WORDS_PER_MINUTE : usize = 200;

fn estimated_read_time(body : &str,) -> usize {
  let words = body.split_whitespace().count();
  words.div_ceil(WORDS_PER_MINUTE,).max(1,)
}

fn article_body(body : &str,) -> String {
  let lines = body.lines().collect::<Vec<_,>>();
  let Some(first_index,) = lines.iter().position(|line| !line.trim().is_empty(),) else {
    return String::new();
  };
  let start = if lines[first_index].trim().starts_with("# ",) {
    first_index + 1
  } else {
    first_index
  };
  lines[start ..].join("\n",)
}

#[component]
fn AudioPlayer(slug : String,) -> impl IntoView {
  let source = format!("/audio/{slug}.mp3");
  view! {
    <div class="post__audio" aria-label="Article audio">
      <span class="post__audio-label">"Listen to this article"</span>
      <audio class="post__audio-player" controls preload="metadata">
        <source src=source.clone() type="audio/mpeg" />
        "Your browser does not support the audio player."
      </audio>
      <a class="post__audio-download" href=source download>
        "Download audio"
      </a>
    </div>
  }
}

#[component]
pub fn Post() -> impl IntoView {
  let params = use_params_map();
  let slug = move || params.with(|p| p.get("slug",).unwrap_or_default(),);

  let post = Resource::new(slug, |slug| async move {
    if slug.is_empty() {
      return Ok::<Option<Post,>, ServerFnError,>(None,);
    }
    get_post_by_slug(slug,).await
  },);

  view! {
    <section class="readable page page--log-post">
      <nav aria-label="Breadcrumb">
        <BackLink href="/log" label="Back to Log" extra_class="back-link--spaced" />
      </nav>
      <Suspense fallback=move || {
        view! { <p class="log-loading" aria-busy="true">"Loading post…"</p> }.into_any()
      }>
        {move || {
          post.get().map(|res| match res {
            Ok(Some(p)) => {
              let body = article_body(&p.body,);
              view! {
                <article class="post">
                  {p.cover_url.map(|url| view! {
                    <figure class="post-hero">
                      <img class="post-hero__img" src=url alt=p.title.clone() loading="lazy" decoding="async" />
                    </figure>
                  })}
                  <header class="post__header">
                    <p class="post__meta">
                      {p.kind.clone()} " • " {p.published_at.unwrap_or_else(|| p.created_at.clone())}
                      " • " {estimated_read_time(&body)} " min read"
                    </p>
                    <h1 class="post__title">{p.title}</h1>
                    <AudioPlayer slug=p.slug.clone() />
                  </header>
                  <div class="post__body markdown" inner_html=render_markdown(&body) />
                  <footer class="post__footer">
                    <BackLink href="/log" label="Back to Log" />
                  </footer>
                </article>
              }.into_any()
            }
            Ok(None) => view! {
              <div class="log-empty">
                <h2 class="log-empty__title">"Post not found."</h2>
                <p class="log-empty__body">"This post may have moved or been removed."</p>
                <BackLink href="/log" label="Back to Log" />
              </div>
            }.into_any(),
            Err(e) => view! {
              <div class="log-empty">
                <h2 class="log-empty__title">"Something went wrong."</h2>
                <p class="log-empty__body">{e.to_string()}</p>
                <BackLink href="/log" label="Back to Log" />
              </div>
            }.into_any(),
          }).into_any()
        }}
      </Suspense>
    </section>
  }
}

#[cfg(test)]
mod tests {
  use super::{
    article_body,
    estimated_read_time,
  };

  #[test]
  fn read_time_rounds_up_and_floors_at_one() {
    assert_eq!(estimated_read_time(""), 1);
    assert_eq!(estimated_read_time(&"word ".repeat(200,),), 1);
    assert_eq!(estimated_read_time(&"word ".repeat(201,),), 2);
  }

  #[test]
  fn article_body_skips_leading_blanks_and_title() {
    let body = article_body("\n\n# Title\n\nBody text");
    assert!(body.contains("Body text"));
    assert!(!body.contains("Title"));
  }

  #[test]
  fn article_body_keeps_body_without_title() {
    assert_eq!(article_body("Just a body."), "Just a body.");
  }
}
