use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShellKind {
    PowerShell,
    Cmd,
    Bash,
}

impl ShellKind {
    pub const ALL: [ShellKind; 3] = [ShellKind::PowerShell, ShellKind::Cmd, ShellKind::Bash];

    pub const fn label(self) -> &'static str {
        match self {
            ShellKind::PowerShell => "PowerShell",
            ShellKind::Cmd => "CMD",
            ShellKind::Bash => "Bash",
        }
    }

    pub(crate) fn program(&self) -> Option<(String, Vec<String>)> {
        match self {
            ShellKind::PowerShell => {
                if which("pwsh").is_some() {
                    Some((
                        "pwsh".into(),
                        vec!["-NoLogo".into(), "-NoProfile".into(), "-Command".into(), "-".into()],
                    ))
                } else {
                    Some((
                        "powershell".into(),
                        vec!["-NoLogo".into(), "-NoProfile".into(), "-Command".into(), "-".into()],
                    ))
                }
            }
            ShellKind::Cmd => Some((
                "cmd".into(),
                vec!["/Q".into(), "/K".into(), "prompt $S".into()],
            )),
            ShellKind::Bash => which("bash").map(|_| ("bash".into(), vec!["--noprofile".into()])),
        }
    }

    pub(crate) fn marker(&self, cwd_expr: &str) -> String {
        match self {
            ShellKind::PowerShell => {
                format!("; Write-Host \"`n::ARTHER_DONE::{cwd_expr}\"")
            }
            ShellKind::Cmd => format!(" & echo ::ARTHER_DONE::{cwd_expr}"),
            ShellKind::Bash => format!("; echo \"::ARTHER_DONE::{cwd_expr}\""),
        }
    }
}

pub(crate) fn which(program: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for ext in ["", ".exe"] {
            let candidate = dir.join(format!("{program}{ext}"));
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().to_string());
            }
        }
    }
    None
}
