//! Bakes the identity of this build into the binary, so a running deployment
//! can say exactly which commit it came from.

use std::{
  env,
  path::Path,
  process::Command,
};

/// Ask git. Returns `None` when git is missing or the checkout is not one.
fn git(args : &[&str],) -> Option<String> {
  let output = Command::new("git",).args(args,).output().ok()?;
  if !output.status.success() {
    return None;
  }
  let text = String::from_utf8(output.stdout,).ok()?;
  let text = text.trim();
  if text.is_empty() {
    None
  } else {
    Some(text.to_owned(),)
  }
}

fn main() {
  // ? CI exports both, so the expensive questions - is git installed, is the
  // ? tree dirty - are skipped where they cannot help.
  let from_ci = env::var("GITHUB_SHA",).ok();
  let branch = env::var("GITHUB_REF_NAME",)
    .ok()
    .or_else(|| git(&["rev-parse", "--abbrev-ref", "HEAD",],),)
    .unwrap_or_else(|| "unknown".to_owned(),);
  let revision = from_ci
    .clone()
    .or_else(|| git(&["rev-parse", "HEAD",],),)
    .unwrap_or_else(|| "unknown".to_owned(),);
  let revision : String = revision.chars().take(7,).collect();
  let dirty = if from_ci.is_some() {
    ""
  } else if git(&["status", "--porcelain",],).is_some_and(|status| !status.is_empty()) {
    "-dirty"
  } else {
    ""
  };

  println!("cargo:rustc-env=BUILD_BRANCH={branch}",);
  println!("cargo:rustc-env=BUILD_REVISION={revision}",);
  println!("cargo:rustc-env=BUILD_DIRTY={dirty}",);

  // A warm target directory must not keep an old stamp: rebuild when the commit
  // changes, which is what these two files record.
  for path in ["../.git/HEAD", "../.git/logs/HEAD"] {
    if Path::new(path,).exists() {
      println!("cargo:rerun-if-changed={path}",);
    }
  }
  println!("cargo:rerun-if-changed=build.rs",);
}
