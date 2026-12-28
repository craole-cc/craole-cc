//! `cargo xtask test` — one entry point for the project's test gate.
//!
//! Stages are opt-in flags; with no flags every stage runs. Every stage streams
//! to the terminal *and* tees into a log file, and the whole run is summarised in
//! `.ai/test-reports/latest.md` so the owner can hand the result to another
//! session without copy-pasting a terminal buffer.

use std::{
  env, fs,
  io::{self, BufRead, Write},
  net::{Ipv4Addr, SocketAddr, TcpStream},
  path::{Path, PathBuf},
  process::{Child, Command, ExitCode, Stdio},
  thread,
  time::{Duration, Instant},
};

/// The port the suite owns. `E2E_PORT` keeps a CI run on its own port instead of
/// contending for 3005 with a developer's server.
fn site_port() -> u16 {
  env::var("E2E_PORT")
    .ok()
    .and_then(|value| value.trim().parse().ok())
    .unwrap_or(3005)
}
const REPORT_PATH: &str = ".ai/test-reports/latest.md";
const LOG_ROOT: &str = "target/test-reports";
const BROWSERS: [&str; 3] = ["chromium", "firefox", "webkit"];
/// Where `--pagespeed` serves its own build. Not 3005 (a dev server) or 3205
/// (whatever the owner started by hand): the measurement must be this tree.
const PAGESPEED_PORT: u16 = 3215;
/// `<hash>` stands for the content hash `cargo-leptos` inserts when `hash-files`
/// is on: the asset is `craole-cc.<hash>.js`, and the hash changes per build.
const ARTIFACTS: [&str; 3] = [
  "site/pkg/craole-cc.<hash>.js",
  "site/pkg/craole-cc.<hash>.wasm",
  "debug/backend",
];

/// Resolve an artifact pattern to a real file, honouring `<hash>`.
fn resolve_artifact(path: &Path) -> Option<PathBuf> {
  if path.exists() {
    return Some(path.to_path_buf());
  }
  let pattern = path.to_str()?;
  let (prefix, extension) = pattern.split_once("<hash>.")?;
  // `prefix` already ends with the dot before `<hash>`: `.../craole-cc.`
  let (directory, file_stem) = prefix.rsplit_once('/')?;
  let suffix = format!(".{extension}");
  fs::read_dir(directory)
    .ok()?
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .find(|candidate| {
      candidate
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(file_stem) && name.ends_with(&suffix))
    })
}

// ── Options ───────────────────────────────────────────────────────────────────

#[derive(Default)]
struct Options {
  build: bool,
  rust: bool,
  e2e: bool,
  ci: bool,
  content: bool,
  browsers: Vec<String>,
  export: bool,
  commit: bool,
  push: bool,
  reuse_server: bool,
  pagespeed: bool,
  pagespeed_url: Option<String>,
  pagespeed_path: Option<String>,
  kill_port: bool,
  keep_going: bool,
  passthrough: Vec<String>,
}

fn parse(args: &[String]) -> Result<Options, String> {
  let mut options = Options {
    export: true,
    commit: true,
    push: true,
    ..Options::default()
  };
  let mut index = 0;

  while index < args.len() {
    let arg = args[index].as_str();
    match arg {
      "--build" => options.build = true,
      "--xtask" | "--rust" | "--unit" => options.rust = true,
      "--e2e" | "--playwright" => options.e2e = true,
      "--ci" => options.ci = true,
      "--content" => options.content = true,
      "--export" => options.export = true,
      "--no-export" => {
        options.export = false;
        options.commit = false;
        options.push = false;
      }
      "--no-commit" | "--no-publish" => {
        options.commit = false;
        options.push = false;
      }
      "--no-push" => options.push = false,
      "--reuse-server" => options.reuse_server = true,
      "--pagespeed" | "--lighthouse" | "--lh" => options.pagespeed = true,
      "--url" => {
        index += 1;
        let value = args
          .get(index)
          .ok_or_else(|| "--url needs an address, e.g. --url http://127.0.0.1:3205/".to_owned())?;
        options.pagespeed_url = Some(value.clone());
      }
      other if other.starts_with("--url=") => {
        options.pagespeed_url = Some(other.trim_start_matches("--url=").to_owned());
      }
      "--path" => {
        index += 1;
        let value = args
          .get(index)
          .ok_or_else(|| "--path needs a route, e.g. --path /log/hello-craole-cc".to_owned())?;
        options.pagespeed_path = Some(value.clone());
      }
      other if other.starts_with("--path=") => {
        options.pagespeed_path = Some(other.trim_start_matches("--path=").to_owned());
      }
      "--kill-port" => options.kill_port = true,
      "--keep-going" => options.keep_going = true,
      "--browser" => {
        index += 1;
        let value = args
          .get(index)
          .ok_or_else(|| "--browser needs a name (chromium, firefox, webkit, all)".to_owned())?;
        push_browsers(&mut options.browsers, value)?;
      }
      "--" => {
        options.passthrough.extend(args[index + 1..].iter().cloned());
        break;
      }
      other if other.starts_with("--browser=") => {
        push_browsers(&mut options.browsers, other.trim_start_matches("--browser="))?;
      }
      other => return Err(format!("unknown flag `{other}`\n\n{}", usage())),
    }
    index += 1;
  }

  if !(options.build
    || options.rust
    || options.e2e
    || options.ci
    || options.content
    || options.pagespeed)
  {
    options.build = true;
    options.rust = true;
    options.e2e = true;
  }
  if options.browsers.is_empty() {
    options.browsers.push("chromium".to_owned());
  }
  Ok(options)
}

fn push_browsers(into: &mut Vec<String>, value: &str) -> Result<(), String> {
  for name in value.split(',').map(str::trim).filter(|name| !name.is_empty()) {
    if name == "all" {
      into.extend(BROWSERS.iter().map(|browser| (*browser).to_owned()));
      continue;
    }
    if !BROWSERS.contains(&name) {
      return Err(format!(
        "unknown browser `{name}` (expected chromium, firefox, webkit, or all)"
      ));
    }
    into.push(name.to_owned());
  }
  into.dedup();
  Ok(())
}

