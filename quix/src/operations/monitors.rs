use std::fs;

use anyhow::{anyhow, Context, Result};

use crate::{
  cli::{MonitorArgs, MonitorPosition},
  config::RunConfig,
  detect::{self, SessionFlavor},
  system
};

pub fn run(args: &MonitorArgs, config: &RunConfig) -> Result<()> {
  let session = detect::detect_session();
  system::info(
    config,
    format!("detected {} on {:?}", session.flavor.label(), session.protocol)
  );

  match session.flavor {
    SessionFlavor::Hyprland => apply_hyprland(args, config),
    SessionFlavor::Niri
    | SessionFlavor::Sway
    | SessionFlavor::River
    | SessionFlavor::I3
    | SessionFlavor::Bspwm
    | SessionFlavor::Qtile
    | SessionFlavor::Awesome
    | SessionFlavor::Xmonad
    | SessionFlavor::Gnome
    | SessionFlavor::Plasma
    | SessionFlavor::Cinnamon
    | SessionFlavor::Xfce
    | SessionFlavor::Lxqt
    | SessionFlavor::Mate
    | SessionFlavor::Unknown(_) => Err(anyhow!(
      "monitor automation is not implemented for {} yet; detection succeeded so a dedicated backend can be added cleanly",
      session.flavor.label()
    ))
  }
}

fn apply_hyprland(args: &MonitorArgs, config: &RunConfig) -> Result<()> {
  let layout = calculate_layout(args)?;
  let config_path = system::home_dir()?.join(".config/hypr/hyprland.conf");
  let original = fs::read_to_string(&config_path)
    .with_context(|| format!("failed to read {}", config_path.display()))?;

  let updated = upsert_monitor_line(
    &upsert_monitor_line(
      &original,
      &args.internal_name,
      &format!(
        "monitor={}, {}, {}, 1",
        args.internal_name, args.internal_res, layout.internal_pos
      )
    ),
    &args.external_name,
    &format!(
      "monitor={}, {}, {}, 1",
      args.external_name, args.external_res, layout.external_pos
    )
  );

  if updated == original {
    system::info(config, "hyprland monitor config already matches requested layout");
    return Ok(());
  }

  if config.dry_run {
    println!("dry-run: would update {}", config_path.display());
    println!("  internal -> {}", layout.internal_pos);
    println!("  external -> {}", layout.external_pos);
    return Ok(());
  }

  fs::write(&config_path, updated)
    .with_context(|| format!("failed to write {}", config_path.display()))?;

  if system::command_exists("hyprctl") {
    system::run_command("hyprctl", &["reload"], config)?;
  }

  Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Layout {
  internal_pos: String,
  external_pos: String
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Resolution {
  width: u32,
  height: u32
}

fn calculate_layout(args: &MonitorArgs) -> Result<Layout> {
  let internal = parse_resolution(&args.internal_res)?;
  let external = parse_resolution(&args.external_res)?;

  let (internal_pos, external_pos) = match args.external_pos {
    MonitorPosition::Left => (format!("{}x0", external.width), "0x0".to_owned()),
    MonitorPosition::Right => ("0x0".to_owned(), format!("{}x0", internal.width)),
    MonitorPosition::Top => (format!("0x{}", external.height), "0x0".to_owned()),
    MonitorPosition::Bottom => ("0x0".to_owned(), format!("0x{}", internal.height))
  };

  Ok(Layout {
    internal_pos,
    external_pos
  })
}

fn parse_resolution(raw: &str) -> Result<Resolution> {
  let dimensions = raw
    .split('@')
    .next()
    .ok_or_else(|| anyhow!("invalid resolution: {raw}"))?;
  let (width, height) = dimensions
    .split_once('x')
    .ok_or_else(|| anyhow!("invalid resolution: {raw}"))?;

  Ok(Resolution {
    width: width.parse().with_context(|| format!("invalid width in {raw}"))?,
    height: height.parse().with_context(|| format!("invalid height in {raw}"))?
  })
}

fn upsert_monitor_line(content: &str, monitor_name: &str, replacement: &str) -> String {
  let target_prefix = format!("monitor={monitor_name}");
  let mut replaced = false;
  let mut lines = Vec::new();

  for line in content.lines() {
    if line.trim_start().starts_with(&target_prefix) {
      lines.push(replacement.to_owned());
      replaced = true;
    } else {
      lines.push(line.to_owned());
    }
  }

  if !replaced {
    lines.push(replacement.to_owned());
  }

  let mut output = lines.join("\n");
  output.push('\n');
  output
}

#[cfg(test)]
mod tests {
  use super::{calculate_layout, parse_resolution, upsert_monitor_line};
  use crate::cli::{MonitorArgs, MonitorPosition};

  fn args(position: MonitorPosition) -> MonitorArgs {
    MonitorArgs {
      internal_name: "eDP-1".to_owned(),
      internal_res: "1920x1080@144".to_owned(),
      external_name: "HDMI-A-1".to_owned(),
      external_res: "1920x1080@100".to_owned(),
      external_pos: position
    }
  }

  #[test]
  fn parses_resolution_with_refresh_rate() {
    let resolution = parse_resolution("2560x1440@144").expect("resolution should parse");
    assert_eq!(resolution.width, 2560);
    assert_eq!(resolution.height, 1440);
  }

  #[test]
  fn calculates_right_hand_layout() {
    let layout = calculate_layout(&args(MonitorPosition::Right)).expect("layout should compute");
    assert_eq!(layout.internal_pos, "0x0");
    assert_eq!(layout.external_pos, "1920x0");
  }

  #[test]
  fn upserts_hypr_monitor_lines() {
    let updated = upsert_monitor_line(
      "monitor=eDP-1, preferred, auto, 1\n",
      "HDMI-A-1",
      "monitor=HDMI-A-1, 1920x1080@100, 1920x0, 1"
    );
    assert!(updated.contains("monitor=HDMI-A-1, 1920x1080@100, 1920x0, 1"));
  }
}
