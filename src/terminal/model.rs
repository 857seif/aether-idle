use super::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Style {
    pub(crate) fg: Option<Color32>,
    pub(crate) bold: bool,
    pub(crate) dim: bool,
    pub(crate) italic: bool,
}

#[derive(Clone)]
pub struct Span {
    pub(crate) text: String,
    pub(crate) style: Style,
}

pub struct TermLine {
    pub(crate) spans: Vec<Span>,
    pub(crate) kind: LineKind,

    pub(crate) galley: Option<Arc<Galley>>,
    pub(crate) galley_key: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Output,
    Command,
    Error,
    System,
}

impl TermLine {
    pub(crate) fn new(spans: Vec<Span>, kind: LineKind) -> Self {
        Self {
            spans,
            kind,
            galley: None,
            galley_key: 0,
        }
    }
}

impl Default for TermLine {
    fn default() -> Self {
        Self::new(Vec::new(), LineKind::Output)
    }
}

pub struct Terminal {
    pub(crate) kind: ShellKind,
    pub(crate) lines: Vec<TermLine>,
    pub(crate) input: String,
    pub(crate) cwd: String,
    pub(crate) busy: bool,
    pub(crate) running: bool,
    pub(crate) error: Option<String>,
    pub(crate) scroll: f32,
    pub(crate) scroll_target: f32,

    pub(crate) follow: bool,

    pub(crate) sel_anchor: Option<usize>,
    pub(crate) sel_cursor: Option<usize>,
    pub(crate) sel_dragging: bool,
    pub(crate) history: Vec<String>,
    pub(crate) history_idx: usize,
    pub(crate) child: Option<Child>,
    pub(crate) stdin: Option<ChildStdin>,
    pub(crate) rx: Option<Receiver<Vec<u8>>>,
    pub(crate) pending: Vec<u8>,
    pub(crate) line: Vec<Span>,
    pub(crate) line_buf: String,
    pub(crate) line_style: Style,
    pub(crate) escape: Option<String>,
    pub(crate) input_focused: bool,
    pub(crate) last_activity: f64,
}
