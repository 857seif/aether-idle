use std::path::PathBuf;

use egui::{
    Align2, Color32, Context, Id, Key, Pos2, Rect, Sense,
    Stroke, Ui, Vec2,
};
use egui::text::{LayoutJob, TextFormat, TextWrapping};

use crate::fx::{self, ease_out_quint};
use crate::theme::{self, ca, mix, white, Accent, Theme};
use crate::widgets::{self, Icon};

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub enum Action {
    OpenFile(PathBuf),
    GotoLine(usize),
    CloseTab(usize),
    CloseAllTabs,
    NewFile,
    OpenFolder,
    Save,
    SaveAll,
    ToggleSidebar,
    Toolchains,

    InstallToolchain(usize),
    ToggleTerminal,
    ToggleSettings,
    ToggleMinimap,
    ToggleParticles,
    ToggleAnimations,
    SetAccent(Accent),

    RevealCurrent,
    FocusEditor,
    NextTab,
    PrevTab,
    IncreaseFont,
    DecreaseFont,
    RefreshTree,
    RestartTerminal,
    ClearTerminal,
    ReloadFile,
    CommandMode,
    FileMode,
    CopyWorkspacePath,
    CopyFilePath,
    CopyRelativePath,
    CopySelection,
    CopyCurrentLine,
    InsertFilePath,
    ToggleAi,
    ToggleOutline,
    JumpToMatchingBracket,
    SelectCurrentLine,
    FoldBlock,
    UnfoldBlock,
    JoinLines,
    SortLines(bool),
    ReverseLines,
    UniqueLines,
    RemoveBlankLines,
    TrimTrailing,
    ChangeCase(crate::doc::CaseMode),
    FindInFile,
    ReplaceInFile,
    None,
}

pub struct PaletteEntry {
    pub title: String,
    pub category: String,
    pub hint: String,
    pub keywords: String,
    pub action: Action,
    pub icon: Icon,
    pub keycap: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PaletteMode {
    Commands,
    Files,
    GotoLine,
    Symbols,
}

pub struct Palette {
    pub open: bool,
    pub mode: PaletteMode,
    pub query: String,
    pub cursor: usize,
    pub selected: usize,
    pub open_time: f64,
    pub last_results: Vec<usize>,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            open: false,
            mode: PaletteMode::Commands,
            query: String::new(),
            cursor: 0,
            selected: 0,
            open_time: 0.0,
            last_results: Vec::new(),
        }
    }
}

pub fn fuzzy(query: &str, text: &str) -> Option<(i32, Vec<usize>)> {
    let query: Vec<char> = query.to_lowercase().chars().collect();
    let text_chars: Vec<char> = text.to_lowercase().chars().collect();
    if query.is_empty() {
        return Some((0, Vec::new()));
    }
    let mut score = 0i32;
    let mut matched = Vec::new();
    let mut ti = 0usize;
    let mut previous: Option<usize> = None;
    for qc in &query {
        let mut found = None;
        while ti < text_chars.len() {
            if &text_chars[ti] == qc {
                found = Some(ti);
                ti += 1;
                break;
            }
            ti += 1;
        }
        let idx = found?;
        score += 10;
        if idx == 0 || !text_chars[idx - 1].is_alphanumeric() {
            score += 12;
        }
        if let Some(prev) = previous {
            if idx == prev + 1 {
                score += 9;
            } else {
                score -= ((idx - prev - 1) as i32).min(12);
            }
        }
        previous = Some(idx);
        matched.push(idx);
    }
    Some((score, matched))
}

