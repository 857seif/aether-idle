use super::*;

impl App {
    pub fn new(cc: &eframe::CreationContext, settings: Settings, args: Vec<String>) -> Self {
        let theme = Theme::new(settings.accent, settings.mono_size);
        theme::install_style(&cc.egui_ctx, &theme);

        let mut tree = FileTree::new();
        let atmosphere = fx::Atmosphere::new(&cc.egui_ctx);

        let mut folder: Option<PathBuf> = None;
        let mut open: Vec<PathBuf> = Vec::new();
        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--open" | "-o" => {
                    if let Some(path) = iter.next() {
                        let path = PathBuf::from(path);
                        if path.is_dir() {
                            folder = Some(path);
                        } else {
                            if folder.is_none() {
                                folder = path.parent().map(|p| p.to_path_buf());
                            }
                            open.push(path);
                        }
                    }
                }
                "--version" | "-v" => {
                    println!("arther {VERSION}");
                    std::process::exit(0);
                }
                "--help" | "-h" => {
                    println!("arther — a next-generation code editor\n\nUSAGE:\n  arther [PATH]            open a folder or file\n  arther --open <PATH>     open a file or folder\n  arther --version         print version\n  arther --help            print this message");
                    std::process::exit(0);
                }
                _ => {
                    let path = PathBuf::from(&arg);
                    if path.is_dir() {
                        folder = Some(path);
                    } else if path.is_file() {
                        if folder.is_none() {
                            folder = path.parent().map(|p| p.to_path_buf());
                        }
                        open.push(path);
                    }
                }
            }
        }

        let resolved_folder = folder.or_else(|| settings.last_folder.clone());
        let resolved_folder = resolved_folder.or_else(|| std::env::current_dir().ok());

        if let Some(root) = &resolved_folder {
            tree.open_folder(root.clone());
        }

        let terminal_cwd = resolved_folder
            .clone()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| ".".to_owned());
        let terminal = Terminal::new(settings.shell_kind(), terminal_cwd);

        let mut app = Self {
            settings,
            theme,
            theme_epoch: 1,
            tree,
            docs: Vec::new(),
            tabs: Vec::new(),
            active_tab: 0,
            sidebar_open: true,
            sidebar_anim: Spring::new(SIDEBAR_W, 18.0),
            sidebar_view: SidebarView::Explorer,
            outline_open: true,
            terminal,
            terminal_open: true,
            terminal_anim: Spring::new(TERMINAL_H, 18.0),
            palette: Palette::default(),
            settings_open: false,
            open_menu: None,
            settings_scroll: 0.0,
            settings_content_h: 0.0,
            closed_paths: Vec::new(),
            mod_mode: false,
            settings_anim: Spring::new(0.0, 18.0),
            editor_cache: EditorCache::new(),
            atmosphere,
            search: SearchPanel::default(),
            scm: ScmPanel::default(),
            toolchains: ToolchainsPanel::default(),
            insights: ProjectInsights::default(),
            git_branch: None,
            fps: 0.0,
            frame_history: Vec::new(),
            toast: None,
            toast_count: 0,
            closing: None,
            find_open: false,
            find_replace_mode: false,
            find_query: String::new(),
            replace_query: String::new(),
            find_matches: Vec::new(),
            find_idx: 0,
            find_cache: None,
            mod_seen_at: 0.0,
            shift_seen_at: 0.0,
            file_index: Vec::new(),
            recent: Vec::new(),
            diag: HashMap::new(),
            time: 0.0,
            dt: 0.016,
            maximized: false,
            tab_scroll: 0.0,
            native_effects_applied: false,
            ai: AiPanel::default(),
            ai_anim: Spring::new(0.0, 18.0),
            clone_dialog: CloneDialog::default(),
            new_file_dialog: NewFileDialog::default(),
            file_clipboard: None,
            code_replay: None,
            workspace_back: Vec::new(),
            workspace_forward: Vec::new(),
            music_stop: None,
            music_status_rx: None,
        };

        if let Some(root) = app.tree.root.clone() {
            app.search.set_root(Some(root.clone()));
            app.toolchains.set_root(Some(root.clone()));
            app.scm.set_root(Some(root));
            app.scm.refresh();
            app.git_branch = app.scm.branch.clone();
            app.rebuild_file_index();
            app.load_recent();
        }

        if open.is_empty() {
            if let Some(root) = app.tree.root.clone() {
                let showcase = root.join("docs").join("showcase.rs");
                if showcase.is_file() && !app.settings.welcome_seen {
                    app.open_file(&showcase, None, false);
                    app.settings.welcome_seen = true;
                    app.settings.save();
                }
            }
        } else {
            for path in &open {
                app.open_file(path, None, false);
            }
        }

        app
    }

    pub fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        self.poll_music_status();
        self.time = ctx.input(|i| i.time);
        self.dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);
        if !self.native_effects_applied {
            platform::apply_native_window_effects(frame);
            self.native_effects_applied = true;
        }
        let instantaneous = 1.0 / self.dt;
        if self.fps == 0.0 {
            self.fps = instantaneous;
        } else {
            self.fps = self.fps * 0.92 + instantaneous * 0.08;
        }
        self.frame_history.push(instantaneous);
        if self.frame_history.len() > 90 {
            self.frame_history.remove(0);
        }
        self.maximized = ctx
            .input(|i| i.viewport().maximized)
            .unwrap_or(false);

        self.handle_global(ctx);

        let focused = ctx.input(|i| i.focused);
        if (self.settings.animations || self.mod_mode) && focused {

            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else if self.settings.animations || self.mod_mode {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        } else if self.toast.is_some()
            || self.palette.open
            || self.settings_open
            || self.terminal.busy
            || self.ai.busy
            || self.clone_dialog.busy
            || self.code_replay.is_some()
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }

        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(LayerId::background());
        self.atmosphere.enabled = self.settings.particles || self.mod_mode;
        self.atmosphere.motion = self.settings.animations || self.mod_mode;
        self.atmosphere.draw(&painter, screen, self.time, &self.theme, self.dt);

        self.terminal.poll(self.time);
        if self.ai.poll(ctx) {
            self.tree.refresh();
            self.toast("AI-created files are now visible in Explorer", Icon::Check);
        }
        self.poll_clone_dialog();
        self.tick_code_replay(ctx);

        let overlay = self.settings_open
            || self.palette.open
            || self.open_menu.is_some()
            || self.new_file_dialog.open;
        ctx.data_mut(|d| d.insert_temp(Id::new("arther-overlay"), overlay));

        if !self.settings.native_frame {
            TopBottomPanel::top("arther-title")
                .exact_height(TITLE_H)
                .frame(Frame::NONE)
                .show(ctx, |ui| self.draw_titlebar(ui, ctx));
        }

        TopBottomPanel::top("arther-menu")
            .exact_height(MENU_H)
            .frame(Frame::NONE)
            .show(ctx, |ui| self.draw_menubar(ui, ctx));

        TopBottomPanel::bottom("arther-status")
            .exact_height(STATUS_H)
            .frame(Frame::NONE)
            .show(ctx, |ui| self.draw_statusbar(ui));

        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |ui| self.draw_central(ui, ctx));

        if self.palette.open {
            let entries = match self.palette.mode {
                PaletteMode::Commands => self.command_entries(),
                PaletteMode::Files => self.file_entries(),
                PaletteMode::Symbols => self.symbol_entries(),
                PaletteMode::GotoLine => Vec::new(),
            };
            let mut action = None;

            egui::Area::new(Id::new("arther-palette"))
                .order(egui::Order::Foreground)
                .fixed_pos(screen.min)
                .show(ctx, |ui| {
                    ui.set_min_size(screen.size());
                    ui.set_max_size(screen.size());
                    ui.set_clip_rect(screen);
                    let result = self
                        .palette
                        .draw(ui, &self.theme, screen, &entries, self.time, self.dt);
                    action = result.action;
                });
            if let Some(action) = action {
                self.palette_action(action, ctx);
            }
        }

        if let Some(toast) = &self.toast {
            if self.time - toast.born > 3.6 {
                self.toast = None;
            }
        }
    }

    pub(crate) fn rebuild_file_index(&mut self) {
        self.file_index.clear();
        let Some(root) = self.tree.root.clone() else {
            return;
        };
        let ignored = crate::explorer::ignored_dirs();
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            if self.file_index.len() > 6000 {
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
            for entry in entries {
                if entry.is_dir() {
                    stack.push(entry);
                } else {
                    self.file_index.push(entry);
                }
            }
        }
        self.file_index.sort();
    }

    pub(crate) fn load_recent(&mut self) {

        self.recent.clear();
        if let Some(root) = &self.tree.root {
            let candidates = ["docs/showcase.rs", "README.md", "CHANGELOG.md", "src/main.rs"];
            for rel in candidates {
                let candidate = root.join(rel);
                if candidate.is_file() {
                    self.recent.push(candidate);
                }
            }
        }
    }

    pub(crate) fn apply_settings(&mut self) {
        self.theme = Theme::new(self.settings.accent, self.settings.mono_size);
        self.theme_epoch += 1;
        self.editor_cache.reset();
        self.editor_cache.epoch = self.theme_epoch;
        for doc in self.docs.iter_mut() {
            doc.tab_size = self.settings.tab_size as usize;
            doc.relex();
        }
        self.settings.save();
    }

    pub(crate) fn toast(&mut self, text: impl Into<String>, icon: Icon) {
        self.toast_count += 1;
        self.toast = Some(Toast {
            text: text.into(),
            icon,
            born: self.time,
        });
    }

    pub(crate) fn toggle_terminal(&mut self) {
        self.terminal_open = !self.terminal_open;
        if self.terminal_open {
            self.terminal.poll(self.time);
        }
    }
}
