#![allow(clippy::must_use_candidate)]
use crate::prelude::*;

/// The hash links to the commit, so a deployment can be traced from the page
/// itself. Builds from a tarball have no commit to point at.
///
/// Bracketed because the number and the identifier are different kinds of thing:
/// `v0.2.24 [fb585d6]` is a release and the exact tree it was built from, where
/// `v0.2.24 fb585d6` reads as one run-together value.
fn revision_link() -> AnyView {
  // Built as one string, not four adjacent views: `"["{REVISION}{DIRTY}"]"` renders
  // as `[4f5eefc ]`, because the empty `DIRTY` still occupies a text node and the
  // view macro keeps the whitespace between them.
  let label = format!("[{REVISION}{DIRTY}]",);
  if REVISION == "unknown" {
    return view! { <span>{label}</span> }.into_any();
  }
  view! {
    <a
      class="footer__build-revision"
      href=format!("{COMMIT_URL_PREFIX}{REVISION}")
      target="_blank"
      rel="noopener noreferrer"
    >
      {label}
    </a>
  }
  .into_any()
}

/// The branch, but only when this build is not from `main`: a branch build is not
/// the live site, and that is the one thing worth explaining in the credit line.
fn branch_suffix() -> Option<AnyView> {
  let branch = current_branch_label()?;
  Some(
    view! { <span class="footer__build-branch">" · "{branch}</span> }.into_any(),
  )
}

#[component]
pub fn Copyright() -> impl IntoView {
  view! {
    <div class="footer__copyright">
      <p class="footer__name">
        <span>{AUTHOR_FIRSTNAME}</span>
        <span class="footer__alias">" "{AUTHOR_ALIAS}" "</span>
        <span>{AUTHOR_SURNAME}</span>
      </p>
      <small class="footer__meta">
        <p>
          "Built with "
          <a
            href="https://www.rust-lang.org"
            target="_blank"
            rel="noopener noreferrer"
            class="footer__tech footer__tech--rust"
          >
            "Rust"
          </a> " & "
          <a
            href="https://leptos.dev"
            target="_blank"
            rel="noopener noreferrer"
            class="footer__tech footer__tech--leptos"
          >
            "Leptos"
          </a>
          <span class="footer__build">
            " · v"{VERSION}" "{revision_link()}{branch_suffix()}
          </span>
        </p>
        <p>"© "{COPYRIGHT_YEAR}" — All rights reserved"</p>
      </small>
    </div>
  }
}
