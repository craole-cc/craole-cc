use anyhow::Result;

use crate::{config::RunConfig, system};

const UTILITIES: [(&str, &str); 5] = [
  ("gum", "gum"),
  ("fd", "fd"),
  ("wl-clipboard", "wl-copy"),
  ("shellcheck", "shellcheck"),
  ("shfmt", "shfmt")
];

pub fn run_utilities(config: &RunConfig) -> Result<()> {
  for (package, binary) in UTILITIES {
    ensure_nix_package(package, binary, config)?;
  }

  Ok(())
}

pub fn ensure_nix_package(package: &str, binary: &str, config: &RunConfig) -> Result<()> {
  if system::command_exists(binary) {
    system::debug(config, format!("{binary} already available"));
    return Ok(());
  }

  system::info(config, format!("installing {package} via nix profile"));
  let target = format!("nixpkgs#{package}");
  system::run_command("nix", &["profile", "add", target.as_str()], config)
}
