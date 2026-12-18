use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "quix", version, about = "Rust replacement for the legacy bootstrap profile script")]
#[allow(clippy::struct_excessive_bools)]
pub struct Cli {
  #[arg(short = 'q', long, global = true, action = ArgAction::SetTrue)]
  pub quiet: bool,

  #[arg(short = 'v', long, global = true, action = ArgAction::SetTrue)]
  pub verbose: bool,

  #[arg(short = 'd', long, global = true, action = ArgAction::SetTrue)]
  pub debug: bool,

  #[arg(long, global = true, action = ArgAction::SetTrue)]
  pub dry_run: bool,

  #[command(subcommand)]
  pub command: Option<Command>
}

#[derive(Clone, Debug, Subcommand)]
pub enum Command {
  /// Run the full bootstrap flow.
  All(AllArgs),
  /// Configure monitor layout for the detected compositor/session.
  Monitors(MonitorArgs),
  /// Ensure tailscale is installed and connected.
  Tailscale,
  /// Ensure core utility packages are installed.
  Utilities,
  /// Ensure rustup and the stable Rust toolchain are ready.
  Rust,
  /// Bundle selected files into the clipboard as markdown fences.
  Clip(ClipArgs),
  /// Detect the active desktop, compositor, or window manager.
  Detect(DetectArgs)
}

#[derive(Clone, Debug, Args)]
pub struct AllArgs {
  #[command(flatten)]
  pub monitor: MonitorArgs
}

#[derive(Clone, Debug, Args)]
pub struct MonitorArgs {
  #[arg(long, default_value = "eDP-1")]
  pub internal_name: String,

  #[arg(long, default_value = "1920x1080@144")]
  pub internal_res: String,

  #[arg(long, default_value = "HDMI-A-1")]
  pub external_name: String,

  #[arg(long, default_value = "1920x1080@100")]
  pub external_res: String,

  #[arg(long = "pos", value_enum, default_value_t = MonitorPosition::Right)]
  pub external_pos: MonitorPosition
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum MonitorPosition {
  Left,
  Right,
  Top,
  Bottom
}

#[derive(Clone, Debug, Args)]
pub struct ClipArgs {
  #[arg(long, action = ArgAction::SetTrue)]
  pub no_ignore: bool,

  #[arg(long, action = ArgAction::SetTrue)]
  pub no_recurse: bool,

  #[arg()]
  pub paths: Vec<String>
}

#[derive(Clone, Debug, Args)]
pub struct DetectArgs {
  #[arg(long, action = ArgAction::SetTrue)]
  pub json: bool
}
