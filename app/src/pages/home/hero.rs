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

/// The same Unsplash photo at another width.
fn at_width(src : &str, width : u16) -> String {
  src.replace("w=1920", &format!("w={width}"),)
}

/// Give a slide its URL. Called from the carousel timer once the page is
/// running — deliberately *not* through a reactive attribute: a per-image
/// closure subscribing to a signal stopped the rest of the page hydrating.
#[cfg(feature = "hydrate")]
fn arm_slide(index : usize) {
  let Some(document,) = window().and_then(|w| w.document(),) else {
    return;
  };
  // Addressed by id: the curated web-sys feature set here has no NodeList.
  let Some(element,) = document.get_element_by_id(&format!("hero-slide-{index}"),) else {
    return;
  };
  let Some(src,) = SLIDES.get(index,) else {
    return;
  };

  let url = at_width(src, viewport_width(),);
  let style = element.get_attribute("style",).unwrap_or_default();
  let _ = element.set_attribute("style", &format!("{style}background-image:url('{url}');"),);
}

/// Show one slide and hide the rest. A transition, not an animation: an
/// animation that never ends keeps the compositor painting for the life of the
/// page.
#[cfg(feature = "hydrate")]
fn set_active(index : usize) {
  let Some(document,) = window().and_then(|w| w.document(),) else {
    return;
  };
  for slide in 0 .. SLIDES.len() {
    let Some(element,) = document.get_element_by_id(&format!("hero-slide-{slide}"),) else {
      continue;
    };
    let classes = element.class_list();
    if slide == index {
      let _ = classes.add_1("hero__slide--active",);
    } else {
      let _ = classes.remove_1("hero__slide--active",);
    }
  }
}

/// The narrowest source that still covers this viewport. A background cannot
/// carry a `srcset`, so the width is chosen here instead.
#[cfg(feature = "hydrate")]
fn viewport_width() -> u16 {
  let width = window()
    .and_then(|w| w.inner_width().ok(),)
    .and_then(|value| value.as_f64(),)
    .unwrap_or(1280.0,);
  for candidate in SLIDE_WIDTHS {
    if f64::from(*candidate,) >= width {
      return *candidate;
    }
  }
  SLIDE_WIDTHS.last().copied().unwrap_or(1920,)
}

#[component]
pub fn Hero() -> impl IntoView {
  #[cfg_attr(not(feature = "hydrate"), allow(unused_variables))]
  let ThemeContext { set_hue, .. } = expect_context::<ThemeContext,>();

  // scrolled signal exists in all builds — only the Effect is hydrate-only
  let (scrolled, set_scrolled,) = signal(false,);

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

    // Slide 0 paints the hero; slide 1 is the first crossfade, five seconds
    // away, so fetch it as soon as the page is running.
    if SLIDES.len() > 1 {
      arm_slide(1,);
    }
    // The poster ships at a phone-sized width; give a wide screen its own.
    if viewport_width() > SLIDE_WIDTHS[0] {
      arm_slide(0,);
    }

    let slide_index = Rc::new(Cell::new(1_usize,),);
    set_interval(
      move || {
        let i = slide_index.get() % SLIDES.len();
        slide_index.set(i + 1,);
        // Arm the slide that follows the one now on screen.
        arm_slide((i + 1) % SLIDES.len(),);
        set_active(i,);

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
          .map(|(index, src)| {
            // Every slide is a painted background, the poster included. The
            // poster carries its image in the markup so it paints with the page,
            // and a background never becomes an LCP candidate - the <img> that
            // used to sit here was itself the element being timed.
            let src : &'static str = *src;
            let style = if index == 0 {
              format!("background-image:url('{}')", at_width(src, SLIDE_WIDTHS[0],))
            } else {
              String::new()
            };
            let class = if index == 0 {
              "hero__slide hero__slide--bg hero__slide--active"
            } else {
              "hero__slide hero__slide--bg"
            };
            view! {
              <div id=format!("hero-slide-{index}") class=class style=style></div>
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
