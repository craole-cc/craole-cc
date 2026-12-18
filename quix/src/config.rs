use crate::cli::Cli;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verbosity {
  Quiet,
  Info,
  Verbose,
  Debug,
  DryRun
}

#[derive(Clone, Debug)]
pub struct RunConfig {
  pub verbosity: Verbosity,
  pub dry_run: bool
}

impl RunConfig {
  #[must_use]
  pub const fn from_cli(cli: &Cli) -> Self {
    let verbosity = if cli.dry_run {
      Verbosity::DryRun
    } else if cli.debug {
      Verbosity::Debug
    } else if cli.verbose {
      Verbosity::Verbose
    } else if cli.quiet {
      Verbosity::Quiet
    } else {
      Verbosity::Info
    };

    Self {
      verbosity,
      dry_run: cli.dry_run
    }
  }

  #[must_use]
  pub const fn is_quiet(&self) -> bool {
    matches!(self.verbosity, Verbosity::Quiet)
  }

  #[must_use]
  pub const fn is_verbose(&self) -> bool {
    matches!(self.verbosity, Verbosity::Verbose | Verbosity::Debug)
  }

  #[must_use]
  pub const fn is_debug(&self) -> bool {
    matches!(self.verbosity, Verbosity::Debug)
  }
}
