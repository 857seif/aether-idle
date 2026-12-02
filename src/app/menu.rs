use super::*;

#[derive(Clone)]
pub(crate) struct MenuItem {
    pub(crate) label: String,
    pub(crate) shortcut: String,
    pub(crate) cmd: MenuCmd,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MenuCmd {
    NewFile,
    OpenFolder,
    CloneRepo,
    OpenFile,
    Save,
    SaveAs,
    SaveAll,
    CloseTab,
    Exit,
    Undo,
    Redo,
    SelectAll,
    CommandPalette,
    QuickOpen,
    GotoSymbol,
    ToggleSidebar,
    Toolchains,
    Insights,
    ToggleTerminal,
    ToggleMinimap,
    RefreshTree,
    ToggleFullscreen,
    ToggleSidebarSide,
    ToggleTerminalSide,
    ResetLayout,
    ClearRecent,
    Recent(usize),
    RecentFile(usize),
    ReopenClosed,
    About,
    Noop,
    ToggleModMode,
    BoostParticles,
    CycleAccent,
    PlayMusic,
    StopMusic,
}
