//! `cargo xtask serve` — start the dev server, after settling who owns the port.
//!
//! `cargo leptos watch` compiles for minutes before it binds, so a port held by a
//! leftover server costs a full build to discover. This lives in `xtask` rather
//! than the shell on purpose: `mc serve` is baked into a Nix store path at shell
//! entry, so a fixed shell script stays stale until the devshell is rebuilt and
//! re-entered, while `cargo xtask` is compiled from this checkout every run.
//!
//! Nothing is killed without being asked: an occupied port prompts (`[k]`/`[r]`/
//! `[n]`, or a gum picker), `--kill-port`/`--restart` answers in advance, and a
//! non-interactive run stops and explains. The decision stays with the operator.

use std::{
  env,
  fs,
  os::unix::process::CommandExt,
  process::{
    Command,
    ExitCode,
  },
  thread,
  time::{
    Duration,
    Instant,
  },
};

use crate::test_suite::{
  self,
  PortChoice,
};

const DEFAULT_PORT : u16 = 3005;

/// `--kill-port` matches `xtask test`; `--restart` is the same thing spelled the
/// way a dev-server user expects.
fn kill_asked(args : &[String],) -> bool {
  args
    .iter()
    .any(|arg| matches!(arg.as_str(), "--kill-port" | "--restart" | "--kill"),)
}

fn passthrough(args : &[String],) -> Vec<String> {
  args
    .iter()
    .filter(|arg| !matches!(arg.as_str(), "--kill-port" | "--restart" | "--kill"),)
    .cloned()
    .collect()
}

fn port_from_manifest() -> Option<u16> {
  let manifest = fs::read_to_string("Cargo.toml",).ok()?;
  let line = manifest.lines().find(|line| line.trim_start().starts_with("site-addr",),)?;
  let (_, address,) = line.split_once('=',)?;
  let address = address.trim().trim_matches('"',);
  address.rsplit_once(':',)?.1.trim().parse::<u16>().ok()
}

fn resolve_port() -> u16 {
  env::var("PORT",)
    .ok()
    .and_then(|value| value.trim().parse::<u16>().ok(),)
    .or_else(port_from_manifest,)
    .unwrap_or(DEFAULT_PORT,)
}

fn watch(args : &[String],) -> Result<ExitCode, String> {
  // `exec` so Ctrl-C reaches cargo-leptos exactly as it would have anyway.
  let error = Command::new("cargo",).args(["leptos", "watch"]).args(args,).exec();
  Err(format!("serve: could not start cargo leptos watch: {error}",),)
}

pub fn run(rest : &[String],) -> Result<ExitCode, String> {
  let port = resolve_port();
  let args = passthrough(rest,);

  if !test_suite::port_in_use(port,) {
    return watch(&args,);
  }

  match test_suite::ask_busy_port(kill_asked(rest,), port,)? {
    PortChoice::Kill => {
      test_suite::kill_listener(port,)?;
      // kill_listener waits, but a socket in TIME_WAIT or a supervisor that
      // restarts its child can still hold it.
      let deadline = Instant::now() + Duration::from_secs(5,);
      while test_suite::port_in_use(port,) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(100,),);
      }
      if test_suite::port_in_use(port,) {
        return Err(format!(
          "serve: port {port} is still held after killing its listener\n{}",
          test_suite::describe_listeners(port,),
        ),);
      }
      watch(&args,)
    }
    PortChoice::Reuse => {
      println!("serve: reusing the server already on port {port} — a fresh build needs [k]ill or --kill-port",);
      Ok(ExitCode::SUCCESS,)
    }
    PortChoice::Stop => {
      let held = test_suite::describe_listeners(port,);
      let mut message = format!("serve: port {port} is already in use",);
      if !held.is_empty() {
        message.push_str(&format!("\n{held}",),);
      }
      message.push_str(
        "\nserve: re-run with --kill-port to free it, or set `site-addr` in Cargo.toml to a free port",
      );
      Err(message,)
    }
  }
}