fn usage() -> String {
  [
    "usage: cargo xtask test [stage flags] [options] [-- playwright args]",
    "",
    "Stages (default: --build --xtask --e2e):",
    "  --build              Compile the site (cargo leptos build) and check the artifacts",
    "  --xtask              Rust workspace tests (nextest when installed, else cargo test)",
    "  --e2e                Playwright suite against a freshly built server",
    "  --content            Content validation + seed/export checks (scripts/ci.sh --export-only)",
    "  --pagespeed          Build and serve this tree, then Lighthouse it on mobile + desktop",
    "  --ci                 The whole CI gate (scripts/ci.sh)",
    "",
    "Options:",
    "  --browser <names>    Comma list: chromium (default), firefox, webkit, all",
    "  --export             Write, commit, and push the run report (default on)",
    "  --no-export          Print only; write no report, log, or commit",
    "  --no-push            Write and commit the report, but do not push it",
    "  --no-publish         Write the report only; leave git alone",
    "  --reuse-server       Test against a server already listening on the suite port",
    "  --url <address>      What --pagespeed measures instead of this tree (e.g. https://craole.cc)",
    "  --path <route>       Which route to measure (default: /), e.g. --path /log/hello-craole-cc",
    "  --kill-port          Free the suite port before the run instead of asking",
    "  --keep-going         Keep running stages after a failure (default: stop at the first)",
    "  -- <args>            Passed to Playwright, e.g. -- specs/hero.spec.ts",
    "",
    "Every run writes:",
    "  .ai/test-reports/latest.md        summary, failures, and log paths; committed and",
    "                                    pushed to the current branch so another session",
    "                                    can read the result (never pushed from main)",
    "  target/test-reports/<stamp>/*.log full output of every stage (gitignored)",
  ]
  .join("\n")
}

// ── Stages ────────────────────────────────────────────────────────────────────

struct Stage {
  name: &'static str,
  command: String,
  dir: PathBuf,
  envs: Vec<(String, String)>,
  artifacts: Vec<PathBuf>,
}

impl Stage {
  fn new(name: &'static str, command: String, root: &Path) -> Self {
    Self {
      name,
      command,
      dir: root.to_path_buf(),
      envs: Vec::new(),
      artifacts: Vec::new(),
    }
  }
}

/// One stage's result, kept for the report.
struct Outcome {
  name: &'static str,
  command: String,
  ok: bool,
  seconds: u128,
  log: Option<PathBuf>,
}

// ── Entry point ───────────────────────────────────────────────────────────────

pub(crate) fn run(args: &[String]) -> Result<ExitCode, String> {
  if args.iter().any(|arg| arg == "-h" || arg == "--help") {
    println!("{}", usage());
    return Ok(ExitCode::SUCCESS);
  }

  let mut options = parse(args)?;
  let root = super::repo_root();
  let stamp = utc_stamp();

  let mut stages = build_stages(&root, &options)?;

  if options.e2e && !options.reuse_server && port_in_use(site_port()) {
    match resolve_busy_port(&options)? {
      PortChoice::Kill => kill_listener(site_port())?,
      PortChoice::Reuse => options.reuse_server = true,
      PortChoice::Stop => {
        return Err(format!(
          "port {} is in use, so the suite would test whatever server is running \
           there.\n  re-run with --kill-port to free it, or --reuse-server to test against it",
          site_port()
        ));
      }
    }
  }

  let log_dir = root.join(LOG_ROOT).join(&stamp);
  if options.export {
    fs::create_dir_all(&log_dir)
      .map_err(|err| format!("cannot create {}: {err}", log_dir.display()))?;
  }

  let count = stages.len() + usize::from(options.pagespeed);
  println!("cargo xtask test — {count} stage(s)");
  for stage in &stages {
    let name = stage.name;
    let command = stage.command.as_str();
    println!("  · {name}: {command}");
  }
  if options.pagespeed {
    println!("  · pagespeed: lighthouse, mobile + desktop");
  }

  let mut outcomes = Vec::new();
  let mut failed = false;

  let pagespeed = if options.pagespeed {
    let (outcome, section) = measure_pagespeed(&root, &options, &log_dir)?;
    if !outcome.ok {
      failed = true;
    }
    outcomes.push(outcome);
    Some(section)
  } else {
    None
  };

  while !stages.is_empty() {
    let stage = stages.remove(0);
    if failed && !options.keep_going {
      outcomes.push(Outcome {
        name: stage.name,
        command: stage.command,
        ok: false,
        seconds: 0,
        log: None,
      });
      let name = stage.name;
      println!("\n==> {name} skipped (a previous stage failed)");
      continue;
    }

    let name = stage.name;
    if name == "playwright" {
      free_port_before_e2e(&options)?;
    }
    let command = stage.command.as_str();
    println!("\n==> {name}\n    {command}");
    let log = if options.export {
      Some(log_dir.join(format!("{}.log", slug(stage.name))))
    } else {
      None
    };
    let outcome = execute(&stage, log.as_deref(), &root)?;
    if !outcome.ok {
      failed = true;
    }
    outcomes.push(outcome);

    // Write after every stage: an interrupted run still leaves the results it
    // had reached, instead of nothing.
    if options.export {
      write_report(&root, &options, &outcomes, &stamp, pagespeed.as_deref())?;
    }
  }

  if options.export {
    write_report(&root, &options, &outcomes, &stamp, pagespeed.as_deref())?;
    println!("\nreport: {}", root.join(REPORT_PATH).display());
    println!("logs:   {}", log_dir.display());
    if options.commit
      && let Err(err) = publish(&root, &options, &outcomes, &stamp)
    {
      eprintln!("warning: the report was not published: {err}");
    }
  }

  if let Some(hint) = browser_hint(&outcomes) {
    eprintln!("\nhint: {hint}");
  }

  Ok(if failed {
    ExitCode::FAILURE
  } else {
    ExitCode::SUCCESS
  })
}

fn build_stages(root: &Path, options: &Options) -> Result<Vec<Stage>, String> {
  let mut stages = Vec::new();

  if options.content {
    stages.push(Stage::new(
      "content",
      "bash scripts/ci.sh --export-only".to_owned(),
      root,
    ));
  }

  if options.build {
    let target = target_dir(root);
    let mut stage = Stage::new("build", "cargo leptos build".to_owned(), root);
    stage.artifacts = ARTIFACTS.iter().map(|name| target.join(name)).collect();
    stages.push(stage);
  }

  if options.rust {
    stages.push(Stage::new("rust", rust_command(), root));
  }

  if options.e2e {
    stages.push(e2e_stage(root, options)?);
  }

  if options.ci {
    stages.push(Stage::new("ci", "bash scripts/ci.sh".to_owned(), root));
  }

  Ok(stages)
}

fn rust_command() -> String {
  if tool_available("cargo", &["nextest", "--version"]) {
    "cargo nextest run --workspace".to_owned()
  } else {
    "cargo test --workspace".to_owned()
  }
}