fn rank_entries(query: &str, entries: &[PaletteEntry]) -> Vec<(usize, i32, Vec<usize>)> {
    let mut scored: Vec<(usize, i32, Vec<usize>)> = Vec::new();
    if query.trim().is_empty() {
        for (i, _) in entries.iter().enumerate() {
            scored.push((i, 0, Vec::new()));
        }
        return scored;
    }
    for (i, entry) in entries.iter().enumerate() {
        let haystack = format!("{} {} {}", entry.title, entry.keywords, entry.category);
        if let Some((score, matched)) = fuzzy(query, &haystack) {
            let boost = if entry.title.to_lowercase().starts_with(&query.to_lowercase()) {
                40
            } else {
                0
            };
            scored.push((i, score + boost, matched));
        }
    }
    scored.sort_by(|a, b| b.1.cmp(&a.1));
    scored
}

pub struct PaletteResult {
    pub action: Option<Action>,
    pub closed: bool,
}

impl Palette {
    pub fn open(&mut self, mode: PaletteMode, ctx: &Context) {
        self.open = true;
        self.mode = mode;
        self.query.clear();
        self.cursor = 0;
        self.selected = 0;
        self.open_time = ctx.input(|i| i.time);
        self.last_results.clear();
        ctx.request_repaint();
    }

    pub fn close(&mut self, ctx: &Context) {
        self.open = false;
        ctx.request_repaint();
    }

