use super::_prelude::*;

const WORDS_PER_MINUTE : usize = 200;

#[cfg_attr(not(feature = "ssr"), allow(dead_code,))]
fn estimated_read_time(body : &str,) -> usize {
  let words = body.split_whitespace().count();
  words.div_ceil(WORDS_PER_MINUTE,).max(1,)
}

#[cfg_attr(not(feature = "ssr"), allow(dead_code,))]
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

/// A post whose body is already sanitised HTML.
///
/// Rendering needs a Markdown parser and an HTML sanitiser - with `ammonia` that
/// drags in html5ever - and running it in the browser shipped both, which is
/// more code than the article it renders.
#[derive(Debug, Clone, Serialize, Deserialize,)]
pub struct RenderedPost {
  pub post :         Post,
  pub body_html :    String,
  pub read_minutes : usize,
}

#[server(GetRenderedPost)]
pub async fn get_rendered_post(slug : String,) -> Result<Option<RenderedPost,>, ServerFnError,> {
  let Some(post,) = get_post_by_slug(slug,).await? else {
    return Ok(None,);
  };
  let body = article_body(&post.body,);
  Ok(Some(RenderedPost {
    read_minutes : estimated_read_time(&body,),
    body_html : render_markdown(&body,),
    post,
  },),)
}

#[component]
pub fn Post() -> impl IntoView {
  let params = use_params_map();
  let slug = move || params.with(|p| p.get("slug",).unwrap_or_default(),);

  let post = Resource::new(slug, |slug| async move {
    if slug.is_empty() {
      return Ok::<Option<RenderedPost,>, ServerFnError,>(None,);
    }
    get_rendered_post(slug,).await
  },);

  view! {
    <section class="readable page page--log-post">
      <nav aria-label="Breadcrumb">
        <BackLink href="/log" label="Back to Log" />
      </nav>
      <Suspense fallback=move || {
        view! { <p class="log-loading" aria-busy="true">"Loading post…"</p> }.into_any()
      }>
        {move || {
          post.get().map(|res| match res {
            Ok(Some(p)) => {
              let RenderedPost { post : p, body_html, read_minutes, } = p;
              // The title is the post's, so a link to this article previews as the article
              // rather than as the site. No excerpt means the site sentence is still a better
              // description than an empty tag.
              let head_title = page_title(&p.title,);
              let head_description =
                p.excerpt.clone().unwrap_or_else(|| SITE_DESCRIPTION.to_string(),);
              view! {
                <SiteHead title=head_title description=head_description />
                <article class="post">
                  {p.cover_url.map(|url| view! {
                    <figure class="post-hero">
                      <img class="post-hero__img" src=url alt=p.title.clone() loading="lazy" decoding="async" />
                    </figure>
                  })}
                  <header class="post__header">
                    <p class="post__meta">
                      {p.kind.clone()} " • " {p.published_at.unwrap_or_else(|| p.created_at.clone())}
                      " • " {read_minutes} " min read"
                    </p>
                    <h1 class="post__title">{p.title}</h1>
                    <AudioPlayer slug=p.slug.clone() />
                  </header>
                  <div class="post__body markdown" inner_html=body_html />
                  <footer class="post__footer">
                    <BackLink href="/log" label="Back to Log" />
                  </footer>
                </article>
              }.into_any()
            }
            Ok(None,) => {
              mark_not_found();
              view! {
                <SiteHead title=page_title("Post Not Found") description="This post may have moved or been removed." />
                <div class="log-empty">
                  <h2 class="log-empty__title">"Post Not Found"</h2>
                  <p class="log-empty__body">"This post may have moved or been removed."</p>
                  <BackLink href="/log" label="Back to Log" />
                </div>
              }
                .into_any()
            }
            Err(e) => view! {
              <div class="log-empty">
                <h2 class="log-empty__title">"Something Went Wrong"</h2>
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
