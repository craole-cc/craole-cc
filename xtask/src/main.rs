//! `cargo xtask` — repository tasks that are too opinionated for a shell script
//! and must not pull in an extra runtime.
//!
//! Commands:
//! - `test` — run the project's test stages (build, Rust tests, Playwright) and
//!   write a shareable report to `.ai/test-reports/latest.md`.
//! - `serve` — start `cargo leptos watch`, after settling who owns the port
//!   (`--kill-port` / `--restart`, a prompt, or a refusal).
//! - `photos:fetch` — download the curated photographs (hero carousel,
//!   discipline cards) so the site serves them from this origin instead of
//!   hotlinking third parties.
//! - `roadmap-issues` — create the roadmap parent issues and sub-issues from
//!   `documentation/roadmap/*.md`, attach each sub-issue to its parent, and
//!   refresh the index table in `documentation/ROADMAP.md`.
//!
//! Run through the alias in `.cargo/config.toml`: `cargo xtask <command>`.
//! `--help` lists the flags of the selected command.

// `xtask` is local build tooling. The pedantic and nursery groups mostly police
// library API shape, which does not apply to a CLI that shells out to `gh`.
#![allow(clippy::pedantic, clippy::nursery)]

use std::{
  collections::{BTreeMap, BTreeSet},
  env, fs,
  path::{Path, PathBuf},
  process::{Command, ExitCode},
};

mod photos;
mod serve;
mod test_suite;

const MANIFEST_DIR: &str = "documentation/roadmap";
const ROADMAP_FILE: &str = "documentation/ROADMAP.md";
const INDEX_BEGIN: &str = "<!-- roadmap:index:begin -->";
const INDEX_END: &str = "<!-- roadmap:index:end -->";
const DEFAULT_ORDER: u32 = 50;

/// `gh --jq` program that renders a list as `number<TAB>title` lines.
const LIST_JQ: &str = r#".[] | "\(.number)\t\(.title)""#;

fn main() -> ExitCode {
  match run() {
    Ok(code) => code,
    Err(message) => {
      eprintln!("error: {message}");
      ExitCode::FAILURE
    }
  }
}

fn run() -> Result<ExitCode, String> {
  let mut args = env::args().skip(1);
  let Some(command) = args.next() else {
    return Err(usage());
  };
  let rest: Vec<String> = args.collect();

  match command.as_str() {
    "test" => test_suite::run(&rest),
    "serve" => serve::run(&rest,),
    "photos:fetch" => photos::run(&rest,),
    "roadmap-issues" => roadmap_issues(&rest),
    "-h" | "--help" | "help" => {
      println!("{}", usage());
      Ok(ExitCode::SUCCESS)
    }
    other => Err(format!("unknown command `{other}`\n\n{}", usage())),
  }
}

fn usage() -> String {
  [
    "usage: cargo xtask <command>",
    "",
    "commands:",
    "  photos:fetch [--root DIR] [--force]",
    "      Download the curated photographs the site serves itself.",
    "  test [stage flags]   Run the test gate and write .ai/test-reports/latest.md",
    "                       (cargo xtask test --help lists the stages and options)",
    "  roadmap-issues [--dry-run] [--repo OWNER/REPO]",
    "      Create the roadmap parent issues and sub-issues defined in",
    "      documentation/roadmap/, link each sub-issue to its parent, and refresh",
    "      the index table in documentation/ROADMAP.md.",
    "",
    "Flags:",
    "  --dry-run        Print the plan and the resulting table; write nothing.",
    "  --repo OWNER/REPO  Target repository (defaults to the current gh repo).",
    "",
    "GitHub Issues must be enabled on the repository before issues can be created.",
  ]
  .join("\n")
}

// ── Manifest ──────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
  Parent,
  Sub,
}

impl Kind {
  fn label(self) -> &'static str {
    match self {
      Self::Parent => "parent",
      Self::Sub => "sub",
    }
  }
}

