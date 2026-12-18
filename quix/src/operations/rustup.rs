use anyhow::Result;

use crate::{config::RunConfig, system};

use super::packages;

pub fn run(config: &RunConfig) -> Result<()> {
  packages::ensure_nix_package("rustup", "rustup", config)?;

  let toolchains = system::try_command_output("rustup", &["toolchain", "list"]).unwrap_or_default();
  if toolchains.contains("stable") {
    system::info(config, "stable rust toolchain already configured");
    return Ok(());
  }

  system::info(config, "setting up stable rust toolchain");
  system::run_command("rustup", &["default", "stable"], config)?;
  system::run_command(
    "rustup",
    &["component", "add", "clippy", "rustfmt", "rust-analyzer"],
    config
  )
}
