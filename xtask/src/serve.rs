//! `cargo xtask serve` — start the dev server, but find out first whether the
//! port is free.
//!
//! `cargo leptos watch` compiles for minutes before it binds, so a port held by
//! a leftover server costs a full build to discover. This lives in `xtask`
//! rather than the shell on purpose: `mc serve` is baked into a Nix store path
//! at shell entry, so a fixed shell script stays stale until the devshell is
//! rebuilt and re-entered, while `cargo xtask` is compiled from this checkout
//! every time it runs.
//!
//! Nothing is killed here. Choosing to stop a process is the operator's call.

use std::{
  env,
  fs,
  net::{
    Ipv4Addr,
    SocketAddr,
    TcpStream,
  },
  os::unix::process::CommandExt,
  process::{
    Command,
    ExitCode,
  },
  time::Duration,
};

const DEFAULT_PORT : u16 = 3005;

fn port_from_manifest() -> Option<u16> {
  let manifest = fs::read_to_string("Cargo.toml",).ok()?;
  let line = manifest.lines().find(|line| line.trim_start().starts_with("site-addr",))?;
  let (_, address,) = line.split_once('=',)?;
  let address = address.trim().trim_matches('"',);
  address.rsplit_once(':',)?.1.trim().parse::<u16>().ok()
}

fn who_holds(port : u16) -> String {
  let output = Command::new("ss",)
    .args(["-H", "-ltnp", &format!("sport = :{port}")])
    .output();
  match output {
    Ok(output,) if output.status.success() => String::from_utf8_lossy(&output.stdout,).trim().to_owned(),
    _ => String::new(),
  }
}

pub fn run(rest : &[String],) -> Result<ExitCode, String> {
  let port = env::var("PORT",)
    .ok()
    .and_then(|value| value.trim().parse::<u16>().ok(),)
    .or_else(port_from_manifest,)
    .unwrap_or(DEFAULT_PORT,);

  let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port),);
  let busy = TcpStream::connect_timeout(&address, Duration::from_millis(400),).is_ok();
  if busy {
    let held = who_holds(port,);
    let mut message = format!("serve: port {port} is already in use",);
    if !held.is_empty() {
      message.push_str(&format!("\n{held}",),);
    }
    message.push_str(
      "\nserve: stop that process, or set `site-addr` in Cargo.toml to a free port",
    );
    return Err(message,);
  }

  // `exec` so Ctrl-C reaches cargo-leptos exactly as it would have anyway.
  let error = Command::new("cargo",).args(["leptos", "watch"]).args(rest,).exec();
  Err(format!("serve: could not start cargo leptos watch: {error}",),)
}