/// One issue definition, parsed from a `documentation/roadmap/*.md` file.
struct Item {
  id: String,
  kind: Kind,
  title: String,
  milestone: Option<u32>,
  parent: Option<String>,
  labels: Vec<String>,
  order: u32,
  body: String,
  path: PathBuf,
}

struct Flags {
  dry_run: bool,
  repo: Option<String>,
}

fn parse_flags(args: &[String]) -> Result<Flags, String> {
  let mut flags = Flags {
    dry_run: false,
    repo: None,
  };
  let mut index = 0;
  while index < args.len() {
    match args[index].as_str() {
      "--dry-run" => flags.dry_run = true,
      "--repo" => {
        index += 1;
        let value = args
          .get(index)
          .ok_or_else(|| "--repo needs an OWNER/REPO value".to_owned())?;
        flags.repo = Some(value.clone());
      }
      other => return Err(format!("unknown flag `{other}`\n\n{}", usage())),
    }
    index += 1;
  }
  Ok(flags)
}

fn load_items(root: &Path) -> Result<Vec<Item>, String> {
  let dir = root.join(MANIFEST_DIR);
  let entries =
    fs::read_dir(&dir).map_err(|err| format!("cannot read {}: {err}", dir.display()))?;

  let mut paths: Vec<PathBuf> = entries
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("md"))
    .collect();
  paths.sort();

  paths.iter().map(|path| parse_item(path)).collect()
}

fn parse_item(path: &Path) -> Result<Item, String> {
  let text =
    fs::read_to_string(path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
  let rest = text
    .strip_prefix("---\n")
    .ok_or_else(|| format!("{}: front matter must start on line 1", path.display()))?;
  let (front, body) = rest
    .split_once("\n---")
    .ok_or_else(|| format!("{}: front matter is not closed", path.display()))?;

  let mut fields: BTreeMap<String, String> = BTreeMap::new();
  for line in front.lines() {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
      continue;
    }
    let (key, value) = line
      .split_once(':')
      .ok_or_else(|| format!("{}: `{line}` is not `key: value`", path.display()))?;
    fields.insert(
      key.trim().to_owned(),
      value.trim().trim_matches('"').to_owned(),
    );
  }

  let kind = match fields.get("kind").map(String::as_str) {
    Some("parent") => Kind::Parent,
    Some("sub") => Kind::Sub,
    Some(other) => return Err(format!("{}: unknown kind `{other}`", path.display())),
    None => return Err(format!("{}: missing `kind`", path.display())),
  };

  let id = require(&fields, "id", path)?;
  let title = require(&fields, "title", path)?;
  let milestone = match fields.get("milestone") {
    Some(value) => Some(value.parse::<u32>().map_err(|_| {
      format!(
        "{}: milestone `{value}` is not a number",
        path.display()
      )
    })?),
    None => None,
  };
  let order = match fields.get("order") {
    Some(value) => value
      .parse::<u32>()
      .map_err(|_| format!("{}: order `{value}` is not a number", path.display()))?,
    None => DEFAULT_ORDER,
  };
  let labels: Vec<String> = fields.get("labels").map_or_else(Vec::new, |value| {
    value
      .split(',')
      .map(|label| label.trim().to_owned())
      .filter(|label| !label.is_empty())
      .collect()
  });

  let body = body.trim();
  if body.is_empty() {
    return Err(format!("{}: empty body", path.display()));
  }

  Ok(Item {
    id,
    kind,
    title,
    milestone,
    parent: fields.get("parent").cloned(),
    labels,
    order,
    body: body.to_owned(),
    path: path.to_path_buf(),
  })
}

fn require(fields: &BTreeMap<String, String>, key: &str, path: &Path) -> Result<String, String> {
  fields
    .get(key)
    .cloned()
    .ok_or_else(|| format!("{}: missing `{key}`", path.display()))
}

