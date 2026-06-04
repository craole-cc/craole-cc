use std::{
  collections::BTreeSet,
  env,
  fs,
  path::{Path, PathBuf}
};

use anyhow::Result;
use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Protocol {
  Wayland,
  X11,
  Tty,
  Unknown
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", content = "name", rename_all = "kebab-case")]
pub enum SessionFlavor {
  Hyprland,
  Niri,
  Sway,
  River,
  I3,
  Bspwm,
  Qtile,
  Awesome,
  Xmonad,
  Gnome,
  Plasma,
  Cinnamon,
  Xfce,
  Lxqt,
  Mate,
  Unknown(String)
}

impl SessionFlavor {
  #[must_use]
  pub fn label(&self) -> &str {
    match self {
      Self::Hyprland => "hyprland",
      Self::Niri => "niri",
      Self::Sway => "sway",
      Self::River => "river",
      Self::I3 => "i3",
      Self::Bspwm => "bspwm",
      Self::Qtile => "qtile",
      Self::Awesome => "awesome",
      Self::Xmonad => "xmonad",
      Self::Gnome => "gnome",
      Self::Plasma => "plasma",
      Self::Cinnamon => "cinnamon",
      Self::Xfce => "xfce",
      Self::Lxqt => "lxqt",
      Self::Mate => "mate",
      Self::Unknown(value) => value.as_str()
    }
  }
}

#[derive(Clone, Debug, Serialize)]
pub struct SessionInfo {
  pub protocol: Protocol,
  pub flavor: SessionFlavor,
  pub current_desktop: Option<String>,
  pub session_desktop: Option<String>,
  pub desktop_session: Option<String>,
  pub wayland_display: Option<String>,
  pub x_display: Option<String>,
  pub process_hints: Vec<String>
}

pub fn print_detected_session(as_json: bool) -> Result<()> {
  let session = detect_session();

  if as_json {
    println!("{}", serde_json::to_string_pretty(&session)?);
    return Ok(());
  }

  println!("protocol: {}", protocol_label(&session.protocol));
  println!("flavor:   {}", session.flavor.label());
  if let Some(value) = &session.current_desktop {
    println!("current:  {value}");
  }
  if let Some(value) = &session.session_desktop {
    println!("session:  {value}");
  }
  if let Some(value) = &session.desktop_session {
    println!("desktop:  {value}");
  }
  if !session.process_hints.is_empty() {
    println!("hints:    {}", session.process_hints.join(", "));
  }

  Ok(())
}

#[must_use]
pub fn detect_session() -> SessionInfo {
  let current_desktop = env::var("XDG_CURRENT_DESKTOP").ok().filter(|value| !value.is_empty());
  let session_desktop = env::var("XDG_SESSION_DESKTOP").ok().filter(|value| !value.is_empty());
  let desktop_session = env::var("DESKTOP_SESSION").ok().filter(|value| !value.is_empty());
  let wayland_display = env::var("WAYLAND_DISPLAY").ok().filter(|value| !value.is_empty());
  let x_display = env::var("DISPLAY").ok().filter(|value| !value.is_empty());
  let session_type = env::var("XDG_SESSION_TYPE").ok().filter(|value| !value.is_empty());
  let process_hints = detect_process_hints();

  let protocol = match session_type.as_deref() {
    Some("wayland") => Protocol::Wayland,
    Some("x11") => Protocol::X11,
    Some("tty") => Protocol::Tty,
    Some(_) | None => {
      if wayland_display.is_some() {
        Protocol::Wayland
      } else if x_display.is_some() {
        Protocol::X11
      } else {
        Protocol::Unknown
      }
    }
  };

  let flavor = detect_flavor(
    current_desktop.as_deref(),
    session_desktop.as_deref(),
    desktop_session.as_deref(),
    &process_hints
  );

  SessionInfo {
    protocol,
    flavor,
    current_desktop,
    session_desktop,
    desktop_session,
    wayland_display,
    x_display,
    process_hints
  }
}

const fn protocol_label(protocol: &Protocol) -> &'static str {
  match protocol {
    Protocol::Wayland => "wayland",
    Protocol::X11 => "x11",
    Protocol::Tty => "tty",
    Protocol::Unknown => "unknown"
  }
}

