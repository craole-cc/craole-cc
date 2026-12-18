use std::{
  collections::BTreeSet,
  ffi::OsStr,
  fmt::Write as _,
  fs,
  path::{Path, PathBuf},
  process::{Command, Stdio}
};

use anyhow::{anyhow, Context, Result};
use walkdir::WalkDir;

use crate::{
  cli::ClipArgs,
  config::RunConfig,
  system
};

pub fn run(args: &ClipArgs, config: &RunConfig) -> Result<()> {
  let raw_paths = if args.paths.is_empty() {
    vec![".".to_owned()]
  } else {
    args.paths.clone()
  };

  let mut selected = BTreeSet::new();
  for raw in raw_paths {
    let resolved = resolve_path(&raw)?;
    collect_path(&resolved, args, &mut selected)?;
  }

  if selected.is_empty() {
    return Err(anyhow!("clip: nothing selected"));
  }

  system::info(config, format!("building clipboard bundle from {} file(s)", selected.len()));
  let mut content = String::new();
  for path in selected {
    let text = fs::read_to_string(&path)
      .with_context(|| format!("failed to read {}", path.display()))?;
    content.push_str("```\n");
    writeln!(content, "# {}", path.display())?;
    content.push_str(&text);
    if !text.ends_with('\n') {
      content.push('\n');
    }
    content.push_str("```\n\n");
  }

  copy_to_clipboard(&content, config)
}

fn resolve_path(raw: &str) -> Result<PathBuf> {
  let candidate = PathBuf::from(raw);
  if candidate.is_absolute() || candidate.exists() {
    return Ok(candidate);
  }

  let home_candidate = system::home_dir()?.join(raw);
  if home_candidate.exists() {
    return Ok(home_candidate);
  }

  Err(anyhow!("clip: not found: {raw}"))
}

fn collect_path(path: &Path, args: &ClipArgs, selected: &mut BTreeSet<PathBuf>) -> Result<()> {
  if path.is_file() {
    selected.insert(path.to_path_buf());
    return Ok(());
  }

  if !path.is_dir() {
    return Err(anyhow!("clip: not found: {}", path.display()));
  }

  let max_depth = if args.no_recurse { 1 } else { usize::MAX };
  for entry in WalkDir::new(path)
    .follow_links(false)
    .min_depth(1)
    .max_depth(max_depth)
    .into_iter()
    .filter_entry(|entry| should_include(entry.path(), args.no_ignore))
    .flatten()
  {
    if entry.file_type().is_file() {
      selected.insert(entry.path().to_path_buf());
    }
  }

  Ok(())
}

fn should_include(path: &Path, no_ignore: bool) -> bool {
  if no_ignore {
    return true;
  }

  path.components().all(|component| {
    let name = component.as_os_str();
    !matches!(
      name,
      value if value == OsStr::new(".git")
        || value == OsStr::new("target")
        || value == OsStr::new("node_modules")
    )
  }) && path
    .file_name()
    .is_none_or(|name| !name.to_string_lossy().starts_with('.'))
}

fn copy_to_clipboard(content: &str, config: &RunConfig) -> Result<()> {
  if config.dry_run {
    println!("{content}");
    return Ok(());
  }

  for candidate in [
    ("wl-copy", Vec::<&str>::new()),
    ("pbcopy", Vec::<&str>::new()),
    ("xclip", vec!["-selection", "clipboard"])
  ] {
    if !system::command_exists(candidate.0) {
      continue;
    }

    let mut child = Command::new(candidate.0)
      .args(candidate.1)
      .stdin(Stdio::piped())
      .spawn()
      .with_context(|| format!("failed to launch {}", candidate.0))?;

    if let Some(stdin) = &mut child.stdin {
      use std::io::Write as _;
      stdin.write_all(content.as_bytes())?;
    }

    let status = child.wait()?;
    if status.success() {
      system::info(config, "clipboard updated");
      return Ok(());
    }
  }

  println!("{content}");
  system::warn(config, "no clipboard tool found; printed bundle to stdout");
  Ok(())
}