fn validate(items: &[Item]) -> Result<(), String> {
  let mut ids: BTreeSet<&str> = BTreeSet::new();
  for item in items {
    if !ids.insert(item.id.as_str()) {
      return Err(format!(
        "{}: duplicate id `{}`",
        item.path.display(),
        item.id
      ));
    }
    match item.kind {
      Kind::Parent if item.milestone.is_none() => {
        return Err(format!(
          "{}: parent `{}` needs a milestone",
          item.path.display(),
          item.id
        ));
      }
      Kind::Sub if item.parent.is_none() => {
        return Err(format!(
          "{}: sub-issue `{}` needs a parent",
          item.path.display(),
          item.id
        ));
      }
      _ => {}
    }
  }

  for item in items {
    if item.kind != Kind::Sub {
      continue;
    }
    let parent = item.parent.as_deref().unwrap_or_default();
    let known = items
      .iter()
      .any(|candidate| candidate.id == parent && candidate.kind == Kind::Parent);
    if !known {
      return Err(format!(
        "{}: parent `{parent}` is not a parent issue in this manifest",
        item.path.display()
      ));
    }
  }

  Ok(())
}

fn ordered(items: &[Item]) -> Vec<&Item> {
  let mut parents: Vec<&Item> = items
    .iter()
    .filter(|item| item.kind == Kind::Parent)
    .collect();
  parents.sort_by_key(|item| item.milestone.unwrap_or(u32::MAX));

  let mut result = Vec::new();
  for parent in parents {
    result.push(parent);
    let mut children: Vec<&Item> = items
      .iter()
      .filter(|item| {
        item.kind == Kind::Sub && item.parent.as_deref() == Some(parent.id.as_str())
      })
      .collect();
    children.sort_by_key(|item| item.order);
    result.extend(children);
  }
  result
}

// ── gh helpers ────────────────────────────────────────────────────────────────

fn strings(parts: &[&str]) -> Vec<String> {
  parts.iter().map(|part| (*part).to_owned()).collect()
}

fn gh(args: &[String]) -> Result<String, String> {
  let output = Command::new("gh")
    .args(args)
    .output()
    .map_err(|err| format!("failed to run `gh`: {err}"))?;

  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr);
    return Err(format!("gh {} failed:\n{}", args.join(" "), stderr.trim()));
  }

  Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn parse_tsv(raw: &str) -> Vec<(String, String)> {
  raw
    .lines()
    .filter_map(|line| line.split_once('\t'))
    .map(|(left, right)| (left.to_owned(), right.to_owned()))
    .collect()
}

fn repo_slug() -> Result<String, String> {
  gh(&strings(&[
    "repo",
    "view",
    "--json",
    "nameWithOwner",
    "--jq",
    ".nameWithOwner",
  ]))
}

fn issues_enabled() -> Result<bool, String> {
  let raw = gh(&strings(&[
    "repo",
    "view",
    "--json",
    "hasIssuesEnabled",
    "--jq",
    ".hasIssuesEnabled",
  ]))?;
  Ok(raw == "true")
}

fn milestones(repo: &str) -> Result<BTreeMap<u32, String>, String> {
  let endpoint = format!("repos/{repo}/milestones?state=all&per_page=100");
  let raw = gh(&strings(&["api", endpoint.as_str(), "--jq", LIST_JQ]))?;

  Ok(
    parse_tsv(&raw)
      .into_iter()
      .filter_map(|(number, title)| number.parse::<u32>().ok().map(|value| (value, title)))
      .collect(),
  )
}

fn repository_labels(repo: &str) -> Result<BTreeSet<String>, String> {
  let raw = gh(&strings(&[
    "label",
    "list",
    "--repo",
    repo,
    "--limit",
    "100",
    "--json",
    "name",
    "--jq",
    ".[].name",
  ]))?;
  Ok(raw.lines().map(str::to_owned).collect())
}

fn existing_issues(repo: &str) -> Result<BTreeMap<String, u32>, String> {
  let raw = gh(&strings(&[
    "issue",
    "list",
    "--repo",
    repo,
    "--state",
    "all",
    "--limit",
    "500",
    "--json",
    "number,title",
    "--jq",
    LIST_JQ,
  ]))?;

  Ok(
    parse_tsv(&raw)
      .into_iter()
      .filter_map(|(number, title)| number.parse::<u32>().ok().map(|value| (title, value)))
      .collect(),
  )
}

