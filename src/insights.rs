use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use egui::{Align2, Color32, Layout, Rect, RichText, ScrollArea, Sense, Ui, Vec2};

use crate::theme::Theme;

#[derive(Clone, Default)]
pub struct ProjectInsights {
    root: Option<PathBuf>,
    pub files: usize,
    pub lines: usize,
    pub bytes: u64,
    pub languages: Vec<(String, usize)>,
    pub todos: Vec<(PathBuf, usize, String)>,
    pub dependencies: usize,
    pub scanned: bool,
    pub error: Option<String>,
}

impl ProjectInsights {
    pub fn refresh(&mut self, root: Option<&Path>) {
        self.root = root.map(Path::to_path_buf);
        self.files = 0;
        self.lines = 0;
        self.bytes = 0;
        self.languages.clear();
        self.todos.clear();
        self.dependencies = 0;
        self.error = None;
        self.scanned = true;

        let Some(root) = root else {
            self.error = Some("Open a workspace to analyze it.".to_owned());
            return;
        };
        if !root.is_dir() {
            self.error = Some("The workspace folder is not available.".to_owned());
            return;
        }

        let mut counts = BTreeMap::<String, usize>::new();
        let mut stack = vec![root.to_path_buf()];
        let mut visited = 0usize;
        while let Some(dir) = stack.pop() {
            if visited > 20_000 { break; }
            visited += 1;
            let entries = match std::fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(_) => continue,
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if path.is_dir() {
                    if matches!(name.as_str(), ".git" | "target" | "node_modules" | ".idea" | ".vscode" | "dist" | "build" | ".next" | "vendor" | "__pycache__" | ".venv" | "venv") {
                        continue;
                    }
                    stack.push(path);
                    continue;
                }
                if !path.is_file() { continue; }
                self.files += 1;
                if let Ok(meta) = entry.metadata() { self.bytes = self.bytes.saturating_add(meta.len()); }
                let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("");
                let lang = language_name(ext);
                if lang != "Other" { *counts.entry(lang.to_owned()).or_default() += 1; }
                if matches!(name.as_str(), "cargo.toml" | "package.json" | "pyproject.toml" | "requirements.txt" | "go.mod" | "pom.xml" | "build.gradle") {
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        self.dependencies += dependency_count(&name, &text);
                    }
                }
                if let Ok(text) = std::fs::read_to_string(&path) {
                    if self.todos.len() < 500 {
                        for (line_no, line) in text.lines().enumerate() {
                            let upper = line.to_ascii_uppercase();
                            if upper.contains("TODO") || upper.contains("FIXME") || upper.contains("HACK") {
                                self.todos.push((path.clone(), line_no + 1, line.trim().chars().take(180).collect()));
                                if self.todos.len() >= 500 { break; }
                            }
                        }
                    }
                    self.lines = self.lines.saturating_add(text.lines().count());
                }
            }
        }
        self.languages = counts.into_iter().collect();
        self.languages.sort_by(|a,b| b.1.cmp(&a.1));
    }

    pub fn draw(&mut self, ui: &mut Ui, theme: &Theme, root: Option<&Path>) -> Option<PathBuf> {
        if self.root.as_deref() != root || !self.scanned {
            self.refresh(root);
        }
        let mut open = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new("WORKSPACE INTELLIGENCE").strong().size(10.0).color(Color32::from_rgb(135, 160, 190)));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("↻ Refresh").clicked() { self.refresh(root); }
            });
        });
        ui.add_space(10.0);
        if let Some(error) = &self.error {
            ui.label(error);
            return None;
        }
        let metric_w = ((ui.available_width() - 8.0) / 2.0).max(56.0);
        ui.horizontal(|ui| {
            metric(ui, "FILES", self.files.to_string(), metric_w);
            metric(ui, "LINES", format_number(self.lines), metric_w);
        });
        ui.horizontal(|ui| {
            metric(ui, "SIZE", format_bytes(self.bytes), metric_w);
            metric(ui, "DEPENDENCIES", self.dependencies.to_string(), metric_w);
        });
        ui.add_space(12.0);
        ui.label(RichText::new("LANGUAGES").strong().size(11.0));
        ui.add_space(5.0);
        let total: usize = self.languages.iter().map(|v| v.1).sum::<usize>().max(1);
        for (name, count) in self.languages.iter().take(8) {
            let fraction = *count as f32 / total as f32;
            let row_w = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(row_w, 18.0),
                Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(RichText::new(name).size(11.0));
                    ui.label(RichText::new(count.to_string()).monospace().size(9.0).weak());
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}%", fraction * 100.0))
                                .monospace()
                                .size(10.0)
                                .color(Color32::from_rgb(160, 190, 210)),
                        );
                        let bar_w = (ui.available_width() - 6.0).max(16.0);
                        let (slot, _) = ui.allocate_exact_size(Vec2::new(bar_w, 18.0), Sense::hover());
                        let bar = Rect::from_center_size(slot.center(), Vec2::new(bar_w, 5.0));
                        ui.painter().rect_filled(bar, 2.5, Color32::from_rgb(38, 48, 62));
                        let fill = Rect::from_min_size(bar.min, Vec2::new((bar.width() * fraction).max(2.5), 5.0));
                        ui.painter().rect_filled(fill, 2.5, Color32::from_rgb(122, 220, 190));
                    });
                },
            );
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("TASK MARKERS").strong().size(11.0));
            ui.label(RichText::new(format!("{} found", self.todos.len())).weak().size(10.0));
        });
        ui.add_space(5.0);
        if self.todos.is_empty() {
            ui.label(RichText::new("No TODO / FIXME / HACK markers found.").weak().size(11.0));
        } else {
            ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for (path, line, content) in &self.todos {
                    let relative = root.and_then(|r| path.strip_prefix(r).ok()).unwrap_or(path);
                    let response = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 44.0),
                        Sense::click(),
                    ).1;
                    let hovered = response.hovered();
                    if hovered {
                        ui.painter().rect_filled(response.rect, 7.0, egui::Color32::from_rgba_unmultiplied(255,255,255,8));
                    }
                    ui.painter().rect_filled(
                        Rect::from_min_size(response.rect.left_top(), Vec2::new(2.0, response.rect.height() - 4.0)),
                        1.0,
                        if hovered { Color32::from_rgb(122, 220, 190) } else { Color32::from_rgb(88, 112, 145) },
                    );
                    ui.painter().text(
                        response.rect.left_top() + Vec2::new(10.0, 2.0),
                        Align2::LEFT_TOP,
                        relative.display().to_string(),
                        theme.mono(9.5),
                        Color32::from_rgb(125, 175, 220),
                    );
                    ui.painter().text(
                        response.rect.right_top() + Vec2::new(-8.0, 2.0),
                        Align2::RIGHT_TOP,
                        format!(":{line}"),
                        theme.mono(9.0),
                        Color32::from_rgb(110, 122, 142),
                    );
                    ui.painter().text(
                        response.rect.left_top() + Vec2::new(10.0, 18.0),
                        Align2::LEFT_TOP,
                        content,
                        theme.ui(10.0),
                        Color32::from_rgb(180, 193, 210),
                    );
                    if response.clicked() {
                        open = Some(path.clone());
                    }
                }
            });
        }
        open
    }
}

