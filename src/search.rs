use std::path::PathBuf;
use std::time::Instant;

use egui::{Color32, Pos2, Rect, ScrollArea, Sense, TextEdit, Ui, Vec2};
use egui::scroll_area::ScrollBarVisibility;
use egui::text::{LayoutJob, TextFormat};

use crate::explorer::ignored_dirs;
use crate::highlight::Language;
use crate::theme::{self, ca, mix, Theme};
use crate::widgets::{self, Icon};

pub struct SearchResult {
    pub path: PathBuf,
    pub line: usize,
    pub col: usize,
    pub preview: String,
}

pub struct SearchPanel {
    pub query: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub results: Vec<SearchResult>,
    pub files_scanned: usize,
    pub truncated: bool,
    pub running: bool,
    pub last_run: Option<Instant>,
    pub root: Option<PathBuf>,
}

impl Default for SearchPanel {
    fn default() -> Self {
        Self {
            query: String::new(),
            case_sensitive: false,
            whole_word: false,
            results: Vec::new(),
            files_scanned: 0,
            truncated: false,
            running: false,
            last_run: None,
            root: None,
        }
    }
}

impl SearchPanel {
    pub fn set_root(&mut self, root: Option<PathBuf>) {
        self.root = root;
        self.results.clear();
    }

    pub fn run(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let query = self.query.trim().to_owned();
        if query.is_empty() {
            self.results.clear();
            self.files_scanned = 0;
            return;
        }
        let needle = if self.case_sensitive {
            query.clone()
        } else {
            query.to_lowercase()
        };
        let ignored = ignored_dirs();
        let mut results = Vec::new();
        let mut files = 0usize;
        let mut truncated = false;
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            if files > 6000 {
                truncated = true;
                break;
            }
            let Ok(read) = std::fs::read_dir(&dir) else {
                continue;
            };
            let mut entries: Vec<PathBuf> = read
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    !ignored.contains(&name.to_owned())
                })
                .collect();
            entries.sort();
            for path in entries {
                if path.is_dir() {
                    stack.push(path);
                } else {
                    files += 1;
                    if files > 6000 {
                        truncated = true;
                        break;
                    }
                    if let Ok(bytes) = std::fs::read(&path) {
                        if bytes.len() > 4 * 1024 * 1024 {
                            continue;
                        }
                        if bytes.iter().take(8192).any(|b| *b == 0) {
                            continue;
                        }
                        let text = String::from_utf8_lossy(&bytes);
                        let mut line_no = 0usize;
                        for line in text.lines() {
                            line_no += 1;
                            let hay = if self.case_sensitive {
                                line.to_owned()
                            } else {
                                line.to_lowercase()
                            };
                            let mut from = 0usize;
                            while let Some(pos) = hay[from..].find(&needle) {
                                let col = from + pos;
                                let end = col + needle.len();
                                let word_ok = !self.whole_word
                                    || (col == 0
                                        || !is_word_byte(hay.as_bytes(), col - 1))
                                        && (end >= hay.len()
                                            || !is_word_byte(hay.as_bytes(), end));
                                if word_ok && results.len() < 400 {
                                    let preview = line.trim().chars().take(180).collect();
                                    results.push(SearchResult {
                                        path: path.clone(),
                                        line: line_no,
                                        col: line[..col.min(line.len())].chars().count(),
                                        preview,
                                    });
                                }
                                from = end.max(from + 1);
                                if results.len() >= 400 {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.results = results;
        self.files_scanned = files;
        self.truncated = truncated;
        self.running = false;
        self.last_run = Some(Instant::now());
    }

    pub fn draw(&mut self, ui: &mut Ui, theme: &Theme, rect: Rect) -> Option<PathBuf> {
        let mut open = None;
        let painter = ui.painter().clone();

        let field = Rect::from_min_size(
            Pos2::new(rect.left() + 12.0, rect.top() + 10.0),
            Vec2::new(rect.width() - 24.0, 30.0),
        );
        ui.painter()
            .rect_filled(field, 8.0, ca(theme::c(0xFFFFFF), 8));
        ui.painter().rect_stroke(
            field,
            8.0,
            egui::Stroke::new(1.0, theme.hairline),
            egui::StrokeKind::Inside,
        );
        let icon_rect = Rect::from_center_size(
            Pos2::new(field.left() + 14.0, field.center().y),
            Vec2::splat(14.0),
        );
        widgets::icon(&painter, icon_rect, Icon::Search, theme.text_muted);
        let edit = TextEdit::singleline(&mut self.query)
            .font(theme.medium(12.0))
            .margin(Vec2::ZERO)
            .desired_width(field.width() - 60.0)
            .hint_text("Search workspace");
        let id = ui.make_persistent_id("arther-search-input");
        let response = ui.put(
            Rect::from_min_size(
                Pos2::new(field.left() + 34.0, field.top()),
                Vec2::new(field.width() - 60.0, field.height()),
            ),
            edit.id(id),
        );
        if response.changed() {
            self.running = true;
        }
        if self.running && self.last_run.map(|t| t.elapsed().as_millis() > 260).unwrap_or(true)
        {
            self.run();
        }
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.run();
        }

        let mut options_rect = Rect::from_min_size(
            Pos2::new(rect.left() + 12.0, rect.top() + 48.0),
            Vec2::new(rect.width() - 24.0, 26.0),
        );
        let toggles: [(&str, &mut bool); 2] = [
            ("Aa", &mut self.case_sensitive),
            ("ab|", &mut self.whole_word),
        ];
        for (label, slot) in toggles {
            let width = painter.layout_no_wrap(label.to_owned(), theme.medium(10.5), Color32::WHITE).size().x + 18.0;
            let (r, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click());
            let r = Rect::from_min_size(options_rect.left_top(), r.size());
            options_rect.min.x += width + 6.0;
            let hover = resp.hovered();
            painter.rect_filled(
                r,
                6.0,
                if *slot {
                    ca(theme.accent, 40)
                } else {
                    ca(theme::c(0xFFFFFF), if hover { 14u8 } else { 6u8 })
                },
            );
            painter.rect_stroke(
                r,
                6.0,
                egui::Stroke::new(
                    1.0,
                    if *slot {
                        ca(theme.accent, 110)
                    } else {
                        theme.hairline
                    },
                ),
                egui::StrokeKind::Inside,
            );
            painter.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                label,
                theme.medium(10.0),
                if *slot {
                    theme.accent
                } else {
                    theme.text_muted
                },
            );
            if resp.clicked() {
                *slot = !*slot;
                self.running = true;
            }
        }

        let list_top = rect.top() + 84.0;
        let status = format!(
            "{} results · {} files{}",
            self.results.len(),
            self.files_scanned,
            if self.truncated { " · truncated" } else { "" }
        );
        painter.text(
            Pos2::new(rect.left() + 14.0, list_top - 12.0),
            egui::Align2::LEFT_BOTTOM,
            status,
            theme.ui(10.5),
            theme.text_faint,
        );

        let mut last_file: Option<PathBuf> = None;
        ScrollArea::vertical()
            .id_salt("arther-search-results")
            .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
            .show(ui, |ui| {
                let mut y = 0.0;
                let row_h = 30.0;
                let mut index = 0usize;
                while index < self.results.len() && y < 4000.0 {
                    let result = &self.results[index];
                    if last_file.as_deref() != Some(result.path.as_path()) {
                        let name = result
                            .path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("file");
                        let lang = Language::from_path(&result.path);
                        let glyph = Rect::from_min_size(
                            Pos2::new(8.0, y + 7.0),
                            Vec2::splat(14.0),
                        );
                        widgets::file_glyph(ui.painter(), glyph, lang, false);
                        ui.painter().text(
                            Pos2::new(28.0, y + 7.0),
                            egui::Align2::LEFT_TOP,
                            name,
                            theme.medium(11.0),
                            theme.text_dim,
                        );
                        last_file = Some(result.path.clone());
                        y += 22.0;
                    }
                    let row_rect = Rect::from_min_size(Pos2::new(20.0, y), Vec2::new(rect.width() - 40.0, row_h - 4.0));
                    let (r, resp) = ui.allocate_exact_size(row_rect.size(), Sense::click());
                    let r = Rect::from_min_size(row_rect.left_top(), r.size());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 5.0, ca(theme::c(0xFFFFFF), 10));
                    }
                    let preview = preview_job(&result.preview, &self.query, self.case_sensitive, theme);
                    let galley = ui.fonts(|f: &egui::text::Fonts| f.layout_job(preview));
                    ui.painter().galley(
                        Pos2::new(r.left(), r.top() + (r.height() - galley.size().y) * 0.5),
                        galley,
                        theme.text_dim,
                    );
                    let line_label = format!("{}:{}", result.line, result.col + 1);
                    let label_size = ui.painter().layout_no_wrap(
                        line_label.clone(),
                        theme.mono(9.5),
                        theme.text_faint,
                    );
                    ui.painter().text(
                        Pos2::new(r.right() - label_size.size().x, r.center().y + 0.5),
                        egui::Align2::RIGHT_CENTER,
                        line_label,
                        theme.mono(9.5),
                        theme.text_faint,
                    );
                    if resp.clicked() {
                        open = Some(result.path.clone());
                    }
                    y += row_h;
                    index += 1;
                }
            });

        open
    }
}