fn issue_id(repo: &str, number: u32) -> Result<u64, String> {
  let endpoint = format!("repos/{repo}/issues/{number}");
  gh(&strings(&["api", endpoint.as_str(), "--jq", ".id"]))?
    .parse::<u64>()
    .map_err(|_| format!("could not read the database id of #{number}"))
}

fn link_sub_issue(repo: &str, parent: u32, child: u32) -> Result<(), String> {
  let id = issue_id(repo, child)?;
  let endpoint = format!("repos/{repo}/issues/{parent}/sub_issues");
  let field = format!("sub_issue_id={id}");
  gh(&strings(&[
    "api",
    "--method",
    "POST",
    endpoint.as_str(),
    "-F",
    field.as_str(),
  ]))
  .map(|_| ())
}

fn create_issue(
  repo: &str,
  item: &Item,
  milestone: &str,
  labels: &[String],
) -> Result<u32, String> {
  let body_path = env::temp_dir().join(format!(
    "xtask-roadmap-{}-{}.md",
    std::process::id(),
    item.id
  ));
  fs::write(&body_path, &item.body)
    .map_err(|err| format!("cannot write {}: {err}", body_path.display()))?;

  let title = item.title.as_str();
  let mut args = strings(&[
    "issue",
    "create",
    "--repo",
    repo,
    "--title",
    title,
    "--body-file",
  ]);
  args.push(body_path.display().to_string());
  args.extend(strings(&["--milestone", milestone]));
  for label in labels {
    args.push("--label".to_owned());
    args.push(label.clone());
  }

  let result = gh(&args);
  let _ = fs::remove_file(&body_path);
  let url = result?;

  url
    .rsplit('/')
    .next()
    .and_then(|number| number.parse::<u32>().ok())
    .ok_or_else(|| format!("could not read an issue number from `{url}`"))
}

// ── Roadmap index ─────────────────────────────────────────────────────────────

fn render_index(items: &[Item], repo: &str, numbers: &BTreeMap<String, u32>) -> String {
  let mut parents: Vec<&Item> = items
    .iter()
    .filter(|item| item.kind == Kind::Parent)
    .collect();
  parents.sort_by_key(|item| item.milestone.unwrap_or(u32::MAX));

  let mut lines = vec![
    "| Phase | Milestone | Parent issue | Open sub-issues |".to_owned(),
    "| --- | --- | --- | --- |".to_owned(),
  ];

  for parent in parents {
    let number = parent.milestone.unwrap_or_default();
    let milestone = format!("[#{number}](https://github.com/{repo}/milestone/{number})");
    let issue = match numbers.get(&parent.id) {
      Some(issue) => format!("[#{issue}](https://github.com/{repo}/issues/{issue})"),
      None => {
        let id = parent.id.as_str();
        format!("pending (`{id}`)")
      }
    };
    let children = items
      .iter()
      .filter(|child| child.parent.as_deref() == Some(parent.id.as_str()))
      .count();
    let title = parent.title.as_str();
    lines.push(format!("| {title} | {milestone} | {issue} | {children} |"));
  }

  lines.join("\n")
}

