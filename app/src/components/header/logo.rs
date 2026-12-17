#![allow(clippy::must_use_candidate)]
use crate::prelude::*;

#[component]
pub fn Logo() -> impl IntoView {
  view! {
    <a href="/" class="site-nav__logo" aria-label="Craole.CC — Home">
      <img
        class="site-nav__logo-mark site-nav__logo-mark--light"
        src="/icons/brand/craole-mark-light.svg"
        alt=""
        aria-hidden="true"
      />
      <img
        class="site-nav__logo-mark site-nav__logo-mark--dark"
        src="/icons/brand/craole-mark-dark.svg"
        alt=""
        aria-hidden="true"
      />
      <img
        class="site-nav__logo-lockup site-nav__logo-lockup--light"
        src="/icons/brand/craole-lockup-light.svg"
        alt=""
        aria-hidden="true"
      />
      <img
        class="site-nav__logo-lockup site-nav__logo-lockup--dark"
        src="/icons/brand/craole-lockup-dark.svg"
        alt=""
        aria-hidden="true"
      />
    </a>
  }
}
