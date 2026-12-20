#![allow(clippy::must_use_candidate)]
use crate::prelude::{
  icons::*,
  *,
};

struct SocialEntry {
  default : Icon,
  hover :   Icon,
}

fn socials() -> Vec<SocialEntry,> {
  vec![
    SocialEntry {
      default : gmail::filled(),
      hover :   gmail::local(),
    },
    SocialEntry {
      default : github::filled(),
      hover :   github::local(),
    },
    SocialEntry {
      default : linkedin::filled(),
      hover :   linkedin::local(),
    },
    SocialEntry {
      default : whatsapp::filled(),
      hover :   whatsapp::local(),
    },
    SocialEntry {
      default : instagram::filled(),
      hover :   instagram::local(),
    },
    SocialEntry {
      default : facebook::filled(),
      hover :   facebook::local(),
    },
    SocialEntry {
      default : x::filled(),
      hover :   x::local(),
    },
  ]
}

#[component]
fn SocialIcon(default : Icon, hover : Icon,) -> impl IntoView {
  view! {
    <li>
      <a
        href=default.link()
        target="_blank"
        rel="noopener noreferrer"
        aria-label=default.label()
        title=default.tooltip()
        class="footer__social-link group"
      >
        <span class="footer__social-icon footer__social-icon--default">
          <IconRender icon=default class="footer__social-svg text-base" hidden=true />
        </span>
        <span class="footer__social-icon footer__social-icon--hover">
          <IconRender icon=hover class="footer__social-svg" hidden=true />
        </span>
      </a>
    </li>
  }
}

#[component]
pub fn Socials() -> impl IntoView {
  view! {
    <ul class="footer__socials">
      {socials()
        .into_iter()
        .map(|e| view! { <SocialIcon default=e.default hover=e.hover /> })
        .collect_view()}
    </ul>
  }
}
