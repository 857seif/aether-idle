use super::*;

impl App {
    pub(crate) fn draw_new_file_dialog(&mut self, ctx: &Context) {
        if self.new_file_dialog.focus_pending {
            ctx.memory_mut(|m| m.request_focus(Id::new("arther-new-file-name")));
            self.new_file_dialog.focus_pending = false;
        }

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.new_file_dialog = NewFileDialog::default();
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Enter)) {
            self.create_new_file();
            if !self.new_file_dialog.open {
                return;
            }
        }

        let theme = self.theme.clone();
        egui::Window::new("New File")
            .id(Id::new("arther-new-file-dialog"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                ui.label("File name");
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_file_dialog.name)
                        .id(Id::new("arther-new-file-name"))
                        .hint_text("untitled-1")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(8.0);
                ui.label("Extension");
                ui.horizontal(|ui| {
                    ui.label(".");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_file_dialog.ext)
                            .id(Id::new("arther-new-file-ext"))
                            .hint_text("rs")
                            .desired_width(f32::INFINITY),
                    );
                });
                ui.add_space(10.0);
                let name = self.new_file_dialog.name.trim();
                let ext = self
                    .new_file_dialog
                    .ext
                    .trim()
                    .trim_start_matches('.')
                    .trim();
                let full = if ext.is_empty() {
                    name.to_owned()
                } else {
                    format!("{name}.{ext}")
                };
                let lang = Language::from_path(Path::new(&full));
                ui.label(
                    egui::RichText::new(format!("Creates: {full}   •   {}", lang.label()))
                        .color(theme.text_dim)
                        .size(11.5),
                );
                if let Some(err) = &self.new_file_dialog.error {
                    ui.add_space(6.0);
                    ui.colored_label(theme.error, err.clone());
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Create").clicked() {
                        self.create_new_file();
                    }
                    if ui.button("Cancel").clicked() {
                        self.new_file_dialog = NewFileDialog::default();
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Enter to create  •  Escape to cancel")
                        .color(theme.text_faint)
                        .size(11.0),
                );
            });
    }

    pub(crate) fn draw_clone_dialog(&mut self, ctx: &Context) {
        let mut window_open = self.clone_dialog.open;
        egui::Window::new("Clone Repository from GitHub")
            .id(Id::new("arther-clone-dialog"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut window_open)
            .show(ctx, |ui| {
                ui.set_min_width(440.0);
                ui.label("Repository URL");
                ui.add(
                    egui::TextEdit::singleline(&mut self.clone_dialog.url)
                        .hint_text("https://github.com/owner/repo.git")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(8.0);
                if let Some(err) = self.clone_dialog.error.clone() {
                    ui.colored_label(self.theme.error, err);
                    ui.add_space(6.0);
                }
                ui.horizontal(|ui| {
                    let label = if self.clone_dialog.busy { "Cloning…" } else { "Choose folder & Clone" };
                    if ui
                        .add_enabled(!self.clone_dialog.busy, egui::Button::new(label))
                        .clicked()
                    {
                        self.start_clone();
                    }
                    if ui.button("Cancel").clicked() {
                        self.clone_dialog = CloneDialog::default();
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Requires git to be installed and on PATH.")
                        .color(self.theme.text_faint)
                        .size(11.0),
                );
            });
        if !window_open {
            self.clone_dialog = CloneDialog::default();
        } else {
            self.clone_dialog.open = window_open;
        }
    }

    pub(crate) fn start_clone(&mut self) {
        let url = self.clone_dialog.url.trim().to_owned();
        if url.is_empty() {
            self.clone_dialog.error = Some("Paste a repository URL first.".into());
            return;
        }
        let Some(parent) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        self.clone_dialog.error = None;
        self.clone_dialog.busy = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.clone_dialog.rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(clone_repo(&url, &parent));
        });
    }

    pub(crate) fn poll_clone_dialog(&mut self) {
        let Some(rx) = &self.clone_dialog.rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(path)) => {
                self.clone_dialog = CloneDialog::default();
                self.open_workspace(path, false);
                self.toast("Repository cloned and opened", Icon::Download);
            }
            Ok(Err(e)) => {
                self.clone_dialog.busy = false;
                self.clone_dialog.error = Some(e);
            }
            Err(_) => {}
        }
    }

    pub(crate) fn force_close(&mut self, doc_index: usize) {
        if let Some(tab) = self.tabs.iter().position(|&i| i == doc_index) {
            self.tabs.remove(tab);
            self.active_tab = self.active_tab.min(self.tabs.len().saturating_sub(1));
        }
        if !self.tabs.contains(&doc_index) {
            self.docs.remove(doc_index);
            for t in self.tabs.iter_mut() {
                if *t > doc_index {
                    *t -= 1;
                }
            }
        }
    }

    pub(crate) fn draw_confirm_close(&mut self, ui: &mut Ui, rect: Rect) {
        let Some(closing) = self.closing.take() else { return };
        let theme = self.theme.clone();
        let painter = ui.painter().clone();
        let name = closing.name.clone();
        let doc_index = closing.doc_index;

        let scrim_response = ui.interact(rect, Id::new("confirm-scrim"), Sense::click());
        fx::scrim(&painter, rect, 138, rect.center());
        let card = Rect::from_center_size(rect.center(), Vec2::new(430.0, 188.0));
        fx::shadow(&painter, card, 14.0, 0.7);
        fx::glass(&painter, card, 14.0, &theme, 1.0);
        painter.rect_filled(
            Rect::from_min_size(card.left_top(), Vec2::new(card.width(), 2.0)),
            1.0,
            ca(theme.warning, 90),
        );
        let inner_left = card.left() + 24.0;
        painter.text(
            Pos2::new(inner_left, card.top() + 30.0),
            Align2::LEFT_CENTER,
            "Unsaved changes",
            theme.semibold(15.5),
            theme.text,
        );
        painter.text(
            Pos2::new(inner_left, card.top() + 56.0),
            Align2::LEFT_TOP,
            format!("Save changes to {name} before closing?"),
            theme.ui(12.0),
            theme.text_dim,
        );

        let row = Rect::from_min_size(
            Pos2::new(card.left() + 20.0, card.bottom() - 52.0),
            Vec2::new(card.width() - 40.0, 34.0),
        );
        let builder = egui::UiBuilder::new()
            .max_rect(row)
            .layout(egui::Layout::left_to_right(egui::Align::Center));
        let mut child = ui.new_child(builder);
        let mut action: Option<&'static str> = None;
        if widgets::soft_button(
            &mut child,
            &theme,
            "Discard",
            Some(Icon::Trash),
            widgets::ButtonKind::Danger,
            32.0,
        )
        .clicked()
        {
            action = Some("discard");
        }
        child.add_space(6.0);
        if widgets::soft_button(
            &mut child,
            &theme,
            "Save & Close",
            Some(Icon::Save),
            widgets::ButtonKind::Primary,
            32.0,
        )
        .clicked()
        {
            action = Some("save");
        }
        child.add_space(6.0);
        if widgets::soft_button(
            &mut child,
            &theme,
            "Cancel",
            None,
            widgets::ButtonKind::Secondary,
            32.0,
        )
        .clicked()
        {
            action = Some("cancel");
        }
        if action.is_none() && scrim_response.clicked() {
            action = Some("cancel");
        }
        match action {
            Some("discard") => self.force_close(doc_index),
            Some("save") => {
                if let Some(tab) = self.tabs.iter().position(|&i| i == doc_index) {
                    self.active_tab = tab;
                    self.save_active();
                    if self.docs.get(doc_index).map(|d| !d.dirty).unwrap_or(true) {
                        self.force_close(doc_index);
                    }
                }
            }
            _ => {
                if action.is_none() {
                    self.closing = Some(ConfirmClose { doc_index, name });
                }
            }
        }
    }

    pub(crate) fn draw_toast(&mut self, ui: &mut Ui, area: Rect) {
        let Some(toast) = self.toast.take() else { return };
        let age = (self.time - toast.born) as f32;
        let fade_in = fx::ease_out_quint((age / 0.2).clamp(0.0, 1.0));
        let fade_out = if age > 3.1 {
            fx::ease_out_cubic(((3.6 - age) / 0.5).clamp(0.0, 1.0))
        } else {
            1.0
        };
        let alpha = fade_in * fade_out;
        if alpha <= 0.02 {
            self.toast = Some(toast);
            return;
        }
        let theme = self.theme.clone();
        let mut painter = ui.painter().clone();
        painter.set_opacity(alpha);
        let width = 330.0;
        let mut rect = Rect::from_min_size(
            Pos2::new(area.right() - width - 18.0, area.bottom() - 60.0),
            Vec2::new(width, 44.0),
        );
        rect = rect.translate(Vec2::new((1.0 - fade_in) * 48.0, 0.0));
        fx::shadow(&painter, rect, 11.0, 0.45);
        fx::glass(&painter, rect, 11.0, &theme, 0.95);
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left(), rect.center().y - 7.0),
                Vec2::new(2.5, 14.0),
            ),
            1.0,
            ca(theme.accent, 150),
        );
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 18.0, rect.center().y),
            Vec2::splat(14.0),
        );
        widgets::icon(&painter, icon_rect, toast.icon, theme.accent);
        painter.text(
            Pos2::new(rect.left() + 34.0, rect.center().y + 0.5),
            Align2::LEFT_CENTER,
            &toast.text,
            theme.medium(10.5),
            theme.text,
        );
        self.toast = Some(toast);
    }
}
