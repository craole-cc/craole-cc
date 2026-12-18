use std::{
  env,
  path::PathBuf,
  process::{Command, ExitStatus, Stdio}
};

use anyhow::{anyhow, Context, Result};

use crate::config::RunConfig;

pub fn info(config: &RunConfig, message: impl AsRef<str>) {
  if !config.is_quiet() {
    println!("info: {}", message.as_ref());
  }
}

pub fn warn(_config: &RunConfig, message: impl AsRef<str>) {
  eprintln!("warn: {}", message.as_ref());
}

pub fn debug(config: &RunConfig, message: impl AsRef<str>) {
  if config.is_debug() {
    println!("debug: {}", message.as_ref());
  }
}

pub fn command_exists(binary: &str) -> bool {
  env::var_os("PATH")
    .map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
    .unwrap_or_default()
    .iter()
    .any(|path| path.join(binary).exists())
}

pub fn home_dir() -> Result<PathBuf> {
  env::var_os("HOME")
    .map(PathBuf::from)
    .ok_or_else(|| anyhow!("HOME is not set"))
}

pub fn run_command(program: &str, args: &[&str], config: &RunConfig) -> Result<()> {
  if config.dry_run {
    println!("dry-run: {} {}", program, args.join(" "));
    return Ok(());
  }

  if config.is_verbose() {
    println!("run: {} {}", program, args.join(" "));
  }

  let status = Command::new(program)
    .args(args)
    .status()
    .with_context(|| format!("failed to launch {program}"))?;

  ensure_success(program, status)
}

pub fn try_command_output(program: &str, args: &[&str]) -> Option<String> {
  Command::new(program)
    .args(args)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .output()
    .ok()
    .filter(|output| output.status.success())
    .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn ensure_success(program: &str, status: ExitStatus) -> Result<()> {
  if status.success() {
    Ok(())
  } else {
    Err(anyhow!("{program} exited with status {status}"))
  }
}