fn e2e_stage(root: &Path, options: &Options) -> Result<Stage, String> {
  let tests = root.join("tests");
  if !tests.join("node_modules").is_dir() {
    return Err("tests/node_modules is missing — run `pnpm install` in tests/ first".to_owned());
  }

  let mut command = String::from("pnpm exec playwright test");
  for browser in &options.browsers {
    command.push_str(&format!(" --project={browser}"));
  }
  for extra in &options.passthrough {
    command.push(' ');
    command.push_str(&shell_quote(extra));
  }

  let mut stage = Stage::new("playwright", command, &tests);
  let base_url = format!("http://127.0.0.1:{}", site_port());
  let fresh = if options.reuse_server { "0" } else { "1" };
  stage
    .envs
    .push(("BASE_URL".to_owned(), base_url));
  stage
    .envs
    .push(("E2E_FRESH_SERVER".to_owned(), fresh.to_owned()));
  stage
    .envs
    .push(("E2E_PORT".to_owned(), site_port().to_string()));
  // A failing run must not block on the HTML reporter serving itself.
  stage
    .envs
    .push(("PLAYWRIGHT_HTML_OPEN".to_owned(), "never".to_owned()));
  if options.browsers.iter().any(|browser| browser != "chromium") {
    stage
      .envs
      .push(("E2E_ALL_BROWSERS".to_owned(), "1".to_owned()));
  }

  Ok(stage)
}

// ── Execution ─────────────────────────────────────────────────────────────────

fn execute(stage: &Stage, log: Option<&Path>, root: &Path) -> Result<Outcome, String> {
  let start = Instant::now();
  let mut command = Command::new("bash");
  command.current_dir(&stage.dir);

  match log {
    Some(path) => {
      let script = format!(
        "set -o pipefail\n{} 2>&1 | tee {}\n",
        stage.command,
        shell_quote(&path.display().to_string())
      );
      command.arg("-c").arg(script);
    }
    None => {
      command.arg("-c").arg(&stage.command);
    }
  }

  for (key, value) in &stage.envs {
    command.env(key, value);
  }

  let shell_command = stage.command.as_str();
  let status = command
    .status()
    .map_err(|err| format!("could not start `{shell_command}`: {err}"))?;

  let mut ok = status.success();
  if ok && !stage.artifacts.is_empty() {
    for artifact in &stage.artifacts {
      if resolve_artifact(artifact).is_none() {
        eprintln!("  ! missing build artifact: {}", artifact.display());
        ok = false;
      }
    }
    if ok {
      println!("  · artifacts present under {}", stage.artifacts[0].parent().unwrap_or(root).display());
    }
  }

  Ok(Outcome {
    name: stage.name,
    command: stage.command.clone(),
    ok,
    seconds: u128::from(start.elapsed().as_secs()),
    log: log.map(Path::to_path_buf),
  })
}

// ── PageSpeed ─────────────────────────────────────────────────────────────────

/// `--pagespeed`: measure the release build that is already serving the site.
///
/// Lighthouse is the only browser measurement the suite can make for itself, so
/// the numbers land in the same report as the tests instead of being copied out
/// of a terminal by hand.
fn measure_pagespeed(
  root: &Path,
  options: &Options,
  log_dir: &Path,
) -> Result<(Outcome, String), String> {
  let start = Instant::now();
  // One command, one terminal: if nothing is serving, build and serve the
  // release profile here instead of asking for a second shell.
  // A server someone else started can be an older build, and measuring that
  // reports a staleness as a result. Unless `--url` names a server explicitly,
  // build this working tree and serve it privately.
  let port = PAGESPEED_PORT;
  let mut spawned = None;
  let route = options.pagespeed_path.clone().unwrap_or_else(|| "/".to_owned());
  let route = if route.starts_with('/') { route } else { format!("/{route}") };
  let url = if let Some(url) = &options.pagespeed_url {
    format!("{}{route}", url.trim_end_matches('/'))
  } else {
    spawned = Some(start_release(root, port)?);
    format!("http://127.0.0.1:{port}{route}")
  };
  let chrome = chrome_path()?;
  let dir = log_dir.join("pagespeed");
  fs::create_dir_all(&dir).map_err(|err| err.to_string())?;

  println!("\n==> pagespeed\n    {url}");
  // ? The page total says what the browser fetched; this says what was built.
  // ? Without it, a change to the bundle can only be inferred from the page.
  if let Some(report) = bundle_report(root,) {
    println!("    bundle: {report}");
  }

  let mut scores = Vec::new();
  let mut timings = Vec::new();
  let mut notes = Vec::new();
  let mut failed = false;

  for (label, desktop) in [("mobile", false), ("desktop", true)] {
    let stem = dir.join(label);
    match lighthouse(root, &url, &chrome, &stem, label, desktop) {
      Ok((score_row, timing_row, found)) => {
        scores.push(score_row);
        timings.push(timing_row);
        for note in found {
          println!("    - {note}");
          notes.push(note);
        }
      }
      Err(err) => {
        eprintln!("  ! {label}: {err}");
        failed = true;
      }
    }
  }

  let mut section = vec![
    "## PageSpeed".to_owned(),
    String::new(),
    format!("Measured against `{url}`."),
    String::new(),
    "| Viewport | Perf | A11y | SEO |".to_owned(),
    "| --- | --- | --- | --- |".to_owned(),
  ];
  section.extend(scores);
  section.push(String::new());
  section.push("| Viewport | LCP | CLS | TBT | Weight | Req |".to_owned());
  section.push("| --- | --- | --- | --- | --- | --- |".to_owned());
  section.extend(timings);
  if !notes.is_empty() {
    section.push(String::new());
    section.push("Audits still failing:".to_owned());
    for note in &notes {
      section.push(format!("- {note}"));
    }
  }

  if let Some(mut child) = spawned {
    let _ = child.kill();
    let _ = child.wait();
    let _ = kill_listener(port);
  }

  let outcome = Outcome {
    name: "pagespeed",
    command: format!("lighthouse {url}"),
    ok: !failed,
    seconds: u128::from(start.elapsed().as_secs()),
    log: None,
  };
  Ok((outcome, section.join("\n")))
}

/// One viewport: run Lighthouse, print the headline, and return the two markdown
/// rows plus any accessibility or SEO audit that is still short of 1.
/// The sizes of the built bundle: what the release build actually produced,
/// read from the site the server is serving. The page total in the report says
/// what the browser fetched; this says what was built, which is the only way to
/// see the effect of a change to the WASM or the JS glue.
fn bundle_report(root : &Path,) -> Option<String> {
  let pkg = root.join("target/site/pkg",);
  let entries = fs::read_dir(&pkg,).ok()?.filter_map(Result::ok,).collect::<Vec<_>>();
  let mut parts = Vec::new();
  for extension in ["wasm", "js", "css"] {
    let largest = entries
      .iter()
      .map(|entry| entry.path(),)
      .filter(|path| path.extension().and_then(|ext| ext.to_str(),) == Some(extension,))
      .filter_map(|path| fs::metadata(&path,).ok().map(|meta| (path, meta.len(),)))
      .max_by_key(|(_, size,)| *size);
    let Some((path, size,)) = largest else {
      continue;
    };
    let gz = gzipped(&path,).map_or_else(|| "?".to_owned(), |bytes| format!("{}", bytes / 1024),);
    parts.push(format!("{extension} {} KiB (gz {gz} KiB)", size / 1024));
  }
  if parts.is_empty() { None } else { Some(parts.join(" | ")) }
}

