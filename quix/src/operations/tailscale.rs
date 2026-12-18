use anyhow::Result;

use crate::{config::RunConfig, system};

use super::packages;

pub fn run(config: &RunConfig) -> Result<()> {
  packages::ensure_nix_package("tailscale", "tailscale", config)?;

  let daemon_running = system::try_command_output("pgrep", &["tailscaled"])
    .is_some_and(|output| !output.is_empty());

  if !daemon_running {
    system::info(config, "starting tailscaled");
    system::run_command(
      "sudo",
      &["tailscaled", "--state=/var/lib/tailscale/tailscaled.state"],
      config
    )?;
  }

  if system::try_command_output("tailscale", &["status"]).is_some() {
    system::info(config, "tailscale already connected");
    return Ok(());
  }

  system::info(config, "bringing tailscale up");
  system::run_command("sudo", &["tailscale", "up"], config)
}