fn detect_flavor(
  current_desktop: Option<&str>,
  session_desktop: Option<&str>,
  desktop_session: Option<&str>,
  process_hints: &[String]
) -> SessionFlavor {
  for candidate in [current_desktop, session_desktop, desktop_session]
    .into_iter()
    .flatten()
    .flat_map(split_desktop_tokens)
  {
    if let Some(flavor) = map_flavor(candidate) {
      return flavor;
    }
  }

  for hint in process_hints {
    if let Some(flavor) = map_flavor(hint) {
      return flavor;
    }
  }

  SessionFlavor::Unknown("unknown".to_owned())
}

fn split_desktop_tokens(value: &str) -> impl Iterator<Item = &str> {
  value.split([':', ';', ' ']).filter(|item| !item.is_empty())
}

fn map_flavor(raw: &str) -> Option<SessionFlavor> {
  let normalized = raw.trim().to_ascii_lowercase();

  let flavor = match normalized.as_str() {
    "hyprland" => SessionFlavor::Hyprland,
    "niri" => SessionFlavor::Niri,
    "sway" => SessionFlavor::Sway,
    "river" => SessionFlavor::River,
    "i3" | "i3wm" => SessionFlavor::I3,
    "bspwm" => SessionFlavor::Bspwm,
    "qtile" => SessionFlavor::Qtile,
    "awesome" | "awesomewm" => SessionFlavor::Awesome,
    "xmonad" => SessionFlavor::Xmonad,
    "gnome" | "ubuntu" => SessionFlavor::Gnome,
    "kde" | "plasma" | "plasmawayland" | "plasmax11" => SessionFlavor::Plasma,
    "cinnamon" => SessionFlavor::Cinnamon,
    "xfce" | "xfce4" => SessionFlavor::Xfce,
    "lxqt" => SessionFlavor::Lxqt,
    "mate" => SessionFlavor::Mate,
    _ => {
      if normalized.contains("hypr") {
        SessionFlavor::Hyprland
      } else if normalized.contains("gnome") {
        SessionFlavor::Gnome
      } else if normalized.contains("plasma") || normalized.contains("kde") {
        SessionFlavor::Plasma
      } else if normalized.contains("cinnamon") {
        SessionFlavor::Cinnamon
      } else if normalized.contains("xfce") {
        SessionFlavor::Xfce
      } else {
        return None;
      }
    }
  };

  Some(flavor)
}

fn detect_process_hints() -> Vec<String> {
  let proc_dir = Path::new("/proc");
  let mut hints = BTreeSet::new();

  let known = [
    "hyprland",
    "niri",
    "sway",
    "river",
    "i3",
    "bspwm",
    "qtile",
    "awesome",
    "xmonad",
    "gnome-shell",
    "kwin_wayland",
    "kwin_x11",
    "cinnamon",
    "xfwm4",
    "mate-session"
  ];

  let Ok(entries) = fs::read_dir(proc_dir) else {
    return Vec::new();
  };

  for entry in entries.flatten() {
    let path: PathBuf = entry.path();
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
      continue;
    };
    if !name.chars().all(|char| char.is_ascii_digit()) {
      continue;
    }

    let comm_path = path.join("comm");
    let Ok(comm) = fs::read_to_string(comm_path) else {
      continue;
    };
    let command = comm.trim().to_ascii_lowercase();
    if known.iter().any(|known_name| command == *known_name) {
      hints.insert(command);
    }
  }

  hints.into_iter().collect()
}

#[cfg(test)]
mod tests {
  use super::{detect_flavor, SessionFlavor};

  #[test]
  fn flavor_prefers_current_desktop() {
    let flavor = detect_flavor(Some("Hyprland:GNOME"), Some("gnome"), None, &[]);
    assert!(matches!(flavor, SessionFlavor::Hyprland));
  }

  #[test]
  fn flavor_uses_process_hints_as_fallback() {
    let flavor = detect_flavor(None, None, None, &["niri".to_owned()]);
    assert!(matches!(flavor, SessionFlavor::Niri));
  }
}