fn gzipped(path : &Path,) -> Option<u64> {
  let output = Command::new("gzip",).args(["-9", "-c",]).arg(path,).output().ok()?;
  output.status.success().then_some(output.stdout.len() as u64,)
}

fn lighthouse(
  root: &Path,
  url: &str,
  chrome: &Path,
  stem: &Path,
  label: &str,
  desktop: bool,
) -> Result<(String, String, Vec<String>), String> {
  let target = stem.with_extension("json");
  let mut command = Command::new("pnpm");
  command
    .current_dir(root)
    .arg("dlx")
    .arg("lighthouse")
    .arg(url)
    .arg("--only-categories=performance,accessibility,seo")
    .arg("--chrome-flags=--headless=new --no-sandbox")
    .arg("--output=json")
    .arg("--quiet")
    .arg("--output-path")
    .arg(&target)
    .env("CHROME_PATH", chrome)
    .stdout(Stdio::null());
  if desktop {
    command.arg("--preset=desktop");
  }
  let output = command.output().map_err(|err| err.to_string())?;
  if !output.status.success() {
    return Err(explain(&output.stderr));
  }

  // Lighthouse names the file after --output-path, but has also written
  // `<stem>.report.json` across versions; take whichever landed.
  let mut json = stem.with_extension("json");
  if !json.is_file() {
    json = stem.with_extension("report.json");
  }
  if !json.is_file() {
    let dir = stem.parent().unwrap_or(root);
    return Err(format!("no report; {} holds {}", dir.display(), written(dir)));
  }

  let text = fs::read_to_string(&json).map_err(|err| err.to_string())?;
  let data: serde_json::Value = serde_json::from_str(&text).map_err(|err| err.to_string())?;

  let perf = percent(&data, "performance");
  let a11y = percent(&data, "accessibility");
  let seo = percent(&data, "seo");
  let lcp = display(&data, "largest-contentful-paint");
  let cls = display(&data, "cumulative-layout-shift");
  let tbt = display(&data, "total-blocking-time");
  let weight = display(&data, "total-byte-weight");
  let count = request_count(&data);

  let fcp = display(&data, "first-contentful-paint");
  let si = display(&data, "speed-index");
  let tti = display(&data, "interactive");

  println!("  {label}: {perf} perf, {a11y} a11y, {seo} seo");
  println!("  LCP {lcp} | CLS {cls} | {weight} | {count} requests");
  println!("  FCP {fcp} | SI {si} | TBT {tbt} | TTI {tti}");
  for line in main_thread(&data) {
    println!("  main thread: {line}");
  }
  println!("  LCP element: {}", lcp_element(&data));
  for line in opportunities(&data) {
    println!("    ~ {line}");
  }

  let score_row = row(&[label.to_owned(), perf, a11y, seo]);
  let units = count.to_string();
  let timing_row = row(&[label.to_owned(), lcp, cls, tbt, weight, units]);
  Ok((score_row, timing_row, findings(&data)))
}

/// Lighthouse hides its real complaint in a wall of progress output.
fn explain(stderr: &[u8]) -> String {
  let text = String::from_utf8_lossy(stderr);
  let lines: Vec<&str> = text.lines().filter(|line| !line.trim().is_empty()).collect();
  if lines.is_empty() {
    return "Lighthouse failed without saying why".to_owned();
  }
  let start = lines.len().saturating_sub(6);
  lines[start..].join("\n")
}

fn written(dir: &Path) -> String {
  let Ok(entries) = fs::read_dir(dir) else {
    return "nothing readable".to_owned();
  };
  let mut names = Vec::new();
  for entry in entries.flatten() {
    names.push(entry.file_name().to_string_lossy().into_owned());
  }
  if names.is_empty() {
    return "no files".to_owned();
  }
  names.join(", ")
}

/// Where the main thread went, in Lighthouse's own categories, and the shape of
/// the blocking tasks.
///
/// Total blocking time is one number, and a bad one says nothing about the
/// cause: "Style & Layout 2811 ms" and "Script Evaluation 661 ms" are different
/// bugs, and a task list that clusters on a five-second boundary names the code
/// responsible. Printing all of it beside the score means one run answers what
/// would otherwise take several rounds of poking at the JSON by hand.
fn main_thread(data: &serde_json::Value) -> Vec<String> {
  let mut lines = Vec::new();

  if let Some(items) = data["audits"]["mainthread-work-breakdown"]["details"]["items"].as_array() {
    let mut groups: Vec<(String, f64)> = items
      .iter()
      .filter_map(|item| {
        let label = item["groupLabel"].as_str()?.to_owned();
        Some((label, item["duration"].as_f64()?))
      })
      .collect();
    groups.sort_by(|left, right| right.1.total_cmp(&left.1));
    let top: Vec<String> = groups
      .iter()
      .take(3)
      .map(|(label, ms)| format!("{label} {ms:.0} ms"))
      .collect();
    if !top.is_empty() {
      lines.push(top.join(" · "));
    }
  }

  if let Some(items) = data["audits"]["long-tasks"]["details"]["items"].as_array()
    && !items.is_empty()
  {
    let tasks: Vec<(f64, f64)> = items
      .iter()
      .filter_map(|task| Some((task["startTime"].as_f64()?, task["duration"].as_f64()?)))
      .collect();
    let total: f64 = tasks.iter().map(|(_, duration)| *duration).sum();
    let first = tasks.iter().map(|(start, _)| *start).fold(f64::INFINITY, f64::min);
    let last = tasks
      .iter()
      .map(|(start, duration)| start + duration)
      .fold(0.0, f64::max);
    let worst = tasks.iter().map(|(_, duration)| *duration).fold(0.0, f64::max);
    let span = last - first;
    lines.push(format!(
      "blocking {} tasks, {total:.0} ms total, spanning {span:.0} ms from {first:.0} ms, worst {worst:.0} ms",
      tasks.len()
    ));
  }

  lines
}

