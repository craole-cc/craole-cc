//! Download the curated photographs that this site serves itself.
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

/// One set of photographs: where it lives, how wide each rendition is, and the
/// curated photographs that belong to it. The widths match the constants in the
/// component that renders them.
struct Group {
  directory : &'static str,
  widths :    &'static [u16],
  photos :    &'static [(&'static str, &'static str)],
}

/// JPEG quality per width: the larger a rendition, the more it can give away.
/// A photograph under a scrim at 1600 is indistinguishable at 60, while a card
/// photograph at 600 would show the loss.
const fn quality(width : u16,) -> u16 {
  if width <= 700 { 78 } else if width <= 1200 { 65 } else { 60 }
}

/// Anything smaller than this is an error page saved under a `.jpg` name.
const MIN_BYTES: u64 = 8_000;

/// The curated photographs, in carousel order; the slugs match `SLIDES` in
/// `app/src/pages/home/hero.rs`. Only the Unsplash id is kept: the width and
/// quality are this task's decision, not part of the photograph's identity.
const HERO : Group = Group {
  directory : "assets/media/hero",
  widths :    &[828, 1600],
  photos :    &[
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
  ],
};

/// The three discipline cards on the home page, in card order; the slugs match
/// `DISCIPLINES` in `app/src/pages/home/disciplines.rs`.
const DISCIPLINES : Group = Group {
  directory : "assets/media/disciplines",
  widths :    &[600, 1000],
  photos :    &[
    ("dev", "photo-1587620962725-abab7fe55159"),
    ("art", "photo-1518998053901-5348d3961a04"),
    ("log", "photo-1471107340929-a87cd0f5b5f3"),
  ],
};

/// The art gallery, served full-width on its own pages and as one of four
/// random tiles on the home page; the slugs match `content/assets/media/*.toml`.
const ART : Group = Group {
  directory : "assets/media/art",
  widths :    &[800, 1600],
  photos :    &[
    ("blue-mountains-morning", "photo-1501854140801-50d01698950b"),
    ("cascade", "photo-1546587348-d12660c30c50"),
    ("concrete-and-sky", "photo-1486325212027-8081e485255e"),
    ("harbour-at-dusk", "photo-1507525428034-b723cf961d3e"),
    ("long-exposure-kingston", "photo-1477959858617-67f85cf4f1df"),
    ("night-code", "photo-1555066931-4365d14bab8c"),
    ("reef-study", "photo-1559128010-7c1ad6e1b6a5"),
    ("root-system", "photo-1448375240586-882707db888b"),
    ("salt-pond", "photo-1559825481-12a05cc00344"),
    ("studio-session", "photo-1510915361894-db8b60106cb1"),
    ("the-quiet-road", "photo-1469474968028-56623f02e42e"),
    ("typewriter", "photo-1471107340929-a87cd0f5b5f3"),
  ],
};

const GROUPS : &[&Group] = &[&HERO, &DISCIPLINES, &ART,];

const USAGE : &str = "\
usage: cargo xtask photos:fetch [--root <dir>] [--force]

Downloads every curated photograph - the hero carousel and the discipline cards -
into its group's directory at each of that group's widths, named
<slug>-<width>.jpg, and writes SOURCES.md beside them.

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

  let mut fetched = 0;
  let mut skipped = 0;
  let mut pruned = 0;

  for group in GROUPS {
    let directory = root.join(group.directory,);
    fs::create_dir_all(&directory,).map_err(|error| format!("{}: {error}", directory.display()))?;

    for (slug, photo,) in group.photos {
      for width in group.widths {
        let destination = directory.join(format!("{slug}-{width}.jpg"),);
        if destination.exists() && !force {
          skipped += 1;
          continue;
        }
        let source = format!(
          "https://images.unsplash.com/{photo}?auto=format&fit=crop&w={width}&q={}",
          quality(*width,),
        );
        download(&source, &destination,)?;
        fetched += 1;
        println!("  {} <- {source}", destination.display());
      }
    }

    pruned += prune(&directory, group,)?;
    write_sources(&directory, group,)?;
    println!(
      "{}: {} photographs x {} widths",
      group.directory,
      group.photos.len(),
      group.widths.len(),
    );
  }

  println!("photographs: fetched {fetched}, already present {skipped}, pruned {pruned}");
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
fn write_sources(directory : &Path, group : &Group,) -> Result<(), String> {
  let mut page = String::from(
    "# Hero photograph sources\n\n\
     These are served from this origin. They are fetched by\n\
     `cargo xtask photos:fetch` from Unsplash, whose licence does not require\n\
     attribution but does not object to it either — this file is the provenance,\n\
     so provenance is never guessed from a filename later.\n\n\
     Files are named `<slug>-<width>.jpg`, where the slug matches `SLIDES` in\n\
     `app/src/pages/home/hero.rs`.\n\n\
     | slug | Unsplash photo |\n\
     | --- | --- |\n",
  );
  for (slug, photo,) in group.photos {
    page.push_str(&format!("| `{slug}` | `{photo}` |\n"));
  }
  let path = directory.join("SOURCES.md",);
  fs::write(&path, page,).map_err(|error| format!("{}: {error}", path.display()))
}

/// Remove JPEGs that no longer correspond to a slide, so the directory always
/// describes the manifest. A superseded rendition left behind is weight the
/// repository carries forever, and nothing would ever notice it.
fn prune(directory : &Path, group : &Group,) -> Result<usize, String> {
  let expected : Vec<String> = group
    .photos
    .iter()
    .flat_map(|(slug, _photo,)| group.widths.iter().map(move |width| format!("{slug}-{width}.jpg")))
    .collect();

  let entries = fs::read_dir(directory,)
    .map_err(|error| format!("{}: {error}", directory.display()),)?;
  let mut removed = 0;
  for entry in entries {
    let entry = entry.map_err(|error| format!("{}: {error}", directory.display()),)?;
    let name = entry.file_name();
    let Some(name) = name.to_str() else { continue };
    if !name.ends_with(".jpg") || expected.iter().any(|keep| keep == name) {
      continue;
    }
    fs::remove_file(entry.path(),)
      .map_err(|error| format!("{}: {error}", entry.path().display()),)?;
    println!("  pruned {}", entry.path().display());
    removed += 1;
  }
  Ok(removed,)
}
