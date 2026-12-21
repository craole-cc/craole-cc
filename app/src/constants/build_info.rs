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

/// `v0.2.24 main 5067313` — one line, for logs and reports.
#[must_use]
pub fn stamp() -> String { format!("v{VERSION} {BRANCH} {REVISION}{DIRTY}") }