fn update_roadmap(root: &Path, block: &str) -> Result<(), String> {
  let path = root.join(ROADMAP_FILE);
  let text =
    fs::read_to_string(&path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;

  let begin = text
    .find(INDEX_BEGIN)
    .ok_or_else(|| format!("{}: missing {INDEX_BEGIN}", path.display()))?
    + INDEX_BEGIN.len();
  let end = text
    .find(INDEX_END)
    .ok_or_else(|| format!("{}: missing {INDEX_END}", path.display()))?;

  let updated = format!("{}\n{block}\n{}", &text[..begin], &text[end..]);
  fs::write(&path, updated).map_err(|err| format!("cannot write {}: {err}", path.display()))
}

fn print_plan(
  items: &[&Item],
  numbers: &BTreeMap<String, u32>,
  labels: Option<&BTreeSet<String>>,
) {
  for item in items {
    let action = match numbers.get(&item.id) {
      Some(number) => format!("reuse #{number}"),
      None => "create".to_owned(),
    };
    let detail = match item.kind {
      Kind::Parent => format!("milestone {}", item.milestone.unwrap_or_default()),
      Kind::Sub => format!("sub of {}", item.parent.as_deref().unwrap_or("?")),
    };
    let kind = item.kind.label();
    let title = item.title.as_str();
    println!("  {action:10} {kind:6} {title}  [{detail}]");

    if let Some(labels) = labels {
      let missing: Vec<&str> = item
        .labels
        .iter()
        .filter(|label| !labels.contains(label.as_str()))
        .map(String::as_str)
        .collect();
      if !missing.is_empty() {
        println!(
          "             ! labels not in the repository, will be skipped: {}",
          missing.join(", ")
        );
      }
    }
  }
}

// ── roadmap-issues ────────────────────────────────────────────────────────────

fn roadmap_issues(args: &[String]) -> Result<ExitCode, String> {
  if args
    .iter()
    .any(|arg| arg.as_str() == "-h" || arg.as_str() == "--help")
  {
    println!("{}", usage());
    return Ok(ExitCode::SUCCESS);
  }

  let flags = parse_flags(args)?;
  let root = repo_root();
  let items = load_items(&root)?;
  validate(&items)?;
  let plan = ordered(&items);

  if flags.dry_run {
    let count = items.len();
    println!("Roadmap manifest: {count} items");
    print_plan(&plan, &BTreeMap::new(), None);
    println!();
    println!("ROADMAP index table that would be written:");
    println!();
    println!("{}", render_index(&items, "OWNER/REPO", &BTreeMap::new()));
    return Ok(ExitCode::SUCCESS);
  }

  let repo = match flags.repo {
    Some(repo) => repo,
    None => repo_slug()?,
  };

  if !issues_enabled()? {
    eprintln!(
      "error: GitHub Issues is disabled for {repo}, so nothing was created.\n\n\
       Enable it once, as a repository admin:\n  \
       Settings -> General -> Features -> Issues\n\
       or with a token that has Administration write access:\n  \
       gh api --method PATCH repos/{repo} -F has_issues=true\n\n\
       Then re-run: cargo xtask roadmap-issues\n\
       Until then the definitions in {MANIFEST_DIR}/ remain the checklist of record."
    );
    return Ok(ExitCode::FAILURE);
  }

  let milestone_titles = milestones(&repo)?;
  let repository_labels = repository_labels(&repo)?;
  let mut known = existing_issues(&repo)?;
  let mut numbers: BTreeMap<String, u32> = items
    .iter()
    .filter_map(|item| known.get(&item.title).map(|number| (item.id.clone(), *number)))
    .collect();

  println!("Repository: {repo}");
  print_plan(&plan, &numbers, Some(&repository_labels));
  println!();

  let mut created = 0_usize;
  for item in &plan {
    if let Some(number) = known.get(&item.title).copied() {
      numbers.insert(item.id.clone(), number);
      if item.kind == Kind::Sub {
        link_if_known(&repo, item, &numbers, number);
      }
      continue;
    }

    let milestone = match item.kind {
      Kind::Parent => milestone_titles
        .get(&item.milestone.unwrap_or_default())
        .cloned()
        .ok_or_else(|| missing_milestone(item))?,
      Kind::Sub => {
        let parent_id = item.parent.clone().unwrap_or_default();
        let parent = items
          .iter()
          .find(|candidate| candidate.id == parent_id)
          .ok_or_else(|| format!("{}: parent `{parent_id}` is missing", item.path.display()))?;
        milestone_titles
          .get(&parent.milestone.unwrap_or_default())
          .cloned()
          .ok_or_else(|| missing_milestone(parent))?
      }
    };

    let labels: Vec<String> = item
      .labels
      .iter()
      .filter(|label| repository_labels.contains(label.as_str()))
      .cloned()
      .collect();

    let number = create_issue(&repo, item, &milestone, &labels)?;
    known.insert(item.title.clone(), number);
    numbers.insert(item.id.clone(), number);
    created += 1;
    let title = item.title.as_str();
    println!("  + #{number} {title}");

    if item.kind == Kind::Sub {
      link_if_known(&repo, item, &numbers, number);
    }
  }

  update_roadmap(&root, &render_index(&items, &repo, &numbers))?;

  println!();
  println!(
    "Created {created} issue(s); {} already existed.",
    numbers.len() - created
  );
  println!("Updated the roadmap index table in {ROADMAP_FILE}.");
  println!();
  println!("Next steps:");
  println!("  - Close the Phase 1 parent once the back-link rail pull request is merged.");
  println!("  - Add the e2e job to branch protection when it lands in CI.");
  println!("  - Commit the regenerated {ROADMAP_FILE}.");

  Ok(ExitCode::SUCCESS)
}

fn link_if_known(repo: &str, item: &Item, numbers: &BTreeMap<String, u32>, child: u32) {
  let parent = item
    .parent
    .as_ref()
    .and_then(|parent| numbers.get(parent))
    .copied();
  if let Some(parent) = parent
    && let Err(err) = link_sub_issue(repo, parent, child)
  {
    println!("  ! {err}");
  }
}

fn missing_milestone(item: &Item) -> String {
  format!(
    "{}: milestone #{} does not exist in the repository",
    item.path.display(),
    item.milestone.unwrap_or_default()
  )
}

pub(crate) fn repo_root() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn manifest_parses_and_orders() {
    let root = repo_root();
    let items = load_items(&root).expect("manifest should parse");
    validate(&items).expect("manifest should validate");
    assert_eq!(items.len(), 13, "3 parents and 10 sub-issues");

    let parents = items.iter().filter(|item| item.kind == Kind::Parent).count();
    assert_eq!(parents, 3);

    let plan = ordered(&items);
    assert_eq!(plan[0].id, "phase-1");
    assert_eq!(plan[0].milestone, Some(1));

    let subs = |id: &str| {
      items
        .iter()
        .filter(|item| item.parent.as_deref() == Some(id))
        .count()
    };
    assert_eq!(subs("phase-1"), 0);
    assert_eq!(subs("phase-2"), 4);
    assert_eq!(subs("phase-3"), 6);
  }

  #[test]
  fn every_sub_issue_follows_its_parent() {
    let items = load_items(&repo_root()).expect("manifest should parse");
    let plan = ordered(&items);
    for (index, item) in plan.iter().enumerate() {
      if item.kind != Kind::Sub {
        continue;
      }
      let parent = item.parent.as_deref().unwrap_or_default();
      let seen = plan[..index]
        .iter()
        .any(|candidate| candidate.id == parent);
      let id = item.id.as_str();
      assert!(seen, "{parent} should be planned before {id}");
    }
  }

  #[test]
  fn index_table_lists_each_phase_once() {
    let items = load_items(&repo_root()).expect("manifest should parse");
    let table = render_index(&items, "craole-cc/craole-cc", &BTreeMap::new());
    assert_eq!(table.lines().count(), 5, "header, separator, three phases");
    assert!(table.contains("pending (`phase-1`)"));
    assert!(table.contains("milestone/3"));
    assert!(table.contains("| 6 |"));
  }

  #[test]
  fn front_matter_fields_are_parsed() {
    let dir = env::temp_dir().join(format!("xtask-test-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("item.md");
    fs::write(
      &path,
      "---\nid: sample\nkind: sub\ntitle: Sample issue\nparent: phase-2\nlabels: task, ux\n---\n\nBody text.\n",
    )
    .expect("write fixture");

    let item = parse_item(&path).expect("fixture should parse");
    assert_eq!(item.id, "sample");
    assert!(item.kind == Kind::Sub);
    assert_eq!(item.parent.as_deref(), Some("phase-2"));
    assert_eq!(item.labels, vec!["task".to_owned(), "ux".to_owned()]);
    assert_eq!(item.order, DEFAULT_ORDER);
    assert_eq!(item.body, "Body text.");

    let _ = fs::remove_dir_all(&dir);
  }
}
