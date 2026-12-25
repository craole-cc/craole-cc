//! The identity of this build, so a deployment can be told apart from the next
//! one. `app/build.rs` fills these in at compile time.

/// Version from `Cargo.toml`.
pub const VERSION : &str = env!("CARGO_PKG_VERSION");

/// Branch the build came from, or `unknown` outside a checkout.
pub const BRANCH : &str = env!("BUILD_BRANCH");

/// Short commit hash of the build.
pub const REVISION : &str = env!("BUILD_REVISION");

/// `-dirty` when the tree had uncommitted changes at build time.
pub const DIRTY : &str = env!("BUILD_DIRTY");

/// The commit this build came from, as a link — or plain text when there is no
/// repository to point at.
pub const COMMIT_URL_PREFIX : &str = "https://github.com/craole-cc/craole-cc/commit/";

/// The branch to name in the footer, or `None` when naming it says nothing.
///
/// `main` is the line every visitor is already on, and `unknown` is a tarball
/// build with no repository behind it; in both cases the branch is noise. Any
/// other branch means this build is *not* the live site, which is worth saying —
/// that is the one case where a wrong deployment needs explaining.
#[must_use]
pub fn branch_label(branch : &str,) -> Option<&str> {
  match branch {
    "" | "main" | "master" | "unknown" => None,
    other => Some(other,),
  }
}

/// [`branch_label`] for the build that is running.
#[must_use]
pub fn current_branch_label() -> Option<&'static str> { branch_label(BRANCH,) }

/// `v0.2.24 main 5067313` — one line, for logs and reports.
#[must_use]
pub fn stamp() -> String { format!("v{VERSION} {BRANCH} {REVISION}{DIRTY}") }

#[cfg(test)]
mod tests {
  use super::branch_label;

  #[test]
  fn names_a_branch_worth_explaining() {
    assert_eq!(branch_label("feat/content-addressed-assets",), Some("feat/content-addressed-assets",),);
  }

  #[test]
  fn stays_quiet_on_the_live_line() {
    // Every visitor is on main: naming it adds nothing to the credit line.
    assert_eq!(branch_label("main",), None,);
    assert_eq!(branch_label("master",), None,);
    assert_eq!(branch_label("unknown",), None,);
    assert_eq!(branch_label("",), None,);
  }
}
