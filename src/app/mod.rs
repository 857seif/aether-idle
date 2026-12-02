mod prelude;
mod helpers;
mod menu;
mod core;
mod files;
mod music;
mod commands;
mod dialogs;
mod chrome;
mod sidebar;
mod tabs;
mod settings;
mod welcome;
mod terminal_panel;
mod palette_entries;
mod findbar;

#[allow(unused_imports)]
pub(crate) use prelude::*;
pub use helpers::pressed_at;
pub(crate) use helpers::*;
pub(crate) use menu::*;

pub const TITLE_H: f32 = 44.0;
pub const MENU_H: f32 = 26.0;
pub const ACTIVITY_W: f32 = 52.0;
pub const STATUS_H: f32 = 28.0;
pub const TABS_H: f32 = 40.0;
pub const CRUMBS_H: f32 = 32.0;
pub const SIDEBAR_W: f32 = 292.0;
pub const TERMINAL_H: f32 = 225.0;
pub const AI_PANEL_W: f32 = 360.0;
pub const VERSION: &str = "1.0";


#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SidebarView {
    Explorer,
    Search,
    Scm,
    Languages,
    Insights,
}

pub struct Toast {
    text: String,
    icon: Icon,
    born: f64,
}

pub struct ConfirmClose {
    doc_index: usize,
    name: String,
}

#[derive(Default)]
struct CloneDialog {
    open: bool,
    url: String,
    busy: bool,
    error: Option<String>,
    rx: Option<std::sync::mpsc::Receiver<Result<PathBuf, String>>>,
}

#[derive(Default)]
struct NewFileDialog {
    open: bool,
    name: String,
    ext: String,
    error: Option<String>,
    focus_pending: bool,
}

#[derive(Default)]
struct CodeReplay {
    chars: Vec<char>,
    index: usize,
    doc_id: u64,
    next_at: f64,
    previous_mod_mode: bool,
}

pub struct App {
    pub settings: Settings,
    pub theme: Theme,
    pub theme_epoch: u64,
    pub tree: FileTree,
    pub docs: Vec<Document>,
    pub tabs: Vec<usize>,
    pub active_tab: usize,
    pub sidebar_open: bool,
    pub sidebar_anim: Spring,
    pub sidebar_view: SidebarView,
    pub outline_open: bool,
    pub terminal: Terminal,
    pub terminal_open: bool,
    pub terminal_anim: Spring,
    pub palette: Palette,
    pub settings_open: bool,
    pub open_menu: Option<usize>,
    pub settings_scroll: f32,
    pub settings_content_h: f32,

    pub closed_paths: Vec<PathBuf>,

    pub mod_mode: bool,
    pub settings_anim: Spring,
    pub editor_cache: EditorCache,
    pub atmosphere: fx::Atmosphere,
    pub search: SearchPanel,
    pub scm: ScmPanel,
    pub toolchains: ToolchainsPanel,
    pub insights: ProjectInsights,
    pub git_branch: Option<String>,
    pub fps: f32,
    pub frame_history: Vec<f32>,
    pub toast: Option<Toast>,
    pub toast_count: u64,
    pub closing: Option<ConfirmClose>,

    pub find_open: bool,
    pub find_replace_mode: bool,
    pub find_query: String,
    pub replace_query: String,
    pub find_matches: Vec<(usize, usize, usize)>,
    pub find_idx: usize,
    pub find_cache: Option<(u64, u64, String)>,
    pub mod_seen_at: f64,
    pub shift_seen_at: f64,

    pub file_index: Vec<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub diag: HashMap<u64, (usize, usize)>,
    pub time: f64,
    pub dt: f32,
    pub maximized: bool,
    pub tab_scroll: f32,
    pub native_effects_applied: bool,

    pub ai: AiPanel,
    pub ai_anim: Spring,
    clone_dialog: CloneDialog,
    new_file_dialog: NewFileDialog,

    file_clipboard: Option<(PathBuf, bool)>,

    code_replay: Option<CodeReplay>,
    workspace_back: Vec<PathBuf>,
    workspace_forward: Vec<PathBuf>,
    music_stop: Option<Arc<AtomicBool>>,
    music_status_rx: Option<mpsc::Receiver<Result<(), String>>>,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        App::update(self, ctx, frame);
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(stop) = self.music_stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
    }
}