    pub fn draw(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        screen: Rect,
        entries: &[PaletteEntry],
        now: f64,
        _dt: f32,
    ) -> PaletteResult {
        let mut result = PaletteResult {
            action: None,
            closed: false,
        };
        if !self.open {
            return result;
        }
        let ctx = ui.ctx().clone();
        let t = ctx.animate_value_with_time(Id::new("palette-open"), 1.0, 0.18);
        let alpha = ease_out_quint(t as f32);
        let scale = 0.965 + 0.035 * alpha;

        let scrim_id = Id::new("arther-palette-scrim");
        let scrim_response = ui.interact(screen, scrim_id, Sense::click());
        fx::scrim(ui.painter(), screen, (150.0 * alpha) as u8, screen.center());

        let card_w = (screen.width() * 0.42).clamp(520.0, 760.0);
        let card_h = (screen.height() * 0.58).min(520.0);
        let card = Rect::from_center_size(screen.center(), Vec2::new(card_w, card_h));
        let card = card.translate(Vec2::new(0.0, (1.0 - alpha) * 14.0));
        let scaled = Rect::from_center_size(card.center(), card.size() * scale);

        let mut painter = ui.painter().clone();
        painter.set_opacity(alpha);
        fx::shadow(&painter, scaled, 18.0, 0.75 * alpha);
        fx::glass(&painter, scaled, 16.0, theme, 1.0);

        painter.rect_stroke(
            scaled,
            16.0,
            Stroke::new(1.0, ca(theme.accent, (70.0 * alpha) as u8)),
            egui::StrokeKind::Inside,
        );
        fx::glow_rect(&painter, scaled, 16.0, theme.accent, 14.0, 0.5 * alpha);

        let header = Rect::from_min_size(
            Pos2::new(scaled.left() + 18.0, scaled.top() + 16.0),
            Vec2::new(scaled.width() - 36.0, 40.0),
        );
        let mode_label = match self.mode {
            PaletteMode::Commands => "Command",
            PaletteMode::Files => "File",
            PaletteMode::GotoLine => "Go to Line",
            PaletteMode::Symbols => "Go to Symbol",
        };
        let chip = Rect::from_min_size(header.left_top(), Vec2::new(58.0, 18.0));
        painter.rect_filled(chip, 5.0, ca(theme.accent, 26));
        painter.text(
            chip.center(),
            Align2::CENTER_CENTER,
            mode_label,
            theme.medium(9.5),
            theme.accent,
        );
        let icon_rect = Rect::from_center_size(
            Pos2::new(header.left() + 72.0, header.center().y),
            Vec2::splat(18.0),
        );
        let icon = match self.mode {
            PaletteMode::Commands => Icon::Command,
            PaletteMode::Files => Icon::Files,
            PaletteMode::GotoLine => Icon::ArrowRight,
            PaletteMode::Symbols => Icon::Sparkle,
        };
        widgets::icon(&painter, icon_rect, icon, theme.text_dim);

        let text_pos = Pos2::new(header.left() + 98.0, header.top() + 6.0);
        let font = theme.medium(16.0);
        let text = if self.query.is_empty() {
            match self.mode {
                PaletteMode::Commands => "Type a command…",
                PaletteMode::Files => "Search files by name…",
                PaletteMode::GotoLine => "Enter a line number…",
                PaletteMode::Symbols => "Jump to a symbol…",
            }
            .to_owned()
        } else {
            self.query.clone()
        };
        let color = if self.query.is_empty() {
            theme.text_faint
        } else {
            theme.text
        };
        let galley = painter.layout_no_wrap(text.clone(), font.clone(), color);
        painter.galley(text_pos, galley.clone(), color);
        if self.query.is_empty() {

            let blink = 0.5 + 0.5 * ((now * 2.2).sin());
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(text_pos.x, text_pos.y + 4.0),
                    Vec2::new(2.0, galley.size().y - 6.0),
                ),
                1.0,
                ca(theme.accent, (120.0 + 120.0 * blink) as u8),
            );
        } else {

            let prefix: String = self.query.chars().take(self.cursor).collect();
            let prefix_w = painter
                .layout_no_wrap(prefix, font.clone(), color)
                .size()
                .x;
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(text_pos.x + prefix_w, text_pos.y + 4.0),
                    Vec2::new(2.0, galley.size().y - 6.0),
                ),
                1.0,
                theme.accent,
            );
        }

        let esc = Rect::from_min_size(
            Pos2::new(header.right() - 44.0, header.center().y - 9.0),
            Vec2::new(34.0, 18.0),
        );
        widgets::keycap(&painter, esc, "esc", theme, false);

        let events = ctx.input(|i| i.events.clone());
        let mut execute = false;
        let mut move_selection: i32 = 0;
        for event in &events {
            match event {
                egui::Event::Text(t) => {
                    for ch in t.chars() {
                        if ch == '\n' {
                            continue;
                        }
                        self.query.insert(self.cursor, ch);
                        self.cursor += 1;
                    }
                    self.selected = 0;
                }
                egui::Event::Paste(t) => {
                    let cleaned: String = t.chars().filter(|c| *c != '\n' && *c != '\r').collect();
                    for ch in cleaned.chars() {
                        self.query.insert(self.cursor, ch);
                        self.cursor += 1;
                    }
                    self.selected = 0;
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => match key {
                    Key::Escape => {
                        self.close(&ctx);
                        result.closed = true;
                        return result;
                    }
                    Key::Enter => execute = true,
                    Key::ArrowDown => move_selection = 1,
                    Key::ArrowUp => move_selection = -1,
                    Key::Tab => move_selection = if modifiers.shift { -1 } else { 1 },
                    Key::Backspace => {
                        if self.cursor > 0 {
                            let prev = self.query.chars().take(self.cursor - 1).count();
                            let _ = prev;
                            let byte = self.query.char_indices().nth(self.cursor - 1).map(|(i, _)| i);
                            if let Some(byte) = byte {
                                self.query.remove(byte);
                                self.cursor -= 1;
                            }
                        }
                        self.selected = 0;
                    }
                    Key::Delete => {
                        if self.cursor < self.query.chars().count() {
                            let byte = self.query.char_indices().nth(self.cursor).map(|(i, _)| i);
                            if let Some(byte) = byte {
                                self.query.remove(byte);
                            }
                        }
                    }
                    Key::ArrowLeft => {
                        self.cursor = self.cursor.saturating_sub(1);
                    }
                    Key::ArrowRight => {
                        self.cursor = (self.cursor + 1).min(self.query.chars().count());
                    }
                    Key::Home => self.cursor = 0,
                    Key::End => self.cursor = self.query.chars().count(),
                    _ => {
                        if modifiers.command {
                            match key {
                                Key::A => self.cursor = self.query.chars().count(),
                                Key::V => {}
                                Key::X | Key::C => {}
                                _ => {}
                            }
                        }
                    }
                },
                _ => {}
            }
        }

        let ranked = rank_entries(&self.query, entries);
        if move_selection != 0 && !ranked.is_empty() {
            let len = ranked.len() as i32;
            self.selected = (self.selected as i32 + move_selection).rem_euclid(len) as usize;
        }
        self.selected = self.selected.min(ranked.len().saturating_sub(1));

        let list_top = scaled.top() + 74.0;
        let list_bottom = scaled.bottom() - 40.0;
        let row_h = 46.0;
        let max_rows = ((list_bottom - list_top) / row_h).floor().max(1.0) as usize;
        let start = if self.selected >= max_rows {
            self.selected + 1 - max_rows
        } else {
            0
        };
        let visible = ranked.len().min(start + max_rows);

        for (row_i, (entry_idx, _score, matched)) in ranked.iter().enumerate().skip(start).take(visible - start) {
            let entry = &entries[*entry_idx];
            let y = list_top + row_i as f32 * row_h;
            let row = Rect::from_min_size(
                Pos2::new(scaled.left() + 12.0, y),
                Vec2::new(scaled.width() - 24.0, row_h - 6.0),
            );
            let selected = row_i == self.selected;
            let response = ui.interact(row, Id::new("palette-row").with(*entry_idx), Sense::click());
            let hover_t = if selected {
                1.0
            } else {
                ctx.animate_bool_with_time(response.id.with("h"), response.hovered(), 0.12) as i32 as f32
            };
            if selected || hover_t > 0.01 {
                painter.rect_filled(
                    row,
                    9.0,
                    if selected {
                        ca(theme.accent, 34)
                    } else {
                        ca(theme::c(0xFFFFFF), (10.0 * hover_t) as u8)
                    },
                );
                if selected {
                    painter.rect_filled(
                        Rect::from_min_size(
                            Pos2::new(row.left() + 1.0, row.center().y - 7.0),
                            Vec2::new(2.0, 14.0),
                        ),
                        1.0,
                        theme.accent,
                    );
                }
            }
            if response.clicked() {
                self.selected = row_i;
                execute = true;
            }
            if response.double_clicked() {
                execute = true;
            }

            let chip = Rect::from_min_size(
                Pos2::new(row.left() + 12.0, row.center().y - 11.0),
                Vec2::new(24.0, 22.0),
            );
            painter.rect_filled(chip, 7.0, ca(theme.accent, if selected { 44 } else { 24 }));
            painter.rect_stroke(
                chip,
                7.0,
                Stroke::new(1.0, ca(theme.accent, if selected { 90 } else { 36 })),
                egui::StrokeKind::Inside,
            );
            widgets::icon(
                &painter,
                chip,
                entry.icon,
                if selected {
                    mix(theme.accent, white(255), 0.3)
                } else {
                    theme.text_dim
                },
            );

            let title_pos = Pos2::new(row.left() + 48.0, row.center().y - 8.0);
            let mut job = LayoutJob::default();
            job.wrap = TextWrapping::no_max_width();
            let chars: Vec<char> = entry.title.chars().collect();
            let mut plain = String::new();
            let mut hit = String::new();
            for (i, ch) in chars.iter().enumerate() {
                if matched.contains(&i) {
                    if !plain.is_empty() {
                        job.append(&plain, 0.0, TextFormat {
                            font_id: theme.medium(13.0),
                            color: if selected { theme.text } else { theme.text_dim },
                            ..Default::default()
                        });
                        plain.clear();
                    }
                    hit.push(*ch);
                } else {
                    if !hit.is_empty() {
                        job.append(&hit, 0.0, TextFormat {
                            font_id: theme.medium(13.0),
                            color: mix(theme.accent, white(255), 0.2),
                            ..Default::default()
                        });
                        hit.clear();
                    }
                    plain.push(*ch);
                }
            }
            if !plain.is_empty() {
                job.append(&plain, 0.0, TextFormat {
                    font_id: theme.medium(13.0),
                    color: if selected { theme.text } else { theme.text_dim },
                    ..Default::default()
                });
            }
            if !hit.is_empty() {
                job.append(&hit, 0.0, TextFormat {
                    font_id: theme.medium(13.0),
                    color: mix(theme.accent, white(255), 0.2),
                    ..Default::default()
                });
            }
            let title_galley = ui.fonts(|f| f.layout_job(job));
            painter.galley(title_pos, title_galley, theme.text);

            let meta = format!("{} · {}", entry.category, entry.hint);
            let meta_size = painter.layout_no_wrap(meta.clone(), theme.ui(10.0), Color32::WHITE).size();
            painter.text(
                Pos2::new(row.right() - meta_size.x - (if entry.keycap.is_some() { 46.0 } else { 0.0 }), row.center().y + 6.0),
                Align2::RIGHT_TOP,
                meta,
                theme.ui(10.0),
                theme.text_faint,
            );
            if let Some(key) = entry.keycap {
                let cap = Rect::from_min_size(
                    Pos2::new(row.right() - 40.0, row.center().y - 9.0),
                    Vec2::new(32.0, 18.0),
                );
                widgets::keycap(&painter, cap, key, theme, selected);
            }
        }

        if ranked.is_empty() {
            painter.text(
                Pos2::new(scaled.center().x, scaled.center().y + 30.0),
                Align2::CENTER_CENTER,
                "No matches",
                theme.medium(13.0),
                theme.text_faint,
            );
        }

        let footer_y = scaled.bottom() - 34.0;
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(scaled.left() + 18.0, footer_y - 8.0),
                Vec2::new(scaled.width() - 36.0, 1.0),
            ),
            0.0,
            ca(white(255), 14),
        );
        let hints: [(&str, &str); 3] = [("↑↓", "navigate"), ("↵", "select"), ("esc", "close")];
        let mut hx = scaled.left() + 22.0;
        for (key, label) in hints {
            let cap = Rect::from_min_size(Pos2::new(hx, footer_y), Vec2::new(26.0, 16.0));
            widgets::keycap(&painter, cap, key, theme, false);
            let label_size = painter.layout_no_wrap(label.to_owned(), theme.ui(10.0), Color32::WHITE).size();
            painter.text(
                Pos2::new(cap.right() + 6.0, footer_y + 8.0),
                Align2::LEFT_CENTER,
                label,
                theme.ui(10.0),
                theme.text_muted,
            );
            hx += 26.0 + 6.0 + label_size.x + 22.0;
        }
        let count = format!("{} results", ranked.len());
        let count_size = painter.layout_no_wrap(count.clone(), theme.ui(10.0), Color32::WHITE).size();
        painter.text(
            Pos2::new(scaled.right() - 22.0 - count_size.x, footer_y + 8.0),
            Align2::LEFT_CENTER,
            count,
            theme.ui(10.0),
            theme.text_muted,
        );

        if scrim_response.clicked() {
            self.close(&ctx);
            result.closed = true;
            return result;
        }

        if execute {
            let action = ranked
                .get(self.selected)
                .and_then(|(entry_idx, _, _)| entries.get(*entry_idx))
                .map(|entry| match &entry.action {
                    Action::CommandMode => Action::CommandMode,
                    other => other.clone(),
                });
            if let Some(action) = action {
                if self.mode == PaletteMode::GotoLine {
                    if let Ok(line) = self.query.trim().parse::<usize>() {
                        result.action = Some(Action::GotoLine(line.saturating_sub(1)));
                    }
                } else {
                    result.action = Some(action);
                }
                self.close(&ctx);
                result.closed = true;
            } else if self.mode == PaletteMode::GotoLine {
                if let Ok(line) = self.query.trim().parse::<usize>() {
                    result.action = Some(Action::GotoLine(line.saturating_sub(1)));
                }
                self.close(&ctx);
                result.closed = true;
            }
        }

        let _ = scrim_id;
        result
    }
}
