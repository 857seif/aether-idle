use super::*;

impl App {
    pub(crate) fn draw_titlebar(&mut self, ui: &mut Ui, ctx: &Context) {
        let rect = ui.available_rect_before_wrap();
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        let time = self.time;

        fx::vgrad(&painter, rect, theme::c(0x0A0F17), theme::c(0x060810));

        fx::hgrad(
            &painter,
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - 1.0),
                Pos2::new(rect.left() + rect.width() * 0.38, rect.bottom()),
            ),
            ca(theme.accent, 70),
            ca(theme.accent, 4),
        );
        fx::hgrad(
            &painter,
            Rect::from_min_max(
                Pos2::new(rect.left() + rect.width() * 0.62, rect.bottom() - 1.0),
                Pos2::new(rect.right(), rect.bottom()),
            ),
            ca(theme.iris, 4),
            ca(theme.iris, 70),
        );

        painter.rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 1.0)),
            0.0,
            ca(Color32::WHITE, 14),
        );

        let center_y = rect.center().y;

        let drag = Rect::from_min_max(
            Pos2::new(rect.left() + 292.0, rect.top()),
            Pos2::new(rect.right() - 240.0, rect.bottom()),
        );
        let response = ui.interact(drag, Id::new("arther-titlebar-drag"), Sense::click_and_drag());
        if response.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if response.double_clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!self.maximized));
        }

        let brand = Rect::from_center_size(
            Pos2::new(rect.left() + 29.0, center_y),
            Vec2::splat(24.0),
        );
        widgets::brand_mark(&painter, brand, &theme, time);
        widgets::wordmark(&painter, Pos2::new(rect.left() + 48.0, center_y - 8.5), 13.5, &theme);

        let project = self
            .tree
            .root
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("workspace")
            .to_owned();
        let chip_font = theme.medium(10.5);
        let project_size = painter
            .layout_no_wrap(project.clone(), chip_font.clone(), Color32::WHITE)
            .size();
        let chip_w = (project_size.x + 30.0).clamp(90.0, 240.0);
        let chip = Rect::from_min_size(
            Pos2::new(rect.left() + 172.0, center_y - 11.0),
            Vec2::new(chip_w, 22.0),
        );
        painter.rect_filled(chip, 11.0, ca(Color32::WHITE, 10));
        painter.rect_stroke(
            chip,
            11.0,
            Stroke::new(1.0, theme.hairline),
            egui::StrokeKind::Inside,
        );
        let glyph = Rect::from_center_size(
            Pos2::new(chip.left() + 12.5, chip.center().y),
            Vec2::splat(11.0),
        );
        widgets::folder_glyph(&painter, glyph, true);
        painter.text(
            Pos2::new(chip.left() + 23.0, chip.center().y),
            Align2::LEFT_CENTER,
            project,
            chip_font,
            theme.text_dim,
        );

        let pill_w = (rect.width() * 0.30).clamp(340.0, 480.0);
        let pill_h = 30.0;
        let pill = Rect::from_center_size(
            Pos2::new(rect.center().x, center_y),
            Vec2::new(pill_w, pill_h),
        );
        let pill_response = ui.interact(pill, Id::new("arther-command-pill"), Sense::click());
        let pill_hover = ctx.animate_bool_with_time(
            Id::new("arther-command-pill").with("h"),
            pill_response.hovered(),
            0.16,
        );
        fx::glass(&painter, pill, pill_h * 0.5, &theme, 0.65);
        if pill_hover > 0.01 {
            fx::glow_rect(&painter, pill, pill_h * 0.5, theme.accent, 10.0, pill_hover * 0.6);
            painter.rect_stroke(
                pill,
                pill_h * 0.5,
                Stroke::new(1.0, ca(theme.accent, (90.0 * pill_hover) as u8)),
                egui::StrokeKind::Inside,
            );
        }
        let search_rect = Rect::from_center_size(
            Pos2::new(pill.left() + 17.0, pill.center().y),
            Vec2::splat(13.0),
        );
        widgets::icon(&painter, search_rect, Icon::Search, theme.text_muted);
        painter.text(
            pill.center() + Vec2::new(4.0, 0.5),
            Align2::CENTER_CENTER,
            "Search files, commands & symbols…",
            theme.medium(11.5),
            mix_color(theme.text_muted, theme.text_dim, pill_hover),
        );
        let keycap = Rect::from_min_size(
            Pos2::new(pill.right() - 60.0, pill.center().y - 9.0),
            Vec2::new(46.0, 18.0),
        );
        widgets::keycap(&painter, keycap, "Ctrl K", &theme, false);
        if pill_response.clicked() {
            self.open_palette(PaletteMode::Files, ctx);
        }

        let button_w = 40.0;
        let button_h = 28.0;
        let button_y = center_y - button_h * 0.5;
        let controls_left = rect.right() - button_w * 3.0;
        let mut x = controls_left - 14.0;

        x -= 34.0;
        let avatar = Rect::from_center_size(Pos2::new(x + 13.0, center_y), Vec2::splat(26.0));
        let avatar_response = ui.interact(avatar, Id::new("arther-avatar"), Sense::click());
        draw_avatar(&painter, avatar, &theme, time);
        if avatar_response.hovered() {
            widgets::tooltip_at(
                ctx,
                &theme,
                avatar,
                "ARTHER · Rust 2026 Edition — everything is live",
            );
        }

        x -= 12.0 + button_w;
        let bell = Rect::from_min_size(Pos2::new(x, button_y), Vec2::new(button_w, button_h));
        let bell_response = ui.interact(bell, Id::new("arther-bell"), Sense::click());
        let bell_hover = ctx
            .animate_bool_with_time(Id::new("arther-bell").with("h"), bell_response.hovered(), 0.13);
        if bell_hover > 0.01 {
            painter.rect_filled(bell, 7.0, ca(Color32::WHITE, (9.0 * bell_hover) as u8));
        }
        widgets::icon(
            &painter,
            bell,
            Icon::Bell,
            mix_color(theme.text_muted, theme.text, bell_hover),
        );
        if bell_response.clicked() {
            self.toast("You're all caught up — no notifications", Icon::Bell);
        }

        x -= 14.0;
        fx::fade_vline(&painter, x, rect.top() + 12.0, rect.bottom() - 12.0, theme.hairline);

        self.draw_window_buttons(ui, ctx, rect);
    }

    pub(crate) fn draw_window_buttons(&mut self, ui: &mut Ui, ctx: &Context, bar: Rect) {
        const BUTTON_W: f32 = 40.0;
        const BUTTON_H: f32 = 28.0;
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        let center_y = bar.center().y;
        let top = center_y - BUTTON_H * 0.5;
        let strip_left = bar.right() - BUTTON_W * 3.0;

        let fullscreen = ctx.input(|i| i.viewport().fullscreen).unwrap_or(false);
        let buttons: [(&str, Icon, Option<egui::ViewportCommand>); 3] = [
            ("min", Icon::Minimize, Some(egui::ViewportCommand::Minimized(true))),
            (
                "max",
                if fullscreen { Icon::Restore } else { Icon::Maximize },
                Some(egui::ViewportCommand::Fullscreen(!fullscreen)),
            ),
            ("close", Icon::Close, Some(egui::ViewportCommand::Close)),
        ];

        for (index, (kind, glyph, command)) in buttons.into_iter().enumerate() {
            let rect = Rect::from_min_size(
                Pos2::new(strip_left + index as f32 * BUTTON_W, top),
                Vec2::new(BUTTON_W, BUTTON_H),
            );
            let id = Id::new(("arther-window-button", kind));
            let response = ui.interact(rect, id, Sense::click());
            let hover = ctx.animate_bool_with_time(id.with("hover"), response.hovered(), 0.12);
            let is_close = kind == "close";

            if is_close {
                painter.rect_filled(rect, 0.0, ca(theme::c(0xE81123), (40.0 + 180.0 * hover) as u8));
            } else if hover > 0.01 {
                painter.rect_filled(rect, 0.0, ca(Color32::WHITE, (14.0 * hover) as u8));
            }

            let color = if is_close && hover > 0.01 {
                mix_color(theme.text_dim, Color32::WHITE, hover)
            } else {
                mix_color(theme.text_dim, theme.text, hover)
            };
            widgets::icon(&painter, Rect::from_center_size(rect.center(), Vec2::splat(15.0)), glyph, color);

            if response.clicked() {
                if let Some(command) = command {
                    ctx.send_viewport_cmd(command);
                }
            }
        }
    }

    pub(crate) fn draw_menubar(&mut self, ui: &mut Ui, ctx: &Context) {
        const LABELS: [&str; 8] = [
            "File", "Edit", "AI", "Mod", "View", "Projects", "Help", "Settings",
        ];
        const AI_INDEX: usize = 2;
        const MOD_INDEX: usize = 3;
        const SETTINGS_INDEX: usize = 7;
        let rect = ui.available_rect_before_wrap();
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        fx::vgrad(&painter, rect, theme::c(0x080C13), theme::c(0x060910));
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(rect.left(), rect.bottom() - 1.0), Vec2::new(rect.width(), 1.0)),
            0.0,
            theme.hairline,
        );

        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let pressed = ctx.input(|i| if i.pointer.primary_pressed() { i.pointer.interact_pos() } else { None });

        let mut label_rects = Vec::with_capacity(LABELS.len());
        let mut x = rect.left() + 6.0;
        for (index, label) in LABELS.iter().enumerate() {
            let text_w = painter
                .layout_no_wrap((*label).to_owned(), theme.medium(11.5), Color32::WHITE)
                .size()
                .x;
            let slot = Rect::from_min_size(Pos2::new(x, rect.top() + 2.0), Vec2::new(text_w + 20.0, rect.height() - 4.0));
            x += slot.width() + 2.0;
            let id = Id::new(("menu-label", index));
            ui.interact(slot, id, Sense::click());
            let hovered = pointer.is_some_and(|p| slot.contains(p));
            let is_open = self.open_menu == Some(index);
            let hover_t = ctx.animate_bool_with_time(id.with("h"), hovered || is_open, 0.12);
            let is_mod = index == MOD_INDEX;
            let mod_active = is_mod && self.mod_mode;
            let is_ai = index == AI_INDEX;
            let ai_active = is_ai && self.ai.open;
            let active = mod_active || ai_active;
            if hover_t > 0.01 || active {
                let alpha = if active { 28 } else { (16.0 * hover_t) as u8 };
                let fill = if active { ca(theme.accent, alpha) } else { ca(Color32::WHITE, alpha) };
                painter.rect_filled(slot, 6.0, fill);
            }
            let label_color = if active {
                theme.accent
            } else {
                mix_color(theme.text_dim, theme.text, hover_t)
            };
            painter.text(
                slot.center(),
                Align2::CENTER_CENTER,
                *label,
                theme.medium(11.5),
                label_color,
            );
            let is_direct = index == AI_INDEX || index == SETTINGS_INDEX;

            if hovered && self.open_menu.is_some() && !is_direct && !is_open {
                self.open_menu = Some(index);
            }
            if pressed.is_some_and(|p| slot.contains(p)) {
                if index == AI_INDEX {
                    self.ai.open = !self.ai.open;
                    self.open_menu = None;
                } else if index == SETTINGS_INDEX {
                    self.settings_open = !self.settings_open;
                    self.open_menu = None;
                } else {
                    self.open_menu = if is_open { None } else { Some(index) };
                }
            }
            label_rects.push(slot);
        }

        let on_label = pressed.is_some_and(|p| label_rects.iter().any(|r| r.contains(p)));
        let mut popup_rect: Option<Rect> = None;
        let mut command: Option<MenuCmd> = None;
        if let Some(index) = self
            .open_menu
            .filter(|&i| i != AI_INDEX && i != SETTINGS_INDEX && i < LABELS.len())
        {
            let items = self.menu_items(index);
            let anchor = label_rects[index];
            let width = 290.0;
            let row_h = 26.0;
            let size = Vec2::new(width, items.len() as f32 * row_h + 12.0);
            let pos = Pos2::new(anchor.left(), rect.bottom() + 4.0);
            let inner = egui::Area::new(Id::new("arther-menu-popup"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .show(ctx, |ui| {
                    let body = Rect::from_min_size(pos, size);
                    let p = ui.painter().clone();
                    p.rect_filled(body, 10.0, ca(theme::c(0x0B0F17), 252));
                    p.rect_stroke(body, 10.0, Stroke::new(1.0, theme.hairline_hi), egui::StrokeKind::Inside);

                    ui.interact(body, Id::new("arther-menu-body"), Sense::click());
                    let mut found = None;
                    for (k, item) in items.iter().enumerate() {
                        let row = Rect::from_min_size(
                            pos + Vec2::new(6.0, 6.0 + k as f32 * row_h),
                            Vec2::new(width - 12.0, row_h),
                        );
                        let id = Id::new(("menu-item", index, k));
                        ui.interact(row, id, Sense::click());
                        let hovered = pointer.is_some_and(|q| row.contains(q));
                        let t = ctx.animate_bool_with_time(id.with("h"), hovered, 0.10);
                        if t > 0.01 {
                            p.rect_filled(row, 6.0, ca(theme.accent, (34.0 * t) as u8));
                        }
                        p.text(
                            row.left_center() + Vec2::new(10.0, 0.0),
                            Align2::LEFT_CENTER,
                            &item.label,
                            theme.medium(11.0),
                            mix_color(theme.text_dim, theme.text, t),
                        );
                        if !item.shortcut.is_empty() {
                            p.text(
                                row.right_center() - Vec2::new(10.0, 0.0),
                                Align2::RIGHT_CENTER,
                                &item.shortcut,
                                theme.ui(9.5),
                                theme.text_muted,
                            );
                        }
                        if pressed.is_some_and(|q| row.contains(q)) {
                            found = Some(item.cmd);
                        }
                    }
                    (body, found)
                });
            let (body, found) = inner.inner;
            popup_rect = Some(body);
            command = found;
        }

        if let Some(p) = pressed {
            let inside_popup = popup_rect.is_some_and(|r| r.contains(p));
            if !on_label && !inside_popup {
                self.open_menu = None;
            }
        }
        if let Some(cmd) = command {
            self.open_menu = None;
            self.run_menu_cmd(cmd, ctx);
        }
    }

    pub(crate) fn draw_statusbar(&mut self, ui: &mut Ui) {
        let rect = ui.available_rect_before_wrap();
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        let time = self.time;

        fx::vgrad(&painter, rect, theme::c(0x080B12), theme::c(0x05070C));
        painter.rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 1.0)),
            0.0,
            theme.hairline,
        );
        let center_y = rect.center().y;
        let mut x = rect.left() + 14.0;

        let pulse = 0.62 + 0.38 * ((time as f32) * 1.7).sin();
        fx::circle_glow(&painter, Pos2::new(x + 5.0, center_y), 3.8, theme.accent, pulse);
        x += 16.0;

        painter.text(
            Pos2::new(x, center_y),
            Align2::LEFT_CENTER,
            "ARTHER",
            theme.semibold(9.5),
            theme.text_muted,
        );
        x += painter
            .layout_no_wrap("ARTHER".to_owned(), theme.semibold(9.5), Color32::WHITE)
            .size()
            .x
            + 18.0;

        if let Some(branch) = self.git_branch.clone() {
            let chip_rect = Rect::from_min_size(Pos2::new(x, center_y - 9.0), Vec2::new(0.0, 18.0));
            let text_width = painter
                .layout_no_wrap(branch.clone(), theme.medium(10.0), Color32::WHITE)
                .size()
                .x;
            let chip = Rect::from_min_size(chip_rect.min, Vec2::new(text_width + 30.0, 18.0));
            let response = ui.interact(chip, Id::new("status-branch"), Sense::click());
            let hover = ctx_of(ui)
                .animate_bool_with_time(Id::new("status-branch").with("h"), response.hovered(), 0.14);
            painter.rect_filled(chip, 9.0, ca(theme.accent, (14.0 + 18.0 * hover) as u8));
            painter.rect_stroke(
                chip,
                9.0,
                Stroke::new(1.0, ca(theme.accent, (34.0 + 40.0 * hover) as u8)),
                egui::StrokeKind::Inside,
            );
            let icon_rect = Rect::from_center_size(Pos2::new(chip.left() + 12.0, chip.center().y), Vec2::splat(11.0));
            widgets::icon(&painter, icon_rect, Icon::Branch, theme.accent);
            painter.text(
                Pos2::new(chip.left() + 22.0, chip.center().y),
                Align2::LEFT_CENTER,
                branch,
                theme.medium(10.0),
                mix_color(theme.text_dim, theme.text, hover),
            );
            if response.clicked() {
                self.sidebar_view = SidebarView::Scm;
                self.sidebar_open = true;
            }
            x += chip.width() + 14.0;
        }

        let (errors, warnings) = self
            .active_doc()
            .map(|doc| {
                let key = doc.version;
                if let Some(cached) = self.diag.get(&key) {
                    *cached
                } else {
                    (0, 0)
                }
            })
            .unwrap_or((0, 0));
        let diagnostics = [
            (Icon::Error, errors.to_string(), if errors > 0 { theme.error } else { theme.text_muted }),
            (Icon::Warning, warnings.to_string(), if warnings > 0 { theme.warning } else { theme.text_muted }),
        ];
        for (icon, text, color) in diagnostics {
            let icon_rect = Rect::from_center_size(Pos2::new(x + 6.0, center_y), Vec2::splat(11.0));
            widgets::icon(&painter, icon_rect, icon, color);
            let size = painter
                .layout_no_wrap(text.clone(), theme.ui(10.0), Color32::WHITE)
                .size()
                .x;
            painter.text(Pos2::new(x + 15.0, center_y), Align2::LEFT_CENTER, text, theme.ui(10.0), color);
            x += 15.0 + size + 14.0;
        }

        let mut right_x = rect.right() - 14.0;

        let right_items = |x: f32, text: String| -> f32 {
            let size = painter.layout_no_wrap(text.clone(), theme.ui(10.0), Color32::WHITE).size().x;
            painter.text(
                Pos2::new(x - size, center_y),
                Align2::LEFT_CENTER,
                text,
                theme.ui(10.0),
                theme.text_muted,
            );
            x - size - 16.0
        };
        right_x -= 14.0;
        fx::fade_vline(&painter, right_x, center_y - 7.0, center_y + 7.0, theme.hairline);
        right_x -= 14.0;
        right_x = right_items(right_x, active_language_label(self));
        right_x = right_items(right_x, "UTF-8".to_owned());
        right_x = right_items(right_x, format!("Spaces: {}", self.settings.tab_size));
        right_x = right_items(right_x, cursor_label(self));
        let _ = right_x;
    }

    pub(crate) fn draw_central(&mut self, ui: &mut Ui, ctx: &Context) {
        let rect = ui.available_rect_before_wrap();
        let painter = ui.painter().clone();
        let time = self.time;
        let dt = self.dt;

        let sidebar_target = if self.sidebar_open { self.settings.sidebar_width } else { 0.0 };
        let sidebar_w = self
            .sidebar_anim
            .to(sidebar_target)
            .update(dt)
            .clamp(0.0, 720.0);
        let sidebar_right = self.settings.sidebar_right;
        let terminal_top = self.settings.terminal_top;
        let term_target = if self.terminal_open { self.settings.terminal_height } else { 0.0 };
        let term_h = self
            .terminal_anim
            .to(term_target)
            .update(dt)

            .clamp(0.0, rect.height() * 0.7);

        let ai_target = if self.ai.open { AI_PANEL_W } else { 0.0 };
        let ai_w = self
            .ai_anim
            .to(ai_target)
            .update(dt)
            .clamp(0.0, rect.width() * 0.6);

        let work_right = rect.right() - ai_w;

        let activity = Rect::from_min_size(rect.left_top(), Vec2::new(ACTIVITY_W, rect.height()));
        self.draw_activity(ui, ctx, activity);

        let sidebar_x = if sidebar_right { work_right - sidebar_w } else { rect.left() + ACTIVITY_W };
        if sidebar_w > 24.0 {
            let sidebar = Rect::from_min_max(
                Pos2::new(sidebar_x, rect.top()),
                Pos2::new(sidebar_x + sidebar_w, rect.bottom()),
            );
            self.draw_sidebar(ui, ctx, sidebar);
            fx::fade_vline(
                &painter,
                if sidebar_right { sidebar.left() } else { sidebar.right() },
                rect.top(),
                rect.bottom(),
                ca(Color32::WHITE, 9),
            );
        }

        let content_x = if sidebar_right { rect.left() + ACTIVITY_W } else { sidebar_x + sidebar_w };
        let content_w = if sidebar_right { sidebar_x - content_x } else { work_right - content_x };
        let content_top = rect.top() + if terminal_top { term_h } else { 0.0 };
        let content_bottom = if terminal_top { rect.bottom() } else { rect.bottom() - term_h };

        let tabs = Rect::from_min_size(
            Pos2::new(content_x, content_top),
            Vec2::new(content_w, TABS_H),
        );
        self.draw_tabs(ui, ctx, tabs);
        let crumbs = Rect::from_min_size(
            Pos2::new(content_x, content_top + TABS_H),
            Vec2::new(content_w, CRUMBS_H),
        );
        self.draw_breadcrumbs(ui, crumbs);

        let editor_rect = Rect::from_min_size(
            Pos2::new(content_x, content_top + TABS_H + CRUMBS_H),
            Vec2::new(content_w, (content_bottom - content_top - TABS_H - CRUMBS_H).max(0.0)),
        );

        if self.tabs.is_empty() {
            self.draw_welcome(ui, ctx, editor_rect);
        } else {
            let index = self.tabs[self.active_tab];
            let editor_active = !self.palette.open && !self.settings_open && !self.find_open;
            editor::draw_editor(
                ui,
                &mut self.docs[index],
                &mut self.editor_cache,
                &self.theme,
                editor_rect,
                editor_active,
                self.settings.minimap,
                self.mod_mode,
            );
        }

        if self.find_open && !self.tabs.is_empty() {
            self.draw_find_bar(ui, ctx, editor_rect);
        }

        if term_h > 30.0 {
            let panel = if terminal_top {
                Rect::from_min_size(Pos2::new(content_x + 10.0, rect.top() + 4.0), Vec2::new(content_w - 20.0, term_h - 8.0))
            } else {
                Rect::from_min_size(Pos2::new(content_x + 10.0, content_bottom + 4.0), Vec2::new(content_w - 20.0, term_h - 8.0))
            };
            self.draw_terminal(ui, ctx, panel);

            let edge_y = if terminal_top { content_top } else { content_bottom };
            let handle = Rect::from_min_max(
                Pos2::new(content_x, edge_y - 4.0),
                Pos2::new(content_x + content_w, edge_y + 4.0),
            );
            let resp = ui.interact(handle, Id::new("terminal-resize"), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ctx.set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
            if resp.dragged() {
                let dy = resp.drag_delta().y;
                let delta = if terminal_top { dy } else { -dy };
                self.settings.terminal_height =
                    (self.settings.terminal_height + delta).clamp(90.0, rect.height() * 0.7);
            }
            if resp.drag_stopped() {
                self.settings.save();
            }
        }

        if sidebar_w > 24.0 {
            let edge_x = if sidebar_right { sidebar_x } else { sidebar_x + sidebar_w };
            let handle = Rect::from_min_max(
                Pos2::new(edge_x - 4.0, rect.top()),
                Pos2::new(edge_x + 4.0, rect.bottom()),
            );
            let resp = ui.interact(handle, Id::new("sidebar-resize"), Sense::drag());
            if resp.hovered() || resp.dragged() {
                ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if resp.dragged() {
                let dx = resp.drag_delta().x;
                let delta = if sidebar_right { -dx } else { dx };
                self.settings.sidebar_width = (self.settings.sidebar_width + delta).clamp(180.0, 520.0);
            }
            if resp.drag_stopped() {
                self.settings.save();
            }
        }

        if ai_w > 24.0 {
            let ai_rect = Rect::from_min_max(
                Pos2::new(work_right, rect.top()),
                Pos2::new(rect.right(), rect.bottom()),
            );
            let project_root = self.tree.root.clone();
            let theme = self.theme.clone();
            self.ai.draw(ui, &theme, ai_rect, project_root);
            fx::fade_vline(&painter, ai_rect.left(), rect.top(), rect.bottom(), ca(Color32::WHITE, 9));
        }

        if self.new_file_dialog.open {
            self.draw_new_file_dialog(ctx);
        }
        if self.clone_dialog.open {
            self.draw_clone_dialog(ctx);
        }
        if self.settings_anim.value > 0.02 || self.settings_open {
            self.draw_settings_sheet(ui, ctx, rect);
        }
        if self.closing.is_some() {
            self.draw_confirm_close(ui, rect);
        }
        self.draw_toast(ui, rect);

        let _ = time;
    }

    pub(crate) fn draw_activity(&mut self, ui: &mut Ui, ctx: &Context, rect: Rect) {
        let painter = ui.painter().clone();
        let theme = self.theme.clone();

        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.right() - 1.0, rect.top()),
                Vec2::new(1.0, rect.height()),
            ),
            0.0,
            theme.hairline,
        );

        let views = [
            (SidebarView::Explorer, Icon::Files, "Explorer", "Ctrl Shift E"),
            (SidebarView::Search, Icon::Search, "Search", "Ctrl Shift F"),
            (SidebarView::Scm, Icon::Branch, "Source Control", "Ctrl Shift G"),
            (
                SidebarView::Languages,
                Icon::Layers,
                "Languages & Toolchains",
                "Ctrl Shift X",
            ),
            (
                SidebarView::Insights,
                Icon::Eye,
                "Workspace Insights",
                "Ctrl Shift I",
            ),
        ];
        let start_y = rect.top() + 22.0;
        for (i, (view, glyph, name, hint)) in views.iter().enumerate() {
            let slot = Rect::from_center_size(
                Pos2::new(rect.center().x, start_y + i as f32 * 46.0),
                Vec2::splat(44.0),
            );
            let response = ui.interact(slot, Id::new(("activity-view", i)), Sense::click());
            let active = self.sidebar_view == *view && self.sidebar_open;
            let hover = ctx.animate_bool_with_time(
                response.id.with("h"),
                response.hovered(),
                0.14,
            );
            if active {
                painter.rect_filled(slot, 10.0, ca(theme.accent, 30));
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(rect.left() + 1.0, slot.center().y - 11.0),
                        Vec2::new(2.5, 22.0),
                    ),
                    1.5,
                    theme.accent,
                );
                fx::radial(
                    &painter,
                    slot.center(),
                    slot.width() * 0.75,
                    ca(theme.accent, 26),
                    Color32::TRANSPARENT,
                );
            } else if hover > 0.01 {
                painter.rect_filled(slot, 10.0, ca(Color32::WHITE, (9.0 * hover) as u8));
            }
            let color = if active {
                theme.accent
            } else {
                mix_color(theme.text_muted, theme.text, hover)
            };
            widgets::icon(&painter, slot.shrink(11.0), *glyph, color);
            if response.clicked() {
                if self.sidebar_view == *view {
                    self.sidebar_open = !self.sidebar_open;
                } else {
                    self.sidebar_view = *view;
                    self.sidebar_open = true;
                }
            }
            if response.hovered() {
                let tip = format!("{name}   ·   {hint}");
                widgets::tooltip_at(ctx, &theme, slot, &tip);
            }
        }

        let gear = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 28.0),
            Vec2::splat(44.0),
        );
        let response = ui.interact(gear, Id::new("activity-settings"), Sense::click());
        let active = self.settings_open;
        let hover = ctx.animate_bool_with_time(
            Id::new("activity-settings").with("h"),
            response.hovered(),
            0.14,
        );
        if active || hover > 0.01 {
            painter.rect_filled(
                gear,
                10.0,
                if active {
                    ca(theme.accent, 26)
                } else {
                    ca(Color32::WHITE, (9.0 * hover) as u8)
                },
            );
        }
        widgets::icon(
            &painter,
            gear.shrink(11.0),
            Icon::Sliders,
            if active {
                theme.accent
            } else {
                mix_color(theme.text_muted, theme.text, hover)
            },
        );
        if response.clicked() {
            self.settings_open = !self.settings_open;
        }
        if response.hovered() {
            widgets::tooltip_at(ctx, &theme, gear, "Preferences   ·   Ctrl ,");
        }
    }
}
