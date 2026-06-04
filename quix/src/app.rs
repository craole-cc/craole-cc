use anyhow::Result;

use crate::{
  cli::{Cli, Command},
  config::RunConfig,
  operations::{clip, monitors, packages, rustup, tailscale}
};

pub struct App {
  config: RunConfig
}

impl App {
  #[must_use]
  pub const fn new(config: RunConfig) -> Self {
    Self { config }
  }

  pub fn run(&self, cli: Cli) -> Result<()> {
    match cli.command.unwrap_or_else(|| Command::All(crate::cli::AllArgs {
      monitor: crate::cli::MonitorArgs {
        internal_name: "eDP-1".to_owned(),
        internal_res: "1920x1080@144".to_owned(),
        external_name: "HDMI-A-1".to_owned(),
        external_res: "1920x1080@100".to_owned(),
        external_pos: crate::cli::MonitorPosition::Right
      }
    })) {
      Command::All(args) => {
        monitors::run(&args.monitor, &self.config)?;
        tailscale::run(&self.config)?;
        packages::run_utilities(&self.config)?;
        rustup::run(&self.config)?;
      }
      Command::Monitors(args) => monitors::run(&args, &self.config)?,
      Command::Tailscale => tailscale::run(&self.config)?,
      Command::Utilities => packages::run_utilities(&self.config)?,
      Command::Rust => rustup::run(&self.config)?,
      Command::Clip(args) => clip::run(&args, &self.config)?,
      Command::Detect(args) => crate::detect::print_detected_session(args.json)?
    }

    Ok(())
  }
}
