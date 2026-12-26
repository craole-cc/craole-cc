//! Download the curated hero photographs into `assets/media/hero/`.
//!
//! The carousel used to hotlink Unsplash. That made its one failure mode
//! invisible: a third party that stops answering leaves every slide unloaded and
//! the carousel parked on the poster, which looks exactly like a working carousel
//! between fades. Serving the photographs from this origin removes the third party
//! from the hero path entirely.
//!
//! `curl` does the transfer on purpose: it is already the tool every other script
//! in this repository uses, and an HTTP client dependency for a task that runs
//! once a year is not worth the build time.

use std::{
  fs,
  path::{Path, PathBuf},
  process::{Command, ExitCode},
};

/// Where the photographs live, relative to the repository root.
const OUTPUT_DIR: &str = "assets/media/hero";

/// Widths to fetch, matching `SLIDE_WIDTHS` in `app/src/pages/home/hero.rs`.
const WIDTHS: [u16; 2] = [828, 1920];

/// JPEG quality asked of Unsplash. 72 is the point where a 1920px photograph is
/// still indistinguishable at hero scale and roughly a third the bytes.
const QUALITY: u16 = 72;

/// Anything smaller than this is an error page saved under a `.jpg` name.
const MIN_BYTES: u64 = 8_000;

/// The curated photographs, in carousel order; the slugs match `SLIDES` in
/// `app/src/pages/home/hero.rs`. Only the Unsplash id is kept: the width and
/// quality are this task's decision, not part of the photograph's identity.
const SOURCES : &[(&str, &str)] = &[
  // Bridges
  ("bridge-01", "photo-1433086966358-54859d0ed716"),
  ("bridge-02", "photo-1447752875215-b2761acb3c5d"),
  // Beaches
  ("beach-01", "photo-1507525428034-b723cf961d3e"),
  ("beach-02", "photo-1519046904884-53103b34b206"),
  ("beach-03", "photo-1559128010-7c1ad6e1b6a5"),
  ("beach-04", "photo-1552465011-b4e21bf6e79a"),
  // Rivers & Waterfalls
  ("river-01", "photo-1546587348-d12660c30c50"),
  ("waterfall-01", "photo-1586348943529-beaae6c28db9"),
  // Mountains
  ("mountain-01", "photo-1501854140801-50d01698950b"),
  ("mountain-02", "photo-1469474968028-56623f02e42e"),
  ("mountain-03", "photo-1506905925346-21bda4d32df4"),
  ("mountain-04", "photo-1464822759023-fed622ff2c3b"),
  // Ruins & Temples
  ("ruins-01", "photo-1500534314209-a25ddb2bd429"),
  ("ruins-02", "photo-1555400038-63f5ba517a47"),
];

const USAGE : &str = "\
usage: cargo xtask hero:fetch [--root <dir>] [--force]

Downloads every curated hero photograph into assets/media/hero/ at each width in
WIDTHS, named <slug>-<width>.jpg, and writes SOURCES.md beside them.

  --root <dir>   repository root (default: .)
  --force        re-download files that already exist";

pub fn run(args : &[String],) -> Result<ExitCode, String> {
  let mut root = PathBuf::from(".",);
  let mut force = false;
  let mut index = 0;

  while let Some(arg,) = args.get(index,) {
    match arg.as_str() {
      | "--force" => force = true,
      | "--root" => {
        index += 1;
        let Some(value,) = args.get(index,) else {
          return Err(format!("--root needs a directory\n\n{USAGE}"),);
        };
        root = PathBuf::from(value,);
      }
      | "-h" | "--help" => {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
      }
      | other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
    }
    index += 1;
  }

  let directory = root.join(OUTPUT_DIR,);
  fs::create_dir_all(&directory,).map_err(|error| format!("{}: {error}", directory.display()))?;

  let mut fetched = 0;
  let mut skipped = 0;

  for (slug, photo,) in SOURCES {
    for width in WIDTHS {
      let destination = directory.join(format!("{slug}-{width}.jpg"),);
      if destination.exists() && !force {
        skipped += 1;
        continue;
      }
      let source = format!(
        "https://images.unsplash.com/{photo}?auto=format&fit=crop&w={width}&q={QUALITY}"
      );
      download(&source, &destination,)?;
      fetched += 1;
      println!("  {} <- {source}", destination.display());
    }
  }

  write_sources(&directory,)?;

  println!(
    "hero photographs: fetched {fetched}, already present {skipped}, {} slides x {} widths",
    SOURCES.len(),
    WIDTHS.len(),
  );
  Ok(ExitCode::SUCCESS,)
}

/// Fetch one photograph and refuse anything that is not a JPEG of plausible size.
///
/// The check matters: `curl --fail` catches an HTTP error but not a captive
/// portal or an HTML error page served with 200, and a broken slide is invisible
/// until the carousel fails to advance.
fn download(source : &str, destination : &Path,) -> Result<(), String> {
  let status = Command::new("curl",)
    .args([
      "--fail",
      "--silent",
      "--show-error",
      "--location",
      "--max-time",
      "120",
      "--output",
    ],)
    .arg(destination,)
    .arg(source,)
    .status()
    .map_err(|error| format!("could not run curl: {error}"),)?;

  if !status.success() {
    let _ = fs::remove_file(destination,);
    return Err(format!("download failed ({}): {source}", status.code().unwrap_or(-1,),),);
  }

  let metadata = fs::metadata(destination,)
    .map_err(|error| format!("{}: {error}", destination.display()),)?;
  if metadata.len() < MIN_BYTES {
    let _ = fs::remove_file(destination,);
    return Err(format!(
      "{} is {} bytes, too small to be a photograph: {source}",
      destination.display(),
      metadata.len(),
    ),);
  }

  let header = fs::read(destination,)
    .map_err(|error| format!("{}: {error}", destination.display()),)?;
  if header.len() < 2 || header[0] != 0xFF || header[1] != 0xD8 {
    let _ = fs::remove_file(destination,);
    return Err(format!("{} is not a JPEG: {source}", destination.display()),);
  }
  Ok((),)
}

/// Record where the photographs came from, beside them.
fn write_sources(directory : &Path,) -> Result<(), String> {
  let mut page = String::from(
    "# Hero photograph sources\n\n\
     The hero carousel serves these from this origin. They are fetched by\n\
     `cargo xtask hero:fetch` from Unsplash, whose licence does not require\n\
     attribution but does not object to it either — this file is the provenance,\n\
     so provenance is never guessed from a filename later.\n\n\
     Files are named `<slug>-<width>.jpg`, where the slug matches `SLIDES` in\n\
     `app/src/pages/home/hero.rs`.\n\n\
     | slug | Unsplash photo |\n\
     | --- | --- |\n",
  );
  for (slug, photo,) in SOURCES {
    page.push_str(&format!("| `{slug}` | `{photo}` |\n"));
  }
  let path = directory.join("SOURCES.md",);
  fs::write(&path, page,).map_err(|error| format!("{}: {error}", path.display()))
}
