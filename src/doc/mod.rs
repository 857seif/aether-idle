mod ops;
mod edit;
mod nav;
mod actions;
mod io;
pub use ops::CaseMode;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::highlight::{self, find_symbol, tokenize, Kind, Language, Token};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Cursor {
    pub line: usize,
    pub col: usize,
}

impl Cursor {
    pub const fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }
}

#[derive(Clone)]
struct Snapshot {
    lines: Vec<String>,
    cursor: Cursor,
    anchor: Option<Cursor>,
    at: f64,
    typing: bool,
}

#[derive(Clone, Debug)]
pub struct Symbol {
    pub name: String,
    pub kind: Kind,
    pub line: usize,
    pub col: usize,
}

pub struct Document {
    pub path: Option<PathBuf>,
    pub name: String,
    pub lang: Language,
    pub lines: Vec<String>,
    pub display: Vec<String>,
    pub tokens: Vec<Vec<Token>>,
    pub symbols: Vec<Symbol>,
    pub dirty: bool,
    pub version: u64,
    pub crlf: bool,
    pub cursor: Cursor,
    pub anchor: Option<Cursor>,
    pub scroll: egui::Vec2,
    pub scroll_target: egui::Vec2,
    pub id: u64,
    pub last_edit: f64,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    typing: bool,
    pub mtime: Option<SystemTime>,
    pub tab_size: usize,
    pub goal_col: Option<usize>,

    pub max_visual_width: f32,

    pub folded: Vec<(usize, usize)>,
}

fn next_doc_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub fn char_to_byte(s: &str, col: usize) -> usize {
    s.char_indices()
        .nth(col)
        .map(|(i, _)| i)
        .unwrap_or(s.len())
}

pub fn slice_chars(s: &str, start: usize, end: usize) -> &str {
    let a = char_to_byte(s, start);
    let b = char_to_byte(s, end.max(start));
    &s[a..b]
}

pub fn advance_cursor(from: Cursor, text: &str) -> Cursor {
    match text.rsplit_once('\n') {
        None => Cursor::new(from.line, from.col + text.chars().count()),
        Some((_, last)) => Cursor::new(from.line + text.matches('\n').count(), last.chars().count()),
    }
}

fn leading_ws(s: &str) -> &str {
    &s[..s.len() - s.trim_start().len()]
}

fn indent_width(line: &str, tab: usize) -> usize {
    line.chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .map(|c| if c == '\t' { tab } else { 1 })
        .sum()
}

fn visual_col(line: &str, col: usize, tab: usize) -> usize {
    let mut v = 0;
    for (i, ch) in line.chars().enumerate() {
        if i >= col {
            break;
        }
        v += if ch == '\t' { tab } else { 1 };
    }
    v
}

fn raw_col_from_visual(line: &str, visual: usize, tab: usize) -> usize {
    let mut v = 0;
    for (i, ch) in line.chars().enumerate() {
        let w = if ch == '\t' { tab } else { 1 };
        if v + w > visual {
            return i;
        }
        v += w;
    }
    line.chars().count()
}

impl Document {
    pub fn empty(tab_size: usize) -> Self {
        let mut doc = Self {
            path: None,
            name: "untitled".into(),
            lang: Language::Plain,
            lines: vec![String::new()],
            display: vec![String::new()],
            tokens: vec![Vec::new()],
            symbols: Vec::new(),
            dirty: false,
            version: 0,
            crlf: false,
            cursor: Cursor::default(),
            anchor: None,
            scroll: egui::Vec2::ZERO,
            scroll_target: egui::Vec2::ZERO,
            id: next_doc_id(),
            last_edit: 0.0,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: false,
            mtime: None,
            tab_size,
            goal_col: None,
            max_visual_width: 0.0,
            folded: Vec::new(),
        };
        doc.relex();
        doc
    }

