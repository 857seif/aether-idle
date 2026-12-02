use std::path::PathBuf;

use egui::{Align2, Pos2, Rect, ScrollArea, Sense, Ui, Vec2};
use egui::scroll_area::ScrollBarVisibility;

use crate::highlight::Language;
use crate::theme::{self, ca, mix, Theme};
use crate::widgets::{self, Icon};

#[derive(Clone)]
pub struct GitEntry {
    pub path: PathBuf,
    pub status: char,
    pub staged: bool,
}

pub struct ScmPanel {
    pub branch: Option<String>,
    pub entries: Vec<GitEntry>,
    pub root: Option<PathBuf>,
    pub refreshed_at: Option<std::time::Instant>,
}

impl Default for ScmPanel {
    fn default() -> Self {
        Self {
            branch: None,
            entries: Vec::new(),
            root: None,
            refreshed_at: None,
        }
    }
}

impl ScmPanel {
    pub fn set_root(&mut self, root: Option<PathBuf>) {
        self.root = root;
        self.entries.clear();
        self.branch = None;
    }

    pub fn refresh(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let branch = std::process::Command::new("git")
            .args(["-C", &root.to_string_lossy(), "rev-parse", "--abbrev-ref", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .filter(|s| !s.is_empty());
        self.branch = branch;

        let status = std::process::Command::new("git")
            .args(["-C", &root.to_string_lossy(), "status", "--porcelain"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();

        let mut entries = Vec::new();
        for line in status.lines() {
            if line.len() < 4 {
                continue;
            }
            let mut chars = line.chars();
            let index = chars.next().unwrap_or(' ');
            let work = chars.next().unwrap_or(' ');
            let path = line[3..].trim().to_owned();
            if path.is_empty() {
                continue;
            }
            let status = if index == '?' && work == '?' {
                '?'
            } else if index == ' ' {
                work
            } else {
                index
            };
            entries.push(GitEntry {
                path: root.join(path),
                status,
                staged: index != ' ' && index != '?',
            });
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        self.entries = entries;
        self.refreshed_at = Some(std::time::Instant::now());
    }

    pub fn draw(&mut self, ui: &mut Ui, theme: &Theme, rect: Rect) -> Option<PathBuf> {
        let mut open = None;
        let painter = ui.painter().clone();

        let card = Rect::from_min_size(
            Pos2::new(rect.left() + 12.0, rect.top() + 10.0),
            Vec2::new(rect.width() - 24.0, 56.0),
        );
        crate::fx::glass(&painter, card, 10.0, theme, 0.9);
        let icon_rect = Rect::from_center_size(
            Pos2::new(card.left() + 24.0, card.center().y),
            Vec2::splat(18.0),
        );
        widgets::icon(&painter, icon_rect, Icon::Branch, theme.accent);
        painter.text(
            Pos2::new(card.left() + 44.0, card.top() + 16.0),
            Align2::LEFT_TOP,
            self.branch.clone().unwrap_or_else(|| "No repository".into()),
            theme.semibold(13.0),
            theme.text,
        );
        let counts = format!(
            "{} changed · {} staged",
            self.entries.len(),
            self.entries.iter().filter(|e| e.staged).count()
        );
        painter.text(
            Pos2::new(card.left() + 44.0, card.top() + 35.0),
            Align2::LEFT_TOP,
            counts,
            theme.ui(10.5),
            theme.text_muted,
        );

        ScrollArea::vertical()
            .id_salt("arther-scm")
            .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
            .show(ui, |ui| {
                let mut y = 0.0;
                for entry in &self.entries {
                    if y > 4000.0 {
                        break;
                    }
                    let row = Rect::from_min_size(
                        Pos2::new(4.0, y),
                        Vec2::new(rect.width() - 24.0, 26.0),
                    );
                    let (r, resp) = ui.allocate_exact_size(row.size(), Sense::click());
                    let r = Rect::from_min_size(row.left_top(), r.size());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 6.0, ca(theme::c(0xFFFFFF), 10));
                    }
                    let status_color = match entry.status {
                        'M' => theme.solar,
                        'A' => theme.success,
                        'D' => theme.error,
                        '?' => theme.text_muted,
                        'R' => theme.iris,
                        _ => theme.text_dim,
                    };
                    let badge = Rect::from_center_size(
                        Pos2::new(r.left() + 12.0, r.center().y),
                        Vec2::splat(15.0),
                    );
                    ui.painter().rect_filled(badge, 5.0, ca(status_color, 36));
                    ui.painter().text(
                        badge.center(),
                        Align2::CENTER_CENTER,
                        entry.status.to_string(),
                        theme.medium(10.0),
                        status_color,
                    );
                    let name = entry
                        .path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file");
                    let lang = Language::from_path(&entry.path);
                    widgets::file_glyph(
                        ui.painter(),
                        Rect::from_center_size(Pos2::new(r.left() + 32.0, r.center().y), Vec2::splat(15.0)),
                        lang,
                        false,
                    );
                    ui.painter().text(
                        Pos2::new(r.left() + 46.0, r.center().y + 0.5),
                        Align2::LEFT_CENTER,
                        name,
                        theme.medium(11.0),
                        theme.text_dim,
                    );
                    let full = entry.path.display().to_string();
                    let short = if full.len() > 46 {
                        format!("…{}", &full[full.len() - 42..])
                    } else {
                        full
                    };
                    ui.painter().text(
                        Pos2::new(r.right(), r.center().y + 0.5),
                        Align2::RIGHT_CENTER,
                        short,
                        theme.mono(9.5),
                        theme.text_faint,
                    );
                    if resp.clicked() {
                        open = Some(entry.path.clone());
                    }
                    y += 28.0;
                }
                if self.entries.is_empty() {
                    let message = if self.branch.is_some() {
                        "Working tree is clean"
                    } else {
                        "Open a folder to see changes"
                    };
                    ui.painter().text(
                        Pos2::new(rect.width() * 0.5, 24.0),
                        Align2::CENTER_TOP,
                        message,
                        theme.ui(11.0),
                        mix(theme.text_faint, theme.text_muted, 0.5),
                    );
                }
            });

        open
    }
}