fn metric(ui: &mut Ui, label: &str, value: String, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 42.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 7.0, Color32::from_rgba_unmultiplied(255, 255, 255, 7));
    painter.text(
        rect.left_top() + Vec2::new(10.0, 6.0),
        Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(8.5),
        Color32::from_rgb(120, 132, 152),
    );
    painter.text(
        rect.left_bottom() + Vec2::new(10.0, -8.0),
        Align2::LEFT_BOTTOM,
        value,
        egui::FontId::monospace(15.0),
        Color32::from_rgb(230, 238, 248),
    );
}

fn language_name(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "rs" => "Rust", "c" | "h" => "C", "cc" | "cpp" | "cxx" | "hpp" => "C++",
        "cs" => "C#", "py" | "pyw" => "Python", "js" | "jsx" => "JavaScript",
        "ts" | "tsx" => "TypeScript", "go" => "Go", "java" => "Java",
        "kt" | "kts" => "Kotlin", "swift" => "Swift", "php" => "PHP",
        "html" | "htm" => "HTML", "css" | "scss" => "CSS", "json" => "JSON",
        "toml" => "TOML", "yaml" | "yml" => "YAML", "md" => "Markdown",
        "sh" | "bash" => "Shell", "bat" | "cmd" | "ps1" => "Windows Script",
        "lua" => "Lua", "asm" | "s" => "Assembly", _ => "Other",
    }
}

fn dependency_count(name: &str, text: &str) -> usize {
    match name {
        "cargo.toml" => text.lines().filter(|l| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with('#') && !t.starts_with('[') && t.contains('=')
        }).count(),
        "package.json" => {
            let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else { return 0; };
            value.get("dependencies").and_then(|d| d.as_object()).map(|o| o.len()).unwrap_or(0)
                + value.get("devDependencies").and_then(|d| d.as_object()).map(|o| o.len()).unwrap_or(0)
        }
        "requirements.txt" => text.lines().filter(|l| !l.trim().is_empty() && !l.trim().starts_with('#')).count(),
        "go.mod" => text.lines().filter(|l| l.trim().starts_with("require " ) || (l.starts_with('\t') && l.contains(' '))).count(),
        _ => 0,
    }
}

fn format_number(n: usize) -> String {
    if n >= 1_000_000 { format!("{:.1}M", n as f64 / 1_000_000.0) }
    else if n >= 1_000 { format!("{:.1}K", n as f64 / 1_000.0) }
    else { n.to_string() }
}

fn format_bytes(n: u64) -> String {
    if n >= 1_073_741_824 { format!("{:.1} GB", n as f64 / 1_073_741_824.0) }
    else if n >= 1_048_576 { format!("{:.1} MB", n as f64 / 1_048_576.0) }
    else if n >= 1024 { format!("{:.1} KB", n as f64 / 1024.0) }
    else { format!("{n} B") }
}