    pub fn open(path: &Path, tab_size: usize) -> std::io::Result<Self> {
        let meta = std::fs::metadata(path).ok();
        let raw = std::fs::read(path)?;
        let truncated = raw.len() > 8 * 1024 * 1024;
        let slice = if truncated { &raw[..8 * 1024 * 1024] } else { &raw[..] };
        let crlf = slice.windows(2).any(|w| w == b"\r\n");
        let text = String::from_utf8_lossy(slice).replace('\r', "");
        let mut lines: Vec<String> = text.split('\n').map(|s| s.to_owned()).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        while lines.len() > 1 && lines.last().is_some_and(|s| s.is_empty()) {
            lines.pop();
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("untitled")
            .to_owned();
        let mut doc = Self {
            path: Some(path.to_path_buf()),
            name,
            lang: Language::from_path(path),
            lines,
            display: Vec::new(),
            tokens: Vec::new(),
            symbols: Vec::new(),
            dirty: false,
            version: 0,
            crlf,
            cursor: Cursor::default(),
            anchor: None,
            scroll: egui::Vec2::ZERO,
            scroll_target: egui::Vec2::ZERO,
            id: next_doc_id(),
            last_edit: 0.0,
            undo: Vec::new(),
            redo: Vec::new(),
            typing: false,
            mtime: meta.and_then(|m| m.modified().ok()),
            tab_size,
            goal_col: None,
            max_visual_width: 0.0,
            folded: Vec::new(),
        };
        doc.relex();
        Ok(doc)
    }

    pub fn relex(&mut self) {

        let len = self.lines.len();
        self.folded.retain(|&(s, e)| s < len && e < len && e > s);
        self.display = self
            .lines
            .iter()
            .map(|l| highlight::expand_tabs(l, self.tab_size))
            .collect();
        self.tokens = tokenize(&self.lines, self.lang, self.tab_size);
        self.symbols = self
            .display
            .iter()
            .enumerate()
            .take(4000)
            .filter_map(|(i, line)| {
                find_symbol(line, self.lang).map(|(name, kind, col)| Symbol {
                    name,
                    kind,
                    line: i,
                    col,
                })
            })
            .take(240)
            .collect();
        self.version = self.version.wrapping_add(1);
        let mut max = 0usize;
        for line in &self.display {
            let n = line.chars().count();
            if n > max {
                max = n;
            }
        }
        self.max_visual_width = max as f32;
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn line(&self, idx: usize) -> &str {
        self.lines.get(idx).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn display_line(&self, idx: usize) -> &str {
        self.display.get(idx).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn line_len(&self, idx: usize) -> usize {
        self.lines.get(idx).map(|l| l.chars().count()).unwrap_or(0)
    }

    pub fn visual_column(&self, line: usize, col: usize) -> usize {
        visual_col(self.line(line), col, self.tab_size)
    }

    pub fn raw_column(&self, line: usize, visual: usize) -> usize {
        raw_col_from_visual(self.line(line), visual, self.tab_size)
    }

    pub fn selection(&self) -> Option<(Cursor, Cursor)> {
        let anchor = self.anchor?;
        if anchor == self.cursor {
            return None;
        }
        if anchor <= self.cursor {
            Some((anchor, self.cursor))
        } else {
            Some((self.cursor, anchor))
        }
    }

    pub fn has_selection(&self) -> bool {
        self.selection().is_some()
    }

    pub fn selected_text(&self) -> String {
        let Some((start, end)) = self.selection() else {
            return String::new();
        };
        if start.line == end.line {
            return slice_chars(self.line(start.line), start.col, end.col).to_owned();
        }
        let mut out = String::new();
        out.push_str(slice_chars(self.line(start.line), start.col, usize::MAX));
        out.push('\n');
        for line in (start.line + 1)..end.line {
            out.push_str(self.line(line));
            out.push('\n');
        }
        out.push_str(slice_chars(self.line(end.line), 0, end.col));
        out
    }

    fn snapshot(&mut self, now: f64, typing: bool) {
        if let Some(last) = self.undo.last() {
            if typing && last.typing && now - last.at < 0.9 {
                if let Some(last) = self.undo.last_mut() {
                    last.at = now;
                }
                return;
            }
        }
        self.undo.push(Snapshot {
            lines: self.lines.clone(),
            cursor: self.cursor,
            anchor: self.anchor,
            at: now,
            typing,
        });
        if self.undo.len() > 160 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.typing = typing;
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.goal_col = None;
        self.relex();
    }

    pub fn undo(&mut self, now: f64) {
        if let Some(snap) = self.undo.pop() {
            self.redo.push(Snapshot {
                lines: self.lines.clone(),
                cursor: self.cursor,
                anchor: self.anchor,
                at: now,
                typing: false,
            });
            if self.redo.len() > 160 {
                self.redo.remove(0);
            }
            self.lines = snap.lines;
            self.cursor = snap.cursor;
            self.anchor = snap.anchor;
            self.dirty = true;
            self.relex();
            self.typing = false;
            self.last_edit = now;
        }
    }

    pub fn redo(&mut self, now: f64) {
        if let Some(snap) = self.redo.pop() {
            self.undo.push(Snapshot {
                lines: self.lines.clone(),
                cursor: self.cursor,
                anchor: self.anchor,
                at: now,
                typing: false,
            });
            self.lines = snap.lines;
            self.cursor = snap.cursor;
            self.anchor = snap.anchor;
            self.dirty = true;
            self.relex();
            self.last_edit = now;
        }
    }

}