/// Lighthouse's own savings estimates, largest first: what to fix next in its
/// words rather than in mine.
fn opportunities(data: &serde_json::Value) -> Vec<String> {
  let Some(audits) = data["audits"].as_object() else {
    return Vec::new();
  };
  let mut found = Vec::new();
  for (id, audit) in audits {
    let details = &audit["details"];
    let bytes = details["overallSavingsBytes"].as_f64().unwrap_or(0.0);
    let millis = details["overallSavingsMs"].as_f64().unwrap_or(0.0);
    if millis < 150.0 && bytes < 5120.0 {
      continue;
    }
    let text = format!("{id}: {millis:.0} ms, {:.0} KiB", bytes / 1024.0);
    found.push((millis, text));
  }
  found.sort_by(|left, right| right.0.total_cmp(&left.0));
  found.truncate(5);
  found.into_iter().map(|(_, text)| text).collect()
}

/// Which element Lighthouse thinks the LCP is. A late LCP is a font swap, an
/// image arriving after the carousel armed it, or plain bytes - and the fix is
/// completely different in each case.
fn lcp_element(data: &serde_json::Value) -> String {
  let Some(audits) = data["audits"].as_object() else {
    return "no audits".to_owned();
  };
  let mut seen = Vec::new();
  for (id, audit) in audits {
    if !id.to_lowercase().contains("lcp") {
      continue;
    }
    if let Some((at, snippet,)) = node_at(&audit["details"], 0,) {
      return format!("{id}: {at} {snippet}");
    }
    seen.push(id.clone());
  }
  if seen.is_empty() {
    return "no lcp audit carried a node".to_owned();
  }
  format!("no node; saw {seen:?}")
}

/// The LCP node sits at a different depth in different Lighthouse versions, so
/// look for the first `selector` rather than assuming a shape.
fn node_at(value: &serde_json::Value, depth: u8,) -> Option<(String, String,)> {
  if depth > 6 {
    return None;
  }
  if let Some(at) = value["selector"].as_str() {
    let snippet = value["snippet"].as_str().unwrap_or("");
    return Some((at.to_owned(), snippet.to_owned(),));
  }
  if let Some(items) = value.as_array() {
    for item in items {
      if let Some(found) = node_at(item, depth + 1,) {
        return Some(found);
      }
    }
  }
  if let Some(map) = value.as_object() {
    for child in map.values() {
      if let Some(found) = node_at(child, depth + 1,) {
        return Some(found);
      }
    }
  }
  None
}

fn row(cells: &[String]) -> String {
  format!("| {} |", cells.join(" | "))
}

fn percent(data: &serde_json::Value, name: &str) -> String {
  let score = data["categories"][name]["score"].as_f64();
  score.map_or_else(|| "?".to_owned(), |value| format!("{:.0}", value * 100.0))
}

fn display(data: &serde_json::Value, audit: &str) -> String {
  let value = data["audits"][audit]["displayValue"].as_str();
  value.map_or_else(|| "?".to_owned(), str::to_owned)
}

fn request_count(data: &serde_json::Value) -> usize {
  let items = &data["audits"]["network-requests"]["details"]["items"];
  items.as_array().map_or(0, Vec::len)
}

/// Accessibility and SEO audits that Lighthouse scored below 1, so the report
/// says what is actually left to fix instead of sending anyone to the HTML view.
fn findings(data: &serde_json::Value) -> Vec<String> {
  let mut notes = Vec::new();
  for category in ["accessibility", "seo"] {
    let Some(refs) = data["categories"][category]["auditRefs"].as_array() else {
      continue;
    };
    for entry in refs {
      let Some(id) = entry["id"].as_str() else {
        continue;
      };
      let audit = &data["audits"][id];
      if !audit["score"].as_f64().is_some_and(|score| score < 1.0) {
        continue;
      }
      let title = audit["title"].as_str().unwrap_or(id);
      let mut note = format!("{id}: {title}");
      if let Some(items) = audit["details"]["items"].as_array() {
        for item in items.iter().take(2) {
          if let Some(at) = item["node"]["selector"].as_str() {
            note.push_str(&format!(" [{at}]"));
          }
        }
      }
      notes.push(note);
    }
  }
  notes
}

/// Build the release profile and serve it on `port`, returning the child so the
/// caller can put it down again. Release matters: a debug build measures wrong.
fn start_release(root: &Path, port: u16) -> Result<Child, String> {
  if port_in_use(port) {
    return Err(format!("port {port} is busy; pass `--url` to measure that server"));
  }
  println!("  building the release profile of this working tree");

  let built = Command::new("cargo")
    .current_dir(root)
    .args(["leptos", "build", "--release"])
    .status()
    .map_err(|err| err.to_string())?;
  if !built.success() {
    return Err("cargo leptos build --release failed".to_owned());
  }

  let mut child = Command::new("cargo")
    .current_dir(root)
    .args(["leptos", "serve", "--release"])
    .env("PORT", port.to_string())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .map_err(|err| err.to_string())?;

  let started = Instant::now();
  while started.elapsed() < Duration::from_secs(180) {
    if port_in_use(port) {
      return Ok(child);
    }
    if let Ok(Some(_)) = child.try_wait() {
      return Err("the release server exited before it listened".to_owned());
    }
    thread::sleep(Duration::from_millis(500));
  }

  Err("the release server never started listening".to_owned())
}

/// The Chrome that Playwright already installed, unless `CHROME_PATH` says
/// otherwise. Lighthouse needs one and NixOS has no `/opt/google/chrome`.
fn chrome_path() -> Result<PathBuf, String> {
  if let Ok(value) = env::var("CHROME_PATH") {
    let path = PathBuf::from(value);
    if path.is_file() {
      return Ok(path);
    }
  }

  let home = env::var("HOME").map_err(|_| "HOME is not set".to_owned())?;
  let cache = PathBuf::from(home).join(".cache").join("ms-playwright");
  let mut queue = vec![cache];
  while let Some(dir) = queue.pop() {
    let Ok(entries) = fs::read_dir(&dir) else {
      continue;
    };
    for entry in entries.flatten() {
      let path = entry.path();
      if path.is_dir() {
        queue.push(path);
      } else if path.file_name().is_some_and(|name| name == "chrome") {
        return Ok(path);
      }
    }
  }

  let hint = "no Chrome to drive: run `pnpm --dir tests exec playwright install chromium` \
              (never `--with-deps` on NixOS) or set CHROME_PATH";
  Err(hint.to_owned())
}

// ── Report ────────────────────────────────────────────────────────────────────

