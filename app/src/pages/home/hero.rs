use {
  crate::prelude::*,
  std::{
    cell::Cell,
    rc::Rc,
    time::Duration,
  },
};

const SLIDES : &[&str] = &[
  // Bridges
  "https://images.unsplash.com/photo-1433086966358-54859d0ed716?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1447752875215-b2761acb3c5d?auto=format&fit=crop&w=1920&q=80",
  // Beaches
  "https://images.unsplash.com/photo-1507525428034-b723cf961d3e?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1519046904884-53103b34b206?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1559128010-7c1ad6e1b6a5?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1552465011-b4e21bf6e79a?auto=format&fit=crop&w=1920&q=80",
  // Rivers & Waterfalls
  "https://images.unsplash.com/photo-1546587348-d12660c30c50?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1586348943529-beaae6c28db9?auto=format&fit=crop&w=1920&q=80",
  // Mountains
  "https://images.unsplash.com/photo-1501854140801-50d01698950b?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1469474968028-56623f02e42e?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1506905925346-21bda4d32df4?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1464822759023-fed622ff2c3b?auto=format&fit=crop&w=1920&q=80",
  "https://images.unsplash.com/photo-1500534314209-a25ddb2bd429?auto=format&fit=crop&w=1920&q=80",
  // Ruins & Temples
  "https://images.unsplash.com/photo-1555400038-63f5ba517a47?auto=format&fit=crop&w=1920&q=80",
];

const SLIDE_SECS : f64 = 5.0;

/// Widths offered to the browser. A phone takes `640w`; the 1920w original is
/// only downloaded by a screen that can actually use it.
const SLIDE_WIDTHS : &[u16] = &[640, 828, 1080, 1440, 1920];

/// The hue sampler draws into a 128×128 canvas, so it reads a 128px rendition
/// instead of re-downloading the full-size photo (which cost 1.6 MB a slide).
const HUE_SAMPLE_WIDTH : u16 = 128;

/// How many slides may load before the carousel moves. The first paints the
/// hero, the second is ready for the first crossfade; every later slide is armed
/// one tick (5 s) before it appears.
const SLIDES_ARMED_ON_LOAD : usize = 2;

/// Stand-in for a slide that has not been armed: a 1×1 transparent GIF, so the
/// element occupies its place without ever touching the network.
const SLIDE_IDLE : &str =
  "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

/// The same Unsplash photo at another width.
fn at_width(src : &str, width : u16) -> String {
  src.replace("w=1920", &format!("w={width}"),)
}

fn slide_src(src : &str, index : usize, armed : usize) -> String {
  if index < armed { src.to_owned() } else { SLIDE_IDLE.to_owned() }
}

fn slide_srcset(src : &str, index : usize, armed : usize) -> String {
  if index >= armed {
    return String::new();
  }
  SLIDE_WIDTHS
    .iter()
    .map(|width| format!("{} {width}w", at_width(src, *width)))
    .collect::<Vec<_>>()
    .join(", ")
}

#[component]
pub fn Hero() -> impl IntoView {
  #[cfg_attr(not(feature = "hydrate"), allow(unused_variables))]
  let ThemeContext { set_hue, .. } = expect_context::<ThemeContext,>();

  // scrolled signal exists in all builds — only the Effect is hydrate-only
  let (scrolled, set_scrolled,) = signal(false,);
  // Slides the browser may load. Starts at two and rises as the carousel moves,
  // so a visit begins with one photo instead of fifteen.
  let (armed, set_armed,) = signal(SLIDES_ARMED_ON_LOAD,);

  #[cfg(feature = "hydrate")]
  {
    Effect::new(move |_| {
      let handler = Closure::<dyn Fn(),>::wrap(Box::new(move || {
        let y = window().and_then(|w| w.scroll_y().ok(),).unwrap_or(0.0,);
        set_scrolled.set(y > 50.0,);
      },) as Box<dyn Fn(),>,);
      let cb = handler.as_ref().unchecked_ref::<js_sys::Function>().clone();
      let _ = window().map(|w| w.add_event_listener_with_callback("scroll", &cb,),);
      handler.forget();
    },);

    let first = at_width(SLIDES[0], HUE_SAMPLE_WIDTH,);
    extract_hue_from_url(&first, move |hue| set_hue.set(hue,),);

    let slide_index = Rc::new(Cell::new(1_usize,),);
    set_interval(
      move || {
        let i = slide_index.get() % SLIDES.len();
        slide_index.set(i + 1,);
        // Arm one slide ahead of the one now on screen.
        set_armed.update(|count| {
          *count = (*count).max(i + 2,).min(SLIDES.len(),);
        },);

        let sample = at_width(SLIDES[i], HUE_SAMPLE_WIDTH,);
        extract_hue_from_url(&sample, move |hue| set_hue.set(hue,),);
      },
      Duration::from_secs_f64(SLIDE_SECS,),
    );
  }

  view! {
    <section class=move || if scrolled.get() { "hero hero--scrolled" } else { "hero" }>
      <figure class="hero__backdrop" aria-hidden="true">
        {SLIDES
          .iter()
          .enumerate()
          .zip((0u32..).map(|i| f64::from(i,) * SLIDE_SECS))
          .map(|((index, src), delay)| {
            let src = *src;
            view! {
              <img
                class="hero__slide"
                alt=""
                decoding="async"
                sizes="100vw"
                style=format!("animation-delay:{delay}s")
                src=move || slide_src(src, index, armed.get(),)
                srcset=move || slide_srcset(src, index, armed.get(),)
              />
            }
          })
          .collect_view()}
        <span class="hero__scrim" />
        <span class="hero__noise" />
      </figure>

      <article class="hero__content">
        <h1 class="hero__headline">
          <span>{AUTHOR_FIRSTNAME}" "</span>
          <em>{AUTHOR_ALIAS}</em>
          <span>" "{AUTHOR_SURNAME}</span>
        </h1>

        <p class="hero__sub">"Creative engineering & visual narrative"</p>
      </article>

      <a
        href="#disciplines"
        class="hero__scroll"
        class:hero__scroll--scrolled=move || scrolled.get()
        aria-label="Scroll down to explore"
      >
        <span class="hero__scroll-label" aria-hidden="true">
          "SCROLL"
        </span>
        <span class="hero__scroll-line" aria-hidden="true" />
      </a>
    </section>
  }
}
