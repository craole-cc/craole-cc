use {
  crate::prelude::*,
  std::{
    cell::{
      Cell,
      RefCell,
    },
    rc::Rc,
    time::Duration,
  },
};

#[cfg(feature = "hydrate")]
use {
  wasm_bindgen_futures::JsFuture,
  web_sys::HtmlImageElement,
};

/// Hero photographs, in the order the carousel shows them.
///
/// They are served from this origin: `cargo xtask hero:fetch` downloads each one
/// from Unsplash into `assets/media/hero/` at every entry in `SLIDE_WIDTHS`. They
/// used to be hotlinked, which made the carousel's only failure mode invisible —
/// a third party that stops answering (an ad-blocker, a privacy shield, a rate
/// limit, an outage) leaves every slide unloaded, and the carousel parks on the
/// poster looking like a working carousel between fades.
const SLIDES : &[&str] = &[
  // Bridges
  "bridge-01",
  "bridge-02",
  // Beaches
  "beach-01",
  "beach-02",
  "beach-03",
  "beach-04",
  // Rivers & Waterfalls
  "river-01",
  "waterfall-01",
  // Mountains
  "mountain-01",
  "mountain-02",
  "mountain-03",
  "mountain-04",
  // Ruins & Temples
  "ruins-01",
  "ruins-02",
];

const SLIDE_SECS : f64 = 5.0;

/// Widths fetched for each slide. A phone takes `828`; the `1600` rendition is
/// only downloaded by a screen that can use it. 1600 rather than 1920 because the
/// hero is a full-bleed background under a scrim: at this scale the extra pixels
/// were a megabyte a slide on the busiest photograph.
const SLIDE_WIDTHS : &[u16] = &[828, 1600];

/// How many slides past the visible one are fetched ahead. Arming one slide five
/// seconds before it is needed is a black hero on a slow connection; three is
/// fifteen seconds of slack.
#[cfg(feature = "hydrate")]
const SLIDE_LOOKAHEAD : usize = 3;

/// Per-slide load state. `SLIDE_READY` means the bytes are here and the
/// background is applied — the only state the carousel will fade to.
#[cfg(feature = "hydrate")]
const SLIDE_IDLE : u8 = 0;
#[cfg(feature = "hydrate")]
const SLIDE_REQUESTED : u8 = 1;
#[cfg(feature = "hydrate")]
const SLIDE_READY : u8 = 2;
#[cfg(feature = "hydrate")]
const SLIDE_FAILED : u8 = 3;

/// `/media/hero/<slug>-<width>.jpg` — same origin, so the carousel cannot be
/// starved by a third party, and the hue sampler can read the bytes (a canvas
/// drawn from another origin is tainted unless that origin opts into CORS, which
/// is why the theme colour could fail silently too).
fn slide_url(slug : &str, width : u16) -> String { format!("/media/hero/{slug}-{width}.jpg") }