/// Commit the summary and push it, so the next session can read the result
/// without a terminal transcript. Only `REPORT_PATH` is staged.
fn publish(
  root: &Path,
  options: &Options,
  outcomes: &[Outcome],
  stamp: &str,
) -> Result<(), String> {
  let status = run_git(root, &["status", "--porcelain", "--", REPORT_PATH])?;
  if status.trim().is_empty() {
    println!("report unchanged; nothing to commit");
    return Ok(());
  }

  let branch = run_git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
  if branch == "HEAD" || branch.is_empty() {
    return Err("detached HEAD: check out a branch before publishing a report".to_owned());
  }
  if branch == "main" {
    println!("report written; not committed because a push to main deploys production");
    return Ok(());
  }

  let failing = outcomes.iter().filter(|outcome| !outcome.ok).count();
  let verdict = if failing == 0 {
    "pass".to_owned()
  } else {
    format!("{failing} failing stage(s)")
  };
  let message = format!("test: record run {stamp} ({verdict})");

  let subject = message.as_str();
  run_git(root, &["add", "--", REPORT_PATH])?;
  run_git(root, &["commit", "-m", subject, "--", REPORT_PATH])?;
  println!("committed: {message}");

  if options.push {
    let remote_branch = branch.as_str();
    if let Err(err) = run_git(root, &["push", "origin", remote_branch]) {
      return Err(format!(
        "the commit is in place but pushing to origin/{remote_branch} failed ({err}); \
         run `gh auth setup-git` or fix the remote credentials, then `git push`"
      ));
    }
    println!("pushed to origin/{remote_branch}");
  } else {
    println!("not pushed (--no-push)");
  }

  Ok(())
}

fn write_report(
  root: &Path,
  options: &Options,
  outcomes: &[Outcome],
  stamp: &str,
  pagespeed: Option<&str>,
) -> Result<(), String> {
  let path = root.join(REPORT_PATH);
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent)
      .map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
  }
  let body = render_report(root, options, outcomes, stamp, pagespeed);
  fs::write(&path, body).map_err(|err| format!("cannot write {}: {err}", path.display()))
}

/// Playwright fails every spec at once when its browser build does not match the
/// installed package — 38 identical launch errors that hide the one-line fix.
fn browser_hint(outcomes: &[Outcome]) -> Option<String> {
  let missing = outcomes
    .iter()
    .filter(|outcome| !outcome.ok)
    .filter_map(|outcome| outcome.log.as_ref())
    .filter_map(|path| fs::read_to_string(path).ok())
    .any(|text| {
      text.contains("Executable doesn't exist")
        || text.contains("Looks like Playwright was just installed")
    });

  missing.then(|| {
    "Playwright's browser build does not match the installed package, so every spec \
     failed at launch. Run `pnpm exec playwright install chromium` (never \
     `--with-deps` on NixOS), then re-run."
      .to_owned()
  })
}

fn render_report(
  root: &Path,
  options: &Options,
  outcomes: &[Outcome],
  stamp: &str,
  pagespeed: Option<&str>,
) -> String {
  let failed: Vec<&Outcome> = outcomes.iter().filter(|outcome| !outcome.ok).collect();
  let verdict = if failed.is_empty() { "PASS" } else { "FAIL" };

  let mut lines = vec![
    "# Test report".to_owned(),
    String::new(),
    format!("- **Run:** {stamp}"),
    format!("- **Branch:** {}", git(root, &["rev-parse", "--abbrev-ref", "HEAD"])),
    format!("- **Commit:** {}", git(root, &["rev-parse", "--short", "HEAD"])),
    format!("- **Working tree:** {}", working_tree(root)),
    format!("- **Command:** `{}`", describe(options)),
    format!("- **Result:** **{verdict}**"),
    String::new(),
    "| Stage | Command | Result | Time | Log |".to_owned(),
    "| --- | --- | --- | --- | --- |".to_owned(),
  ];

  for outcome in outcomes {
    let result = if outcome.ok { "pass" } else { "FAIL" };
    let log = outcome
      .log
      .as_ref()
      .map_or_else(|| "—".to_owned(), |path| format!("`{}`", display_from_root(root, path)));
    let name = outcome.name;
    let command = outcome.command.as_str();
    let seconds = outcome.seconds;
    lines.push(format!("| {name} | `{command}` | {result} | {seconds}s | {log} |"));
  }

  if let Some(section) = pagespeed {
    lines.push(String::new());
    lines.push(section.to_owned());
  }

  if failed.is_empty() {
    lines.push(String::new());
    lines.push("No failures.".to_owned());
  } else {
    lines.push(String::new());
    lines.push("## Failures".to_owned());
    for outcome in &failed {
      let name = outcome.name;
      if outcome.log.is_none() && outcome.seconds == 0 {
        lines.push(format!("- `{name}` — skipped after an earlier failure"));
        continue;
      }
      let text = outcome
        .log
        .as_ref()
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_default();
      let failures = extract_failures(&text);
      if failures.is_empty() {
        lines.push(format!("- `{name}` — failed (see log)"));
      } else {
        lines.push(format!("- `{name}`:"));
        for failure in failures {
          lines.push(format!("  - {failure}"));
        }
      }
    }

    if let Some(hint) = browser_hint(outcomes) {
      lines.push(String::new());
      lines.push("## Hint".to_owned());
      lines.push(format!("- {hint}"));
    }

    for outcome in &failed {
      let Some(log) = outcome.log.as_ref() else {
        continue;
      };
      let Ok(text) = fs::read_to_string(log) else {
        continue;
      };
      let tail = tail_lines(&text, 60);
      lines.push(String::new());
      let name = outcome.name;
      lines.push(format!("## Tail of `{name}`"));
      lines.push("```text".to_owned());
      lines.push(tail);
      lines.push("```".to_owned());
    }
  }

  lines.push(String::new());
  lines.push(
    "Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run."
      .to_owned(),
  );
  lines.join("\n") + "\n"
}

fn describe(options: &Options) -> String {
  let mut parts = vec!["cargo xtask test".to_owned()];
  if options.build {
    parts.push("--build".to_owned());
  }
  if options.rust {
    parts.push("--xtask".to_owned());
  }
  if options.e2e {
    parts.push("--e2e".to_owned());
    parts.push(format!("--browser={}", options.browsers.join(",")));
  }
  if options.pagespeed {
    parts.push("--pagespeed".to_owned());
  }
  if let Some(url) = &options.pagespeed_url {
    parts.push(format!("--url {url}"));
  }
  if options.content {
    parts.push("--content".to_owned());
  }
  if options.ci {
    parts.push("--ci".to_owned());
  }
  if options.reuse_server {
    parts.push("--reuse-server".to_owned());
  }
  if options.kill_port {
    parts.push("--kill-port".to_owned());
  }
  if !options.commit {
    parts.push("--no-publish".to_owned());
  } else if !options.push {
    parts.push("--no-push".to_owned());
  }
  if !options.passthrough.is_empty() {
    parts.push(format!("-- {}", options.passthrough.join(" ")));
  }
  parts.join(" ")
}

