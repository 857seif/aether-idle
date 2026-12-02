use super::*;

impl App {
    pub(crate) fn draw_tabs(&mut self, ui: &mut Ui, ctx: &Context, rect: Rect) {
        let painter = ui.painter().clone();
        let theme = self.theme.clone();

        fx::vgrad(&painter, rect, theme::c(0x0A0E16), theme::c(0x080B12));
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left(), rect.bottom() - 1.0),
                Vec2::new(rect.width(), 1.0),
            ),
            0.0,
            theme.hairline,
        );

        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let hovered = pointer.map(|p| rect.contains(p)).unwrap_or(false);
        if hovered {
            let dy = ctx.input(|i| i.smooth_scroll_delta.y);
            self.tab_scroll = (self.tab_scroll - dy).max(0.0);
        }

        let font = theme.medium(11.5);
        let tab_indices: Vec<usize> = self.tabs.clone();
        let widths: Vec<f32> = tab_indices
            .iter()
            .map(|&index| {
                painter
                    .layout_no_wrap(
                        self.docs[index].name.clone(),
                        font.clone(),
                        Color32::WHITE,
                    )
                    .size()
                    .x
                    + 64.0
            })
            .collect();
        let total: f32 = widths.iter().sum();
        let reserved_right = 118.0;
        let view_w = (rect.width() - reserved_right).max(0.0);
        let max_scroll = (total - view_w).max(0.0);
        if self.tab_scroll > max_scroll {
            self.tab_scroll = max_scroll;
        }

        let full_clip = ui.clip_rect();
        ui.set_clip_rect(Rect::from_min_max(
            rect.left_top(),
            Pos2::new(rect.right() - reserved_right, rect.bottom()),
        ));

        let mut x = rect.left() - self.tab_scroll;
        for (i, &doc_index) in tab_indices.iter().enumerate() {
            let width = widths[i];
            let tab_rect = Rect::from_min_size(
                Pos2::new(x, rect.top()),
                Vec2::new(width, TABS_H - 1.0),
            );
            x += width;
            if tab_rect.right() < rect.left() || tab_rect.left() > rect.right() - reserved_right {
                continue;
            }

            let is_active = i == self.active_tab;
            let (name, lang, dirty) = {
                let doc = &self.docs[doc_index];
                (doc.name.clone(), doc.lang, doc.dirty)
            };
            let id = Id::new(("arther-tab", i));
            let response = ui.interact(tab_rect, id, Sense::click_and_drag());
            let hover_t = ctx.animate_bool_with_time(
                id.with("h"),
                response.hovered(),
                0.13,
            );

            if is_active {
                fx::vgrad(
                    &painter,
                    Rect::from_min_size(tab_rect.left_top(), Vec2::new(width, TABS_H * 0.72)),
                    ca(theme.accent, 32),
                    Color32::TRANSPARENT,
                );
                painter.rect_filled(
                    tab_rect,
                    0.0,
                    ca(Color32::WHITE, 5),
                );
                fx::accent_line(
                    &painter,
                    Rect::from_min_size(tab_rect.left_top(), Vec2::new(width, 2.0)),
                    theme.accent,
                );
            } else if hover_t > 0.01 {
                painter.rect_filled(
                    tab_rect,
                    0.0,
                    ca(Color32::WHITE, (9.0 * hover_t) as u8),
                );
            }

            let glyph_rect = Rect::from_center_size(
                Pos2::new(tab_rect.left() + 17.0, rect.center().y),
                Vec2::splat(15.0),
            );
            widgets::file_glyph(
                &painter,
                glyph_rect,
                lang,
                !is_active && hover_t < 0.5,
            );
            painter.text(
                Pos2::new(tab_rect.left() + 30.0, rect.center().y + 0.5),
                Align2::LEFT_CENTER,
                &name,
                font.clone(),
                if is_active {
                    theme.text
                } else {
                    mix_color(theme.text_muted, theme.text, hover_t)
                },
            );

            let close_slot = Rect::from_center_size(
                Pos2::new(tab_rect.right() - 16.0, rect.center().y),
                Vec2::splat(20.0),
            );
            let close_response = ui.interact(close_slot, id.with("close"), Sense::click());
            let close_hover = ctx.animate_bool_with_time(
                close_response.id.with("h"),
                close_response.hovered(),
                0.12,
            );
            if dirty && close_hover < 0.01 {
                painter.circle_filled(close_slot.center(), 3.5, theme.accent);
            } else {
                if close_hover > 0.01 {
                    painter.rect_filled(close_slot, 5.0, ca(Color32::WHITE, (24.0 * close_hover) as u8));
                }
                let base = if is_active { 0.85 } else { 0.45 + 0.25 * hover_t };
                let strength = (base + 0.15 * close_hover).min(1.0);
                widgets::icon(
                    &painter,
                    close_slot.shrink(5.0),
                    Icon::Close,
                    mix_color(theme.text_muted, theme.text, strength),
                );
            }
            if pressed_at(ctx, close_slot, rect) {

                self.request_close_tab(i);
                break;
            }

            if response.clicked() {
                self.active_tab = i;
            }
            if response.middle_clicked() {
                self.request_close_tab(i);
            }
            response.context_menu(|ui| {
                if ui
                    .button(egui::RichText::new("Close").font(theme.medium(11.0)))
                    .clicked()
                {
                    self.request_close_tab(i);
                    ui.close();
                }
                if ui
                    .button(egui::RichText::new("Close others").font(theme.medium(11.0)))
                    .clicked()
                {
                    let keep = i;
                    let mut tab = 0;
                    while tab < self.tabs.len() {
                        if tab != keep {
                            self.request_close_tab(tab);
                            if tab >= self.tabs.len() {
                                break;
                            }
                        } else {
                            tab += 1;
                        }
                    }
                    ui.close();
                }
                if let Some(path) = self.active_path() {
                    if ui
                        .button(egui::RichText::new("Copy path").font(theme.medium(11.0)))
                        .clicked()
                    {
                        ctx.copy_text(path.display().to_string());
                        ui.close();
                    }
                }
                if ui
                    .button(egui::RichText::new("Reveal in Explorer").font(theme.medium(11.0)))
                    .clicked()
                {
                    if let Some(path) = self.active_path() {
                        platform::reveal(&path);
                    }
                    ui.close();
                }
            });

            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(tab_rect.right() - 1.0, rect.top() + 11.0),
                    Vec2::new(1.0, TABS_H - 22.0),
                ),
                0.0,
                theme.hairline,
            );
        }

        if self.tab_scroll > 1.0 {
            fx::hgrad(
                &painter,
                Rect::from_min_size(rect.left_top(), Vec2::new(48.0, rect.height())),
                ca(Color32::BLACK, 110),
                Color32::TRANSPARENT,
            );
        }
        ui.set_clip_rect(full_clip);

        let mut cx = rect.right() - 8.0;
        let controls = [
            (Icon::Plus, "New file   ·   Ctrl N", 0),
            (Icon::Terminal, "Toggle terminal   ·   Ctrl `", 1),
            (Icon::More, "Tab actions", 2),
        ];
        for (glyph, tip, id) in controls {
            cx -= 30.0;
            let slot = Rect::from_center_size(
                Pos2::new(cx + 10.0, rect.center().y),
                Vec2::splat(24.0),
            );
            let response = ui.interact(slot, Id::new(("tabbar-btn", id)), Sense::click());
            let hover = ctx.animate_bool_with_time(
                response.id.with("h"),
                response.hovered(),
                0.13,
            );
            if hover > 0.01 {
                painter.rect_filled(slot, 7.0, ca(Color32::WHITE, (10.0 * hover) as u8));
            }
            let color = if id == 1 && self.terminal_open {
                theme.accent
            } else {
                mix_color(theme.text_muted, theme.text, hover)
            };
            widgets::icon(&painter, slot.shrink(4.0), glyph, color);
            if response.hovered() {
                widgets::tooltip_at(ctx, &theme, slot, tip);
            }
            if response.clicked() {
                match id {
                    0 => self.new_file(),
                    1 => self.toggle_terminal(),
                    _ => {}
                }
            }
            if id == 2 {
                response.context_menu(|ui| {
                    if ui
                        .button(egui::RichText::new("Close all tabs").font(theme.medium(11.0)))
                        .clicked()
                    {
                        self.palette_action(Action::CloseAllTabs, ctx);
                        ui.close();
                    }
                    if let Some(path) = self.active_path() {
                        if ui
                            .button(egui::RichText::new("Copy active path").font(theme.medium(11.0)))
                            .clicked()
                        {
                            ctx.copy_text(path.display().to_string());
                            ui.close();
                        }
                    }
                    if ui
                        .button(egui::RichText::new("Open folder…").font(theme.medium(11.0)))
                        .clicked()
                    {
                        self.palette_action(Action::OpenFolder, ctx);
                        ui.close();
                    }
                });
            }
        }
    }

    pub(crate) fn draw_breadcrumbs(&mut self, ui: &mut Ui, rect: Rect) {
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        fx::vgrad(&painter, rect, theme::c(0x080B11), theme::c(0x060910));
        let cy = rect.center().y;
        let Some(doc) = self.active_doc() else {
            return;
        };

        let mut segments: Vec<String> = Vec::new();
        if let (Some(root), Some(path)) = (&self.tree.root, &doc.path) {
            if let Ok(relative) = path.strip_prefix(root) {
                if let Some(parent) = relative.parent() {
                    for component in parent.components() {
                        segments.push(component.as_os_str().to_string_lossy().to_string());
                    }
                }
            }
        }
        segments.push(doc.name.clone());

        let mut x = rect.left() + 12.0;
        for (index, segment) in segments.iter().enumerate() {
            let last = index + 1 == segments.len();
            let font = if last {
                theme.medium(10.5)
            } else {
                theme.ui(10.0)
            };
            let color = if last { theme.text } else { theme.text_muted };
            let size = painter
                .layout_no_wrap(segment.clone(), font.clone(), Color32::WHITE)
                .size()
                .x;
            painter.text(Pos2::new(x, cy), Align2::LEFT_CENTER, segment, font, color);
            x += size;
            if !last {
                let glyph = Rect::from_center_size(Pos2::new(x + 10.0, cy), Vec2::splat(9.0));
                widgets::icon(&painter, glyph, Icon::ChevronRight, theme.text_faint);
                x += 21.0;
            }
        }

        let mut right_x = rect.right() - 12.0;
        let chips = [doc.lang.label().to_owned(), format!("{} lines", doc.line_count()), format!("Spaces: {}", self.settings.tab_size)];
        for (i, text) in chips.iter().enumerate() {
            right_x = draw_right_chip(&painter, &theme, right_x, cy, text, if i == 0 { Some(theme.accent) } else { None });
        }
        let _ = right_x;
    }
}
