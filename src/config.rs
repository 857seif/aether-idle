use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::terminal::ShellKind;
use crate::theme::Accent;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {

    pub native_frame: bool,

    pub fullscreen: bool,

    pub recent_folders: Vec<PathBuf>,

    pub recent_files: Vec<PathBuf>,

    pub sidebar_width: f32,

    pub terminal_height: f32,

    pub sidebar_right: bool,

    pub terminal_top: bool,
    pub mono_size: f32,
    pub tab_size: u8,
    pub accent: Accent,
    pub minimap: bool,
    pub animations: bool,
    pub particles: bool,
    pub shell: u8,
    pub open_with: bool,

    pub file_assoc: u8,
    pub last_folder: Option<PathBuf>,
    pub welcome_seen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            native_frame: false,
            fullscreen: true,
            recent_folders: Vec::new(),
            recent_files: Vec::new(),
            sidebar_width: 292.0,
            terminal_height: 170.0,
            sidebar_right: false,
            terminal_top: false,
            mono_size: 13.5,
            tab_size: 4,
            accent: Accent::Aurora,
            minimap: true,
            animations: true,
            particles: true,
            shell: 1,
            open_with: false,
            file_assoc: 0,
            last_folder: None,
            welcome_seen: false,
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("APPDATA") {
        let path = PathBuf::from(dir).join("ARther");
        let _ = std::fs::create_dir_all(&path);
        return path;
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let path = base.join("arther-ide");
    let _ = std::fs::create_dir_all(&path);
    path
}

fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Self {
        match std::fs::read_to_string(settings_path()) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(settings_path(), text);
        }
    }

    pub fn shell_kind(&self) -> ShellKind {
        match self.shell {
            1 => ShellKind::Cmd,
            2 => ShellKind::Bash,
            _ => ShellKind::PowerShell,
        }
    }

    pub fn set_shell(&mut self, kind: ShellKind) {
        self.shell = match kind {
            ShellKind::PowerShell => 0,
            ShellKind::Cmd => 1,
            ShellKind::Bash => 2,
        };
    }
}