/// Playwright prints `  12) [chromium] › specs/foo.spec.ts:4:3 › test name`.
fn extract_failures(text: &str) -> Vec<String> {
  let mut failures = Vec::new();
  for line in text.lines() {
    let trimmed = line.trim_start();
    let Some((head, rest)) = trimmed.split_once(')') else {
      continue;
    };
    if head.is_empty() || !head.chars().all(|character| character.is_ascii_digit()) {
      continue;
    }
    let rest = rest.trim();
    if rest.starts_with('[') || rest.starts_with("FAIL") {
      failures.push(format!("`{rest}`"));
    }
  }
  if failures.is_empty() {
    for line in text.lines() {
      let trimmed = line.trim();
      if trimmed.starts_with("---- ") || trimmed.contains("FAILED") {
        failures.push(format!("`{trimmed}`"));
      }
    }
  }
  failures.dedup();
  failures.truncate(40);
  failures
}

fn tail_lines(text: &str, count: usize) -> String {
  let lines: Vec<&str> = text.lines().collect();
  let start = lines.len().saturating_sub(count);
  lines[start..].join("\n")
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn utc_stamp() -> String {
  let output = Command::new("date").arg("-u").arg("+%Y%m%dT%H%M%SZ").output();
  match output {
    Ok(output) if output.status.success() => {
      String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }
    _ => "run".to_owned(),
  }
}

/// Like [`git`], but reports failures instead of swallowing them.
fn run_git(root: &Path, args: &[&str]) -> Result<String, String> {
  let output = Command::new("git")
    .arg("-C")
    .arg(root)
    .args(args)
    .output()
    .map_err(|err| format!("could not run git: {err}"))?;

  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr);
    return Err(format!("git {} failed: {}", args.join(" "), stderr.trim()));
  }

  Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn git(root: &Path, args: &[&str]) -> String {
  Command::new("git")
    .arg("-C")
    .arg(root)
    .args(args)
    .output()
    .ok()
    .filter(|output| output.status.success())
    .map_or_else(|| "unknown".to_owned(), |output| {
      String::from_utf8_lossy(&output.stdout).trim().to_owned()
    })
}

fn working_tree(root: &Path) -> String {
  let status = git(root, &["status", "--porcelain"]);
  if status.is_empty() || status == "unknown" {
    "clean".to_owned()
  } else {
    format!("{} modified path(s)", status.lines().count())
  }
}

fn target_dir(root: &Path) -> PathBuf {
  let output = Command::new("cargo")
    .arg("metadata")
    .arg("--format-version")
    .arg("1")
    .arg("--no-deps")
    .current_dir(root)
    .output();

  if let Ok(output) = output
    && output.status.success()
  {
    let text = String::from_utf8_lossy(&output.stdout);
    if let Some(rest) = text.split("\"target_directory\":\"").nth(1)
      && let Some(end) = rest.find('"')
    {
      return PathBuf::from(&rest[..end]);
    }
  }

  root.join("target")
}

fn tool_available(program: &str, args: &[&str]) -> bool {
  Command::new(program)
    .args(args)
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .status()
    .is_ok_and(|status| status.success())
}

pub(crate) enum PortChoice {
  Kill,
  Reuse,
  Stop,
}

const BUSY_KILL: &str = "kill the listener and start a fresh server";
const BUSY_REUSE: &str = "reuse the running server (it may serve a stale build)";
const BUSY_STOP: &str = "stop and leave it running (default)";

/// Ask what to do about an occupied port. A non-interactive run never kills
/// anything: it stops and explains the flags instead.
fn resolve_busy_port(options: &Options) -> Result<PortChoice, String> {
  ask_busy_port(options.kill_port, site_port())
}

/// Ask what to do about an occupied port, for a caller that knows which port and
/// whether killing was already asked for.
pub(crate) fn ask_busy_port(kill_asked: bool, port: u16) -> Result<PortChoice, String> {
  if kill_asked {
    return Ok(PortChoice::Kill);
  }
  // /dev/tty, not stdin: cargo, `mc`, and pipes all forward stdin differently,
  // but an interactive terminal is what the question actually needs.
  let Some(tty) = open_tty() else {
    return Ok(PortChoice::Stop);
  };
  if tool_available("gum", &["--version"]) {
    let picked = choose_with_gum(&tty, port)?;
    if let Some(choice) = picked {
      return Ok(choice);
    }
  }
  choose_with_prompt(tty, port)
}

fn open_tty() -> Option<fs::File> {
  fs::OpenOptions::new()
    .read(true)
    .write(true)
    .open("/dev/tty")
    .ok()
}

/// The dev shell ships `gum`, so prefer its picker.
///
/// gum draws the menu on stderr and prints the choice on stdout, so stderr is
/// left attached to the terminal and only stdout is captured. Capturing both
/// hides the menu while its stdin waits for a keypress — an invisible hang.
fn choose_with_gum(tty: &fs::File, port: u16) -> Result<Option<PortChoice>, String> {
  let header = format!("port {port} is already in use");
  let stdin = tty
    .try_clone()
    .map_err(|err| format!("cannot duplicate the terminal handle: {err}"))?;

  let mut child = Command::new("gum")
    .args([
      "choose",
      "--header",
      header.as_str(),
      "--header.foreground",
      "212",
      "--cursor",
      "> ",
      "--cursor.foreground",
      "82",
      BUSY_KILL,
      BUSY_REUSE,
      BUSY_STOP,
    ])
    .stdin(Stdio::from(stdin))
    .stdout(Stdio::piped())
    .stderr(Stdio::inherit())
    .spawn()
    .map_err(|err| format!("could not run gum: {err}"))?;

  // A picker that never returns would hang the run with nothing on screen.
  let deadline = Instant::now() + Duration::from_secs(120);
  loop {
    match child.try_wait() {
      Ok(Some(_)) => break,
      Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(100)),
      Ok(None) => {
        let _ = child.kill();
        return Err("gum did not return within 120s; the picker was killed".to_owned());
      }
      Err(err) => return Err(format!("cannot wait for gum: {err}")),
    }
  }

  let output = child
    .wait_with_output()
    .map_err(|err| format!("gum failed: {err}"))?;

  // Esc or ctrl-c cancels the picker: that is "stop".
  if !output.status.success() {
    return Ok(Some(PortChoice::Stop));
  }

  let answer = String::from_utf8_lossy(&output.stdout).trim().to_owned();
  Ok(match answer.as_str() {
    BUSY_KILL => Some(PortChoice::Kill),
    BUSY_REUSE => Some(PortChoice::Reuse),
    // gum succeeded but chose nothing usable: ask the plain way instead.
    _ => None,
  })
}