/// Fetch a slide, and paint it only once its bytes have arrived.
///
/// Painting from `onload` is what keeps the hero from going black, together with
/// the readiness gate in the carousel tick: a slide still in flight is not
/// painted, and the carousel will not fade to it. A slide that never loads is
/// stepped over instead of being shown as an empty rectangle over `.hero`'s own
/// `#0d1117`.
///
/// The background is *set*, never appended to. Measured, not assumed: Chromium
/// serialises the style attribute back with a trailing `;`, so appending also
/// happened to work there — but two declarations for one property is a
/// last-one-wins coincidence, not an invariant.
#[cfg(feature = "hydrate")]
fn arm_slide(index : usize, states : &Rc<RefCell<Vec<u8>>>,) {
  if slide_state(states, index,) != SLIDE_IDLE {
    return;
  }
  let Some(document,) = window().and_then(|w| w.document(),) else {
    return;
  };
  // Addressed by id: the curated web-sys feature set here has no NodeList.
  let Some(element,) = document.get_element_by_id(&format!("hero-slide-{index}"),) else {
    return;
  };
  let Some(slug,) = SLIDES.get(index,) else {
    return;
  };
  let Ok(image,) = HtmlImageElement::new() else {
    return;
  };

  if let Some(state,) = states.borrow_mut().get_mut(index,) {
    *state = SLIDE_REQUESTED;
  }

  let url = slide_url(slug, viewport_width(),);
  let painted = url.clone();
  let ready_states = Rc::clone(states,);
  // `onload` means the bytes arrived, not that there is a bitmap to paint. The
  // background used to be set right here, and because the fade starts on the
  // class change rather than on the paint, the incoming slide could be opaque
  // and blank until the decoder caught up - the hero's own `#0d1117` for as long
  // as a megabyte of JPEG takes to decode on a phone. `decode()` resolves when
  // the frame is ready, so the fade only ever starts towards something visible.
  let decode_target = image.clone();
  let ready = Closure::once(move || {
    spawn_local(async move {
      // Rejects rather than throws when the bytes are not decodable; the slide
      // then stays unpainted and the readiness gate steps over it.
      let _ = JsFuture::from(decode_target.decode(),).await;
      let _ = element.set_attribute("style", &format!("background-image:url('{painted}');"),);
      if let Some(state,) = ready_states.borrow_mut().get_mut(index,) {
        *state = SLIDE_READY;
      }
    },);
  },);

  let failed_states = Rc::clone(states,);
  let failed = Closure::once(move || {
    if let Some(state,) = failed_states.borrow_mut().get_mut(index,) {
      *state = SLIDE_FAILED;
    }
  },);

  image.set_onload(Some(ready.as_ref().unchecked_ref::<js_sys::Function>(),),);
  image.set_onerror(Some(failed.as_ref().unchecked_ref::<js_sys::Function>(),),);
  // The callbacks live as long as the image load, which is the page's lifetime.
  ready.forget();
  failed.forget();
  image.set_src(&url,);
}

/// Copied out of the `RefCell` so a caller never holds a borrow while arming.
#[cfg(feature = "hydrate")]
fn slide_state(states : &Rc<RefCell<Vec<u8>>>, index : usize,) -> u8 {
  states.borrow().get(index,).copied().unwrap_or(SLIDE_FAILED,)
}

