mod app;
mod cli;
mod config;
mod detect;
mod operations;
mod system;

use anyhow::Result;
use clap::Parser as _;

fn main() -> Result<()> {
  let cli = cli::Cli::parse();
  let run_config = config::RunConfig::from_cli(&cli);
  let app = app::App::new(run_config);
  app.run(cli)
}