fn choose_with_prompt(mut tty: fs::File, port: u16) -> Result<PortChoice, String> {
  let question = format!(
    "port {port} is already in use (usually `cargo leptos watch`).\n  \
     [k] kill it and start a fresh server\n  \
     [r] reuse the running server (it may serve a stale build)\n  \
     [n] stop (default)\n> "
  );
  tty
    .write_all(question.as_bytes())
    .map_err(|err| format!("cannot write to the terminal: {err}"))?;
  tty
    .flush()
    .map_err(|err| format!("cannot flush the terminal: {err}"))?;

  let mut answer = String::new();
  io::BufReader::new(tty)
    .read_line(&mut answer)
    .map_err(|err| format!("cannot read the answer: {err}"))?;

  match answer.trim().to_ascii_lowercase().as_str() {
    "k" | "kill" | "y" | "yes" => Ok(PortChoice::Kill),
    "r" | "reuse" => Ok(PortChoice::Reuse),
    _ => Ok(PortChoice::Stop),
  }
}

/// SIGTERM the listener and any Leptos watcher above it, escalate to SIGKILL,
/// then wait for the port to drop.
pub(crate) fn kill_listener(port: u16) -> Result<(), String> {
  let pids = listener_pids(port)?;
  if pids.is_empty() {
    // Never report success on a port that is still serving: lsof cannot name a
    // listener owned by another user, and Playwright then fails on its own.
    if !port_in_use(port) {
      return Ok(());
    }
    return Err(format!(
      "port {port} is in use but lsof cannot name the process — it probably belongs to \
       another user, so this account cannot kill it\n{}",
      describe_listeners(port)
    ));
  }

  let targets = with_watchers(&pids);
  println!("killing listener(s) on port {port}: {}", targets.join(", "));

  for pid in &targets {
    let _ = Command::new("kill").arg(pid).status();
  }
  if wait_for_free(port, 40) {
    return Ok(());
  }

  for pid in &targets {
    let _ = Command::new("kill").arg("-9").arg(pid).status();
  }
  if wait_for_free(port, 40) {
    return Ok(());
  }

  Err(format!(
    "port {port} is still in use after killing {targets:?}:\n{}",
    describe_listeners(port)
  ))
}

fn listener_pids(port: u16) -> Result<Vec<String>, String> {
  let output = Command::new("lsof")
    .arg(format!("-tiTCP:{port}"))
    .arg("-sTCP:LISTEN")
    .output()
    .map_err(|err| format!("cannot run lsof to free port {port}: {err}"))?;

  Ok(
    String::from_utf8_lossy(&output.stdout)
      .lines()
      .map(str::trim)
      .filter(|line| !line.is_empty() && line.chars().all(|c| c.is_ascii_digit()))
      .map(str::to_owned)
      .collect(),
  )
}

/// `cargo leptos watch` keeps running after the server it spawned is killed and
/// rebinds the port on the next file change, so the watcher above the listener
/// goes too. Ancestors are only taken while they belong to `cargo leptos`: the
/// walk must never climb into the caller's own shell.
fn with_watchers(pids: &[String]) -> Vec<String> {
  let me = std::process::id().to_string();
  let mut targets: Vec<String> = pids.to_vec();

  for pid in pids {
    let mut current = pid.clone();
    for _ in 0..8 {
      let Ok(output) = Command::new("ps")
        .args(["-o", "ppid=", "-p", current.as_str()])
        .output()
      else {
        break;
      };
      let Ok(parent) = String::from_utf8_lossy(&output.stdout).trim().parse::<u32>() else {
        break;
      };
      if parent <= 1 {
        break;
      }

      let parent = parent.to_string();
      if parent == me || targets.contains(&parent) {
        break;
      }

      let Ok(output) = Command::new("ps")
        .args(["-o", "command=", "-p", parent.as_str()])
        .output()
      else {
        break;
      };
      let command = String::from_utf8_lossy(&output.stdout).to_lowercase();
      if !command.contains("leptos") {
        break;
      }

      targets.push(parent.clone());
      current = parent;
    }
  }

  targets
}

pub(crate) fn describe_listeners(port: u16) -> String {
  let pattern = format!("-iTCP:{port}");
  let Ok(output) = Command::new("lsof")
    .args(["-nP", pattern.as_str(), "-sTCP:LISTEN"])
    .output()
  else {
    return String::new();
  };

  String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// Free the port again immediately before the browser stage: a watcher that
/// survived, or one rebinding during an earlier stage, would otherwise reach
/// Playwright as "already used".
fn free_port_before_e2e(options: &Options) -> Result<(), String> {
  if !options.e2e || options.reuse_server || !options.kill_port {
    return Ok(());
  }
  if port_in_use(site_port()) {
    kill_listener(site_port())?;
  }
  Ok(())
}

fn wait_for_free(port: u16, ticks: u32) -> bool {
  for _ in 0..ticks {
    if !port_in_use(port) {
      return true;
    }
    thread::sleep(Duration::from_millis(100));
  }
  !port_in_use(port)
}

pub(crate) fn port_in_use(port: u16) -> bool {
  let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
  TcpStream::connect_timeout(&address, Duration::from_millis(300)).is_ok()
}

fn slug(name: &str) -> String {
  name
    .chars()
    .map(|character| {
      if character.is_ascii_alphanumeric() {
        character.to_ascii_lowercase()
      } else {
        '-'
      }
    })
    .collect()
}

fn display_from_root(root: &Path, path: &Path) -> String {
  path
    .strip_prefix(root)
    .unwrap_or(path)
    .display()
    .to_string()
}

fn shell_quote(value: &str) -> String {
  format!("'{}'", value.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
  use super::resolve_artifact;
  use std::fs;

  #[test]
  fn resolves_a_hashed_artifact_by_pattern() {
    let directory = std::env::temp_dir().join("craole-cc-resolve-artifact",);
    let _ = fs::remove_dir_all(&directory,);
    fs::create_dir_all(&directory,).unwrap();
    let hashed = directory.join("craole-cc.3Jk8sP0q2wXl5Tn1bY7vZQ.js",);
    fs::write(&hashed, b"x",).unwrap();

    assert_eq!(resolve_artifact(&directory.join("craole-cc.<hash>.js",),), Some(hashed),);
    // Absent extension, exact name present, and a name that is not the pattern.
    assert_eq!(resolve_artifact(&directory.join("craole-cc.<hash>.wasm",),), None,);
    assert_eq!(resolve_artifact(&directory.join("craole-cc.css",),), None,);

    let _ = fs::remove_dir_all(&directory,);
  }
}