/// Move the carousel one slide, without ever uncovering the backdrop.
///
/// `entering` fades in *above* `showing`, which stays opaque underneath until the
/// change is over, so the hero is fully covered for the whole 1.5s. Fading the two
/// at once is not the same thing: stacked half-faded layers multiply, and 0.5 over
/// 0.5 shows 0.75 of the photograph over `.hero`'s own `#0d1117` — a quarter of
/// the hero going dark in the middle of every change, which over a dark photograph
/// is the black frame this carousel kept being reported for.
///
/// `covered` is the slide that has spent a whole tick underneath an opaque one. It
/// is dropped here, in a single frame and without a transition, where it cannot be
/// seen: that keeps at most three layers alive however long the page runs.
///
/// A transition, not an animation: an animation that never ends keeps the
/// compositor painting for the life of the page.
#[cfg(feature = "hydrate")]
fn advance_slide(entering : usize, showing : usize, covered : Option<usize>,) {
  let Some(document,) = window().and_then(|w| w.document(),) else {
    return;
  };
  let classes_of = |index : usize| {
    document
      .get_element_by_id(&format!("hero-slide-{index}"),)
      .map(|element| element.class_list(),)
  };

  let retiring = covered
    .filter(|covered| *covered != entering && *covered != showing)
    .and_then(classes_of,);
  if let Some(classes,) = retiring {
    let _ = classes.remove_1("hero__slide--active",);
    let _ = classes.add_1("hero__slide--retiring",);
  }

  // Opaque now, so it no longer needs the top of the stack — and it must give the
  // height up in the same frame as the slide that replaces it takes it, or the
  // newcomer would fade in underneath.
  if let Some(classes,) = classes_of(showing,) {
    let _ = classes.remove_1("hero__slide--entering",);
  }

  if let Some(classes,) = classes_of(entering,) {
    let _ = classes.remove_1("hero__slide--retiring",);
    let _ = classes.add_1("hero__slide--entering",);
    let _ = classes.add_1("hero__slide--active",);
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

/// Paint the first slides, then start the crossfade timer.
///
/// Split out of `Hero` to keep the component readable; the ordering here is the
/// part that matters — arm before you fade, and fade only to what has arrived.
#[cfg(feature = "hydrate")]
fn start_carousel(set_hue : impl Fn(f64,) + Copy + 'static,) {
  // Sampled from the rendition the poster actually paints, so the sample is a
  // cache hit rather than a second download.
  let first = slide_url(SLIDES[0], viewport_width(),);
  extract_hue_from_url(&first, set_hue,);

  // The poster is painted from the markup, so it starts ready.
  let states = Rc::new(RefCell::new(vec![SLIDE_IDLE; SLIDES.len()]),);
  if let Some(first,) = states.borrow_mut().first_mut() {
    *first = SLIDE_READY;
  }
  let current = Rc::new(Cell::new(0_usize,),);
  // The slide that was showing before this one: still opaque, already covered.
  let covered : Rc<Cell<Option<usize>>> = Rc::new(Cell::new(None,),);

  for step in 1 ..= SLIDE_LOOKAHEAD {
    arm_slide(step % SLIDES.len(), &states,);
  }
  // The poster ships at a phone-sized width; a wide screen gets its own, and
  // the swap lands only once the larger rendition is decoded.
  if viewport_width() > SLIDE_WIDTHS[0] {
    if let Some(first,) = states.borrow_mut().first_mut() {
      *first = SLIDE_IDLE;
    }
    arm_slide(0, &states,);
  }

  set_interval(
    move || {
      // Fade only to a slide whose bytes have arrived. A slide still in flight
      // is the black hero this carousel used to show; a slide that failed is
      // skipped rather than waited for.
      let mut next = (current.get() + 1) % SLIDES.len();
      let mut checked = 0_usize;
      loop {
        match slide_state(&states, next,) {
          SLIDE_READY => break,
          SLIDE_FAILED => {
            next = (next + 1) % SLIDES.len();
            checked += 1;
            if checked >= SLIDES.len() {
              return;
            }
          }
          // Idle or still loading: stay on the current slide and try again.
          _ => return,
        }
      }

      let showing = current.get();
      current.set(next,);
      advance_slide(next, showing, covered.replace(Some(showing,),),);
      // Arm the slides that follow, so the next fade has seconds to spare.
      for step in 1 ..= SLIDE_LOOKAHEAD {
        arm_slide((next + step) % SLIDES.len(), &states,);
      }

      let sample = slide_url(SLIDES[next], viewport_width(),);
      extract_hue_from_url(&sample, set_hue,);
    },
    Duration::from_secs_f64(SLIDE_SECS,),
  );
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

    start_carousel(set_hue,);
  }

  view! {
    <section class=move || if scrolled.get() { "hero hero--scrolled" } else { "hero" }>
      // The bar belongs to the photograph it floats over, so it lives in here: it is
      // `position: fixed` and therefore does not take part in the hero's layout, but
      // it does sit inside the hero's own `#0d1117` in the document — which is what
      // gives the transparent bar a background that contrast tooling can resolve,
      // instead of the page's cream.
      <Header />

      <figure class="hero__backdrop" aria-hidden="true">
        {SLIDES
          .iter()
          .enumerate()
          .map(|(index, src)| {
            // Every slide is a painted background, the poster included. The
            // poster carries its image in the markup so it paints with the page,
            // and a background never becomes an LCP candidate - the <img> that
            // used to sit here was itself the element being timed.
            let style = if index == 0 {
              format!("background-image:url('{}')", slide_url(src, SLIDE_WIDTHS[0],))
            } else {
              String::new()
            };
            let class = if index == 0 {
              "hero__slide hero__slide--bg hero__slide--active"
            } else {
              "hero__slide hero__slide--bg"
            };
            view! {
              // `data-slide-src` is the URL this slide *intends* to paint, kept in
              // the markup so a stalled carousel can be read out of DevTools (and
              // out of a test) instead of inferred from what happens to be drawn.
              <div
                id=format!("hero-slide-{index}")
                class=class
                style=style
                data-slide-src=slide_url(src, SLIDE_WIDTHS[0],)
              ></div>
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