fn is_word_byte(bytes: &[u8], idx: usize) -> bool {
    bytes
        .get(idx)
        .map(|b| b.is_ascii_alphanumeric() || *b == b'_')
        .unwrap_or(false)
}

fn preview_job(preview: &str, query: &str, case_sensitive: bool, theme: &Theme) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap = egui::text::TextWrapping::no_max_width();
    let plain = TextFormat {
        font_id: theme.mono(11.0),
        color: theme.text_dim,
        ..Default::default()
    };
    let hit = TextFormat {
        font_id: theme.mono_med(11.0),
        color: mix(theme.accent, theme::c(0xFFFFFF), 0.25),
        ..Default::default()
    };
    let hay = if case_sensitive {
        preview.to_owned()
    } else {
        preview.to_lowercase()
    };
    let needle = if case_sensitive {
        query.to_owned()
    } else {
        query.to_lowercase()
    };
    if needle.is_empty() {
        job.append(preview, 0.0, plain);
        return job;
    }
    let mut offset = 0usize;
    let mut rest = hay.as_str();
    while let Some(pos) = rest.find(&needle) {
        let plain_text = &preview[offset..offset + pos];
        if !plain_text.is_empty() {
            job.append(plain_text, 0.0, plain.clone());
        }
        let matched = &preview[offset + pos..offset + pos + needle.len()];
        job.append(matched, 0.0, hit.clone());
        offset += pos + needle.len();
        rest = &hay[offset..];
    }
    if offset < preview.len() {
        job.append(&preview[offset..], 0.0, plain);
    }
    job
}
