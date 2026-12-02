use super::*;

impl App {
    pub(crate) fn open_palette(&mut self, mode: PaletteMode, ctx: &Context) {
        self.palette.open(mode, ctx);
    }

    pub(crate) fn palette_action(&mut self, action: Action, ctx: &Context) {
        use Action::*;
        match action {
            OpenFile(path) => {
                self.open_file(&path, Option::<usize>::None, true);
            }
            GotoLine(line) => {
                let line_height = self.theme.line_height;
                if let Some(doc) = self.active_doc_mut() {
                    doc.goto_line(line);
                    doc.scroll_target.y = line as f32 * line_height;
                }
            }
            CloseTab(index) => self.request_close_tab(index),
            CloseAllTabs => {
                let any_dirty = self.tabs.iter().any(|&i| self.docs[i].dirty);
                if any_dirty {
                    self.toast("Unsaved changes — close tabs individually", Icon::Warning);
                } else {
                    self.tabs.clear();
                    self.docs.clear();
                    self.active_tab = 0;
                }
            }
            NewFile => self.new_file(),
            OpenFolder => {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.open_workspace(path, true);
                }
            }
            Save => self.save_active(),
            SaveAll => self.save_all(),
            ToggleSidebar => self.sidebar_open = !self.sidebar_open,
            Toolchains => {
                self.sidebar_view = SidebarView::Languages;
                self.sidebar_open = true;
            }
            InstallToolchain(index) => {
                if let Some(tool) = crate::toolchains::CATALOG.get(index) {
                    self.sidebar_view = SidebarView::Languages;
                    self.sidebar_open = true;
                    self.toolchains.install(index);
                    self.toast(format!("Opened the download page for {}", tool.name), Icon::External);
                }
            }
            ToggleTerminal => self.toggle_terminal(),
            ToggleSettings => self.settings_open = !self.settings_open,
            ToggleMinimap => {
                self.settings.minimap = !self.settings.minimap;
                self.settings.save();
            }
            ToggleParticles => {
                self.settings.particles = !self.settings.particles;
                self.settings.save();
            }
            ToggleAnimations => {
                self.settings.animations = !self.settings.animations;
                self.settings.save();
            }
            SetAccent(accent) => {
                self.settings.accent = accent;
                self.apply_settings();
                self.toast(format!("Accent set to {}", accent.label()), Icon::Sparkle);
            }
            FindInFile => self.open_find_bar(false, ctx),
            ReplaceInFile => self.open_find_bar(true, ctx),
            RevealCurrent => {
                if let Some(path) = self.active_path() {
                    platform::reveal(&path);
                } else {
                    self.toast("Nothing to reveal", Icon::Warning);
                }
            }
            FocusEditor => {}
            NextTab => {
                self.active_tab = (self.active_tab + 1).min(self.tabs.len().saturating_sub(1));
            }
            PrevTab => {
                self.active_tab = self
                    .active_tab
                    .checked_sub(1)
                    .unwrap_or(self.tabs.len().saturating_sub(1));
            }
            IncreaseFont => {
                self.settings.mono_size = (self.settings.mono_size + 1.0).min(22.0);
                self.apply_settings();
            }
            DecreaseFont => {
                self.settings.mono_size = (self.settings.mono_size - 1.0).max(10.0);
                self.apply_settings();
            }
            RefreshTree => {
                self.tree.refresh();
                self.scm.refresh();
                self.git_branch = self.scm.branch.clone();
                self.rebuild_file_index();
                self.toast("Workspace refreshed", Icon::Refresh);
            }
            RestartTerminal => {
                self.terminal.restart();
                self.toast("Shell restarted", Icon::Terminal);
            }
            ClearTerminal => self.terminal.clear(),
            ReloadFile => {
                if let Some(path) = self.active_path() {
                    let index = self.tabs[self.active_tab];
                    match Document::open(&path, self.settings.tab_size as usize) {
                        Ok(doc) => {
                            self.docs[index] = doc;
                            self.toast("Reloaded from disk", Icon::Refresh);
                        }
                        Err(e) => self.toast(format!("Could not reload: {e}"), Icon::Error),
                    }
                }
            }
            CopyWorkspacePath => {
                if let Some(root) = self.tree.root.as_ref() {
                    ctx.copy_text(root.display().to_string());
                    self.toast("Workspace path copied", Icon::Copy);
                } else { self.toast("No workspace is open", Icon::Warning); }
            }
            CopyFilePath => {
                if let Some(path) = self.active_path() {
                    ctx.copy_text(path.display().to_string());
                    self.toast("File path copied", Icon::Copy);
                } else { self.toast("The active file has no path yet", Icon::Warning); }
            }
            CopyRelativePath => {
                if let (Some(root), Some(path)) = (self.tree.root.as_ref(), self.active_path()) {
                    if let Ok(relative) = path.strip_prefix(root) {
                        ctx.copy_text(relative.display().to_string());
                        self.toast("Relative path copied", Icon::Copy);
                    } else { self.toast("File is outside this workspace", Icon::Warning); }
                } else { self.toast("Open a workspace and a saved file first", Icon::Warning); }
            }
            CopySelection => {
                if let Some(doc) = self.active_doc() {
                    let selected = doc.selected_text();
                    if selected.is_empty() { self.toast("Select some text first", Icon::Warning); }
                    else { ctx.copy_text(selected); self.toast("Selection copied", Icon::Copy); }
                }
            }
            CopyCurrentLine => {
                if let Some(doc) = self.active_doc() {
                    ctx.copy_text(doc.line(doc.cursor.line).to_owned());
                    self.toast("Current line copied", Icon::Copy);
                }
            }
            InsertFilePath => {
                if let Some(path) = self.active_path() {
                    let value = path.display().to_string();
                    let now = self.time;
                    if let Some(doc) = self.active_doc_mut() { doc.insert_text(&value, now); }
                    else { self.toast("No active document", Icon::Warning); }
                } else { self.toast("Save the file before inserting its path", Icon::Warning); }
            }
            ToggleAi => self.ai.open = !self.ai.open,
            ToggleOutline => self.outline_open = !self.outline_open,
            JumpToMatchingBracket => {
                let matched = if let Some(doc) = self.active_doc_mut() {
                    let target = doc.bracket_match().map(|(_, target)| target);
                    if let Some(target) = target { doc.set_cursor(target, false); }
                    target.is_some()
                } else { false };
                if !matched { self.toast("No matching bracket at the caret", Icon::Warning); }
            }
            SelectCurrentLine => {
                if let Some(doc) = self.active_doc_mut() {
                    let line = doc.cursor.line;
                    doc.select_line_at(line);
                }
            }
            FoldBlock | UnfoldBlock => {
                let now = self.time;
                if let Some(doc) = self.active_doc_mut() {
                    if doc.toggle_fold(now).is_none() {
                        self.toast("No bracket block at the caret", Icon::Warning);
                    }
                }
            }
            JoinLines => {
                let now = self.time;
                if let Some(doc) = self.active_doc_mut() {
                    doc.join_lines(now);
                }
            }
            SortLines(descending) => {
                let now = self.time;
                let n = self.active_doc_mut().map(|d| d.sort_lines(descending, now)).unwrap_or(0);
                self.toast(format!("Sorted {n} lines"), Icon::Check);
            }
            ReverseLines => {
                let now = self.time;
                let n = self.active_doc_mut().map(|d| d.reverse_lines(now)).unwrap_or(0);
                self.toast(format!("Reversed {n} lines"), Icon::Check);
            }
            UniqueLines => {
                let now = self.time;
                let n = self.active_doc_mut().map(|d| d.unique_lines(now)).unwrap_or(0);
                self.toast(format!("Removed {n} duplicate lines"), Icon::Check);
            }
            RemoveBlankLines => {
                let now = self.time;
                let n = self.active_doc_mut().map(|d| d.remove_blank_lines(now)).unwrap_or(0);
                self.toast(format!("Removed {n} blank lines"), Icon::Check);
            }
            TrimTrailing => {
                let now = self.time;
                let n = self.active_doc_mut().map(|d| d.trim_trailing(now)).unwrap_or(0);
                self.toast(format!("Trimmed {n} lines"), Icon::Check);
            }
            ChangeCase(mode) => {
                let now = self.time;
                if let Some(doc) = self.active_doc_mut() {
                    doc.change_case(mode, now);
                }
            }
            CommandMode => self.open_palette(PaletteMode::Commands, ctx),
            FileMode => self.open_palette(PaletteMode::Files, ctx),
            None => {}
        }
    }

    pub(crate) fn handle_global(&mut self, ctx: &Context) {

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                if path.is_dir() {
                    self.open_workspace(path, true);
                } else {
                    self.open_file(&path, Option::<usize>::None, true);
                }
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if let Some(position) = self.tabs.iter().position(|&index| self.docs[index].dirty) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                let doc_index = self.tabs[position];
                let name = self.docs[doc_index].name.clone();
                self.closing = Some(ConfirmClose { doc_index, name });
            }
        }

        if self.new_file_dialog.open {
            return;
        }

        if ctx.input(|i| i.key_pressed(Key::F11)) {
            let fullscreen = ctx.input(|i| i.viewport().fullscreen).unwrap_or(false);
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
        }

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.open_menu = None;
            if self.find_open {
                self.close_find_bar(ctx);
            } else if self.settings_open {
                self.settings_open = false;
            } else if self.palette.open {
                self.palette.close(ctx);
            }
        }

        if ctx.input(|i| i.key_pressed(Key::F1)) {
            self.open_palette(PaletteMode::Commands, ctx);
            return;
        }

        let alt = ctx.input(|i| {
            let mut alt = i.modifiers.alt;
            for e in &i.events {
                if let egui::Event::Key { modifiers, .. } = e {
                    alt |= modifiers.alt;
                }
            }
            alt
        });
        if alt && ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
            self.navigate_workspace(true);
            return;
        }
        if alt && ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
            self.navigate_workspace(false);
            return;
        }
        let now_i = ctx.input(|i| i.time);
        let (mut command, mut shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Key { modifiers, .. } = e {
                    command |= modifiers.command;
                    shift |= modifiers.shift;
                }
            }
        });
        if command {
            self.mod_seen_at = now_i;
        }
        if shift {
            self.shift_seen_at = now_i;
        }
        let command = command || now_i - self.mod_seen_at < 0.25;
        let shift = shift || now_i - self.shift_seen_at < 0.25;
        if !command {
            return;
        }

        if ctx.input(|i| i.key_pressed(Key::Num1)) {
            self.ai.open = !self.ai.open;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::P)) {
            if shift {
                self.open_palette(PaletteMode::Commands, ctx);
            } else {
                self.open_palette(PaletteMode::Files, ctx);
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::O)) && shift {
            self.open_palette(PaletteMode::Symbols, ctx);
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::O)) && !shift {
            self.palette_action(Action::OpenFolder, ctx);
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::T)) && shift {
            self.run_menu_cmd(MenuCmd::ReopenClosed, ctx);
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::W)) {
            let tab = self.active_tab;
            self.request_close_tab(tab);
            return;
        }

        let save_pressed = ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers, .. }
                        if modifiers.command
                            && (*key == Key::S || *physical_key == Some(Key::S))
                )
            })
        });
        if save_pressed {
            if shift {
                self.save_as_active();
            } else {
                self.save_active();
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::N)) {
            self.new_file();
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::B)) {
            self.sidebar_open = !self.sidebar_open;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Comma)) {
            self.settings_open = !self.settings_open;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::M)) {
            self.settings.minimap = !self.settings.minimap;
            self.settings.save();
            self.toast(
                if self.settings.minimap {
                    "Minimap enabled"
                } else {
                    "Minimap disabled"
                },
                Icon::Layout,
            );
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::E)) && shift {
            self.sidebar_view = SidebarView::Explorer;
            self.sidebar_open = true;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::F)) && shift {
            self.sidebar_view = SidebarView::Search;
            self.sidebar_open = true;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::G)) && shift {
            self.sidebar_view = SidebarView::Scm;
            self.sidebar_open = true;
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::X)) && shift {
            self.sidebar_view = SidebarView::Languages;
            self.sidebar_open = true;
            return;
        }

        if ctx.input(|i| i.key_pressed(Key::I)) && shift {
            self.sidebar_view = SidebarView::Insights;
            self.sidebar_open = true;
            return;
        }

        if ctx.input(|i| i.key_pressed(Key::K)) && !shift {
            self.open_palette(PaletteMode::Files, ctx);
            return;
        }

        if ctx.input(|i| i.key_pressed(Key::G)) && !shift {
            self.open_palette(PaletteMode::GotoLine, ctx);
            return;
        }

        if ctx.input(|i| i.key_pressed(Key::F)) && !shift {
            if !self.tabs.is_empty() {
                self.open_find_bar(false, ctx);
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::H)) && !shift {
            if !self.tabs.is_empty() {
                self.open_find_bar(true, ctx);
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::R)) {
            self.tree.refresh();
            self.scm.refresh();
            self.git_branch = self.scm.branch.clone();
            self.rebuild_file_index();
            self.toast("Workspace refreshed", Icon::Refresh);
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Backtick)) {
            self.toggle_terminal();
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Plus))
            || ctx.input(|i| i.key_pressed(Key::Equals))
        {
            self.settings.mono_size = (self.settings.mono_size + 1.0).min(22.0);
            self.apply_settings();
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Minus)) {
            self.settings.mono_size = (self.settings.mono_size - 1.0).max(10.0);
            self.apply_settings();
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Num0)) {
            self.choose_code_replay();
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Tab)) {
            if shift {
                self.active_tab = self
                    .active_tab
                    .checked_sub(1)
                    .unwrap_or(self.tabs.len().saturating_sub(1));
            } else {
                self.active_tab = (self.active_tab + 1).min(self.tabs.len().saturating_sub(1));
            }
        }
    }

    pub(crate) fn menu_items(&self, index: usize) -> Vec<MenuItem> {
        let item = |label: &str, shortcut: &str, cmd: MenuCmd| MenuItem {
            label: label.to_owned(),
            shortcut: shortcut.to_owned(),
            cmd,
        };
        match index {
            0 => {

                let mut items = vec![
                    item("New File", "Ctrl N", MenuCmd::NewFile),
                    item("Open Folder...", "Ctrl O", MenuCmd::OpenFolder),
                    item("Clone Repository from GitHub...", "", MenuCmd::CloneRepo),
                    item("Open File...", "", MenuCmd::OpenFile),
                    item("Save", "Ctrl S", MenuCmd::Save),
                    item("Save As...", "Ctrl Shift S", MenuCmd::SaveAs),
                    item("Save All", "", MenuCmd::SaveAll),
                    item("Close Tab", "Ctrl W", MenuCmd::CloseTab),
                    item("Reopen Closed Tab", "Ctrl Shift T", MenuCmd::ReopenClosed),
                    item("Exit", "Alt F4", MenuCmd::Exit),
                ];
                let recent = &self.settings.recent_files;
                if recent.is_empty() {
                    items.push(item("No recent files yet", "", MenuCmd::Noop));
                } else {
                    for (i, path) in recent.iter().take(8).enumerate() {
                        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file").to_owned();
                        let full = crate::chrome::shorten_left(path.display().to_string(), 30);
                        items.push(item(&format!("Recent: {name}"), &full, MenuCmd::RecentFile(i)));
                    }
                }
                items
            }
            1 => vec![

                item("Undo", "Ctrl Z", MenuCmd::Undo),
                item("Redo", "Ctrl Y", MenuCmd::Redo),
                item("Select All", "Ctrl A", MenuCmd::SelectAll),
                item("Command Palette", "Ctrl Shift P", MenuCmd::CommandPalette),
            ],
            2 => Vec::new(),
            3 => {

                let status = if self.mod_mode { "ON ●" } else { "OFF" };
                vec![
                    item(&format!("Mod Mode  {status}"), "Ctrl Shift M", MenuCmd::ToggleModMode),
                    item("Boost Particles", "", MenuCmd::BoostParticles),
                    item("Cycle Accent", "", MenuCmd::CycleAccent),
                    item("Play Music…", "", MenuCmd::PlayMusic),
                    item("Stop Music", "", MenuCmd::StopMusic),
                    item("Overdrive Particles", "", MenuCmd::BoostParticles),
                ]
            }
            4 => vec![

                item("Toggle Sidebar", "Ctrl B", MenuCmd::ToggleSidebar),
                item("Languages & Toolchains", "Ctrl Shift X", MenuCmd::Toolchains),
                item("Workspace Insights", "Ctrl Shift I", MenuCmd::Insights),
                item("Toggle Terminal", "Ctrl `", MenuCmd::ToggleTerminal),
                item("Toggle Minimap", "Ctrl M", MenuCmd::ToggleMinimap),
                item("Refresh File Tree", "", MenuCmd::RefreshTree),
                item("Toggle Fullscreen", "F11", MenuCmd::ToggleFullscreen),
                item(
                    if self.settings.sidebar_right { "Move Explorer to Left" } else { "Move Explorer to Right" },
                    "",
                    MenuCmd::ToggleSidebarSide,
                ),
                item(
                    if self.settings.terminal_top { "Move Terminal to Bottom" } else { "Move Terminal to Top" },
                    "",
                    MenuCmd::ToggleTerminalSide,
                ),
                item("Reset Layout", "", MenuCmd::ResetLayout),
            ],
            5 => {

                let mut items = vec![item("Open Folder...", "Ctrl O", MenuCmd::OpenFolder)];
                let recent = &self.settings.recent_folders;
                if recent.is_empty() {
                    items.push(item("No recent projects yet", "", MenuCmd::Noop));
                } else {
                    for (i, path) in recent.iter().enumerate() {
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("workspace")
                            .to_owned();
                        let full = crate::chrome::shorten_left(path.display().to_string(), 36);
                        items.push(item(&name, &full, MenuCmd::Recent(i)));
                    }
                    items.push(item("Clear Recent Projects", "", MenuCmd::ClearRecent));
                }
                items
            }
            _ => vec![

                item("Command Palette", "F1", MenuCmd::CommandPalette),
                item("Quick Open", "Ctrl P", MenuCmd::QuickOpen),
                item("Go to Symbol", "Ctrl Shift O", MenuCmd::GotoSymbol),
                item("About ARther", "", MenuCmd::About),
            ],
        }
    }

    pub(crate) fn run_menu_cmd(&mut self, cmd: MenuCmd, ctx: &Context) {
        use super::menu::MenuCmd::*;
        match cmd {
            NewFile => self.palette_action(Action::NewFile, ctx),
            OpenFolder => self.palette_action(Action::OpenFolder, ctx),
            CloneRepo => {
                self.clone_dialog = CloneDialog::default();
                self.clone_dialog.open = true;
            }
            OpenFile => {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    self.open_file(&path, Option::<usize>::None, true);
                }
            }
            Save => self.save_active(),
            SaveAs => self.save_as_active(),
            SaveAll => self.save_all(),
            CloseTab => {
                if !self.tabs.is_empty() {
                    let tab = self.active_tab;
                    self.request_close_tab(tab);
                }
            }
            Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Undo => {
                let now = self.time;
                if let Some(doc) = self.active_doc_mut() {
                    doc.undo(now);
                }
            }
            Redo => {
                let now = self.time;
                if let Some(doc) = self.active_doc_mut() {
                    doc.redo(now);
                }
            }
            SelectAll => {
                if let Some(doc) = self.active_doc_mut() {
                    doc.select_all();
                }
            }
            CommandPalette => self.open_palette(PaletteMode::Commands, ctx),
            QuickOpen => self.open_palette(PaletteMode::Files, ctx),
            GotoSymbol => self.open_palette(PaletteMode::Symbols, ctx),
            ToggleSidebar => self.sidebar_open = !self.sidebar_open,
            Toolchains => {
                self.sidebar_view = SidebarView::Languages;
                self.sidebar_open = true;
            }
            Insights => {
                self.sidebar_view = SidebarView::Insights;
                self.sidebar_open = true;
            }
            ToggleTerminal => self.toggle_terminal(),
            ToggleMinimap => self.palette_action(Action::ToggleMinimap, ctx),
            RefreshTree => self.palette_action(Action::RefreshTree, ctx),
            ToggleFullscreen => {
                let fullscreen = ctx.input(|i| i.viewport().fullscreen).unwrap_or(false);
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
            }
            ToggleSidebarSide => {
                self.settings.sidebar_right = !self.settings.sidebar_right;
                self.settings.save();
            }
            ToggleTerminalSide => {
                self.settings.terminal_top = !self.settings.terminal_top;
                self.settings.save();
            }
            ResetLayout => {
                self.settings.sidebar_width = 292.0;
                self.settings.terminal_height = 170.0;
                self.settings.sidebar_right = false;
                self.settings.terminal_top = false;
                self.settings.save();
            }
            ClearRecent => {
                self.settings.recent_folders.clear();
                self.settings.save();
            }
            Recent(index) => {
                if let Some(path) = self.settings.recent_folders.get(index).cloned() {
                    if path.is_dir() {
                        self.open_workspace(path, true);
                    } else {
                        self.toast("That folder no longer exists", Icon::Warning);
                    }
                }
            }
            RecentFile(index) => {
                if let Some(path) = self.settings.recent_files.get(index).cloned() {
                    if path.is_file() {
                        self.open_file(&path, Option::<usize>::None, true);
                    } else {
                        self.toast("That file no longer exists", Icon::Warning);
                    }
                }
            }
            ReopenClosed => match self.closed_paths.pop() {
                Some(path) if path.is_file() => {
                    self.open_file(&path, Option::<usize>::None, true);
                }
                Some(_) => self.toast("That file no longer exists", Icon::Warning),
                None => self.toast("No closed tabs to reopen", Icon::Warning),
            },
            About => self.toast("ARther IDE 1.0", Icon::Sparkle),
            Noop => {}
            ToggleModMode => {
                self.mod_mode = !self.mod_mode;
                if self.mod_mode {
                    self.settings.particles = true;
                    self.settings.animations = true;
                    self.atmosphere.enabled = true;
                    self.atmosphere.motion = true;

                    self.atmosphere.boost(2.5);
                    self.toast("Mod Mode ON — particles + motion boosted", Icon::Sparkle);
                } else {
                    self.atmosphere.boost(1.0);
                    self.toast("Mod Mode OFF", Icon::Sparkle);
                }
            }
            BoostParticles => {
                self.settings.particles = true;
                self.atmosphere.enabled = true;
                self.atmosphere.boost(3.5);
                self.toast("Particles boosted", Icon::Sparkle);
            }
            CycleAccent => {
                use crate::theme::Accent;
                let all = Accent::ALL;
                let idx = all.iter().position(|&a| a == self.settings.accent).unwrap_or(0);
                self.settings.accent = all[(idx + 1) % all.len()];
                self.theme = Theme::new(self.settings.accent, self.settings.mono_size);
                self.theme_epoch = self.theme_epoch.wrapping_add(1);
                self.settings.save();
                self.toast(&format!("Accent → {}", self.settings.accent.label()), Icon::Sparkle);
            }
            PlayMusic => self.pick_and_play_music(),
            StopMusic => self.stop_background_music(),
        }
    }
}
