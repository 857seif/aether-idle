use super::*;

impl App {
    pub(crate) fn draw_settings_sheet(&mut self, ui: &mut Ui, ctx: &Context, rect: Rect) {
        self.settings_anim.to(if self.settings_open { 1.0 } else { 0.0 });
        let slide_t = fx::ease_out_cubic(self.settings_anim.update(self.dt));
        if slide_t <= 0.01 && !self.settings_open {
            return;
        }
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        let full_clip = ui.clip_rect();

        let width = 440.0f32.min(rect.width() * 0.72);
        let slide = (1.0 - slide_t) * (width + 40.0);
        let sheet = Rect::from_min_size(
            Pos2::new(rect.right() - width + slide, rect.top()),
            Vec2::new(width, rect.height()),
        );

        let scrim_rect = Rect::from_min_max(rect.left_top(), Pos2::new(sheet.left(), rect.bottom()));
        let _scrim = ui.interact(scrim_rect, Id::new("settings-scrim"), Sense::click());
        fx::scrim(&painter, scrim_rect, (128.0 * slide_t) as u8, rect.center());
        if pressed_at(ctx, scrim_rect, rect) && self.settings_open {
            self.settings_open = false;
        }

        fx::glass(&painter, sheet, 0.0, &theme, 1.0);
        painter.rect_filled(
            Rect::from_min_size(sheet.left_top(), Vec2::new(1.0, sheet.height())),
            0.0,
            ca(theme.accent, 46),
        );
        ui.set_clip_rect(sheet);

        let over_sheet = ctx.input(|i| i.pointer.interact_pos().is_some_and(|p| sheet.contains(p)));
        if over_sheet {
            let dy = ctx.input(|i| i.smooth_scroll_delta.y);
            self.settings_scroll -= dy;
        }
        let max_scroll = (self.settings_content_h - sheet.height() + 140.0).max(0.0);
        self.settings_scroll = self.settings_scroll.clamp(0.0, max_scroll);

        let pad = 26.0;
        let left = sheet.left() + pad;
        let right = sheet.right() - pad;
        let mut y = sheet.top() + 24.0;

        painter.text(
            Pos2::new(left, y),
            Align2::LEFT_CENTER,
            "PREFERENCES",
            theme.semibold(9.0),
            theme.text_muted,
        );
        let close = Rect::from_center_size(Pos2::new(right - 12.0, y), Vec2::splat(24.0));
        let response = ui.interact(close, Id::new("settings-close"), Sense::click());
        let hover = ctx.animate_bool_with_time(
            Id::new("settings-close").with("h"),
            response.hovered(),
            0.12,
        );
        if hover > 0.01 {
            painter.rect_filled(close, 7.0, ca(Color32::WHITE, (10.0 * hover) as u8));
        }
        widgets::icon(
            &painter,
            close.shrink(5.0),
            Icon::Close,
            mix_color(theme.text_muted, theme.text, hover),
        );
        if pressed_at(ctx, close, sheet) {
            self.settings_open = false;
        }
        y += 28.0;
        painter.text(
            Pos2::new(left, y),
            Align2::LEFT_TOP,
            "Every detail,\nhand-tuned.",
            theme.display(23.0),
            theme.text,
        );
        y += 68.0;

        y -= self.settings_scroll;
        let body = Rect::from_min_max(Pos2::new(sheet.left(), sheet.top() + 118.0), sheet.right_bottom());
        ui.set_clip_rect(body);
        let painter = ui.painter().clone();
        let content_top = y;

        y = section_header(&painter, &theme, left, right, y, "APPEARANCE") + 16.0;

        let swatch = 30.0;
        let gap = 18.0;
        for (i, accent) in Accent::ALL.iter().enumerate() {
            let col = (i % 5) as f32;
            let row = (i / 5) as f32;
            let slot = Rect::from_min_size(
                Pos2::new(left + col * (swatch + gap), y + row * 56.0),
                Vec2::splat(swatch),
            );
            let response = ui.interact(slot, Id::new(("accent-swatch", i)), Sense::click());
            let selected = self.settings.accent == *accent;
            let hover = ctx.animate_bool_with_time(response.id.with("h"), response.hovered(), 0.12);
            widgets::accent_swatch(&painter, slot, *accent, selected, hover);
            painter.text(
                Pos2::new(slot.center().x, slot.bottom() + 3.0),
                Align2::CENTER_TOP,
                accent.label(),
                theme.ui(8.0),
                if selected { theme.text_dim } else { theme.text_faint },
            );
            if pressed_at(ctx, slot, sheet) {
                self.settings.accent = *accent;
                self.apply_settings();
            }
        }
        let rows = Accent::ALL.len().div_ceil(5) as f32;
        y += rows * 56.0 + 4.0;

        y = setting_toggle(ui, &painter, &theme, sheet, y, "Ambient particles", "Dust motes drifting through the aurora", &mut self.settings.particles);
        y = setting_toggle(ui, &painter, &theme, sheet, y, "Cinematic animations", "Physical motion, springs and glow", &mut self.settings.animations);
        y = setting_toggle(ui, &painter, &theme, sheet, y, "Minimap", "A syntax overview along the right edge", &mut self.settings.minimap);

        y += 14.0;
        y = section_header(&painter, &theme, left, right, y, "LAYOUT") + 14.0;
        let layout_before = (self.settings.sidebar_right, self.settings.terminal_top);
        y = setting_toggle(ui, &painter, &theme, sheet, y, "Explorer on the right", "Dock the file tree on the right edge", &mut self.settings.sidebar_right);
        y = setting_toggle(ui, &painter, &theme, sheet, y, "Terminal on top", "Dock the terminal above the editor", &mut self.settings.terminal_top);
        if layout_before != (self.settings.sidebar_right, self.settings.terminal_top) {
            self.settings.save();
        }
        painter.text(Pos2::new(left, y - 6.0), Align2::LEFT_TOP, "Drag the panel edges to resize them.", theme.ui(9.5), theme.text_muted);
        y += 18.0;

        y += 14.0;
        y = section_header(&painter, &theme, left, right, y, "EDITOR") + 14.0;
        painter.text(Pos2::new(left, y), Align2::LEFT_TOP, "Editor font", theme.medium(12.0), theme.text);
        painter.text(Pos2::new(left, y + 15.0), Align2::LEFT_TOP, "JetBrains Mono · hand-tuned syntax", theme.ui(9.5), theme.text_muted);
        let stepper_y = y;
        let minus = Rect::from_min_size(Pos2::new(right - 108.0, stepper_y), Vec2::new(28.0, 26.0));
        let plus = Rect::from_min_size(Pos2::new(right - 28.0, stepper_y), Vec2::new(28.0, 26.0));
        let label = Rect::from_min_size(Pos2::new(right - 76.0, stepper_y), Vec2::new(44.0, 26.0));
        let minus_res = ui.interact(minus, Id::new("font-minus"), Sense::click());
        let plus_res = ui.interact(plus, Id::new("font-plus"), Sense::click());
        for (rect, response) in [(minus, &minus_res), (plus, &plus_res)] {
            let hover = ctx.animate_bool_with_time(response.id.with("h"), response.hovered(), 0.12);
            painter.rect_filled(rect, 7.0, ca(Color32::WHITE, (8.0 + 8.0 * hover) as u8));
            painter.rect_stroke(rect, 7.0, Stroke::new(1.0, theme.hairline), egui::StrokeKind::Inside);
        }
        widgets::icon(&painter, minus.shrink(7.0), Icon::Minus, mix_color(theme.text_muted, theme.text, minus_res.hovered() as i32 as f32));
        widgets::icon(&painter, plus.shrink(7.0), Icon::Plus, mix_color(theme.text_muted, theme.text, plus_res.hovered() as i32 as f32));
        painter.text(
            label.center(),
            Align2::CENTER_CENTER,
            format!("{:.1}px", self.settings.mono_size),
            theme.medium(11.0),
            theme.text,
        );
        if pressed_at(ctx, minus, sheet) {
            self.settings.mono_size = (self.settings.mono_size - 1.0).max(10.0);
            self.apply_settings();
        }
        if pressed_at(ctx, plus, sheet) {
            self.settings.mono_size = (self.settings.mono_size + 1.0).min(22.0);
            self.apply_settings();
        }
        y += 40.0;

        painter.text(Pos2::new(left, y), Align2::LEFT_TOP, "Indent width", theme.medium(12.0), theme.text);
        painter.text(Pos2::new(left, y + 15.0), Align2::LEFT_TOP, "Spaces per level", theme.ui(9.5), theme.text_muted);
        let indent_options = [("2", 2u8), ("4", 4), ("8", 8)];
        let mut ix = right - 28.0;
        for (label_text, value) in indent_options.iter().rev() {
            let chip = Rect::from_min_size(Pos2::new(ix - 34.0, y), Vec2::new(34.0, 26.0));
            let _response = ui.interact(chip, Id::new(("indent", value)), Sense::click());
            let selected = self.settings.tab_size == *value;
            painter.rect_filled(
                chip,
                7.0,
                if selected { ca(theme.accent, 44) } else { ca(Color32::WHITE, 9) },
            );
            painter.rect_stroke(
                chip,
                7.0,
                Stroke::new(1.0, if selected { ca(theme.accent, 110) } else { theme.hairline }),
                egui::StrokeKind::Inside,
            );
            painter.text(
                chip.center(),
                Align2::CENTER_CENTER,
                *label_text,
                theme.medium(11.0),
                if selected { mix_color(theme.accent, Color32::WHITE, 0.2) } else { theme.text_muted },
            );
            if pressed_at(ctx, chip, sheet) {
                self.settings.tab_size = *value;
                self.apply_settings();
            }
            ix -= 42.0;
        }
        y += 40.0;

        y += 14.0;
        y = section_header(&painter, &theme, left, right, y, "TERMINAL") + 14.0;
        painter.text(Pos2::new(left, y), Align2::LEFT_TOP, "Default shell", theme.medium(12.0), theme.text);
        painter.text(Pos2::new(left, y + 15.0), Align2::LEFT_TOP, "A persistent session, streamed live", theme.ui(9.5), theme.text_muted);
        let shell_options = crate::terminal::ShellKind::ALL;
        let mut sx = right - 8.0;
        for kind in shell_options.iter().rev() {
            let text = kind.label().to_owned();
            let width = painter.layout_no_wrap(text.clone(), theme.medium(10.0), Color32::WHITE).size().x + 22.0;
            let chip = Rect::from_min_size(Pos2::new(sx - width, y), Vec2::new(width, 26.0));
            let _response = ui.interact(chip, Id::new(("shell", *kind as u8)), Sense::click());
            let selected = self.terminal.kind == *kind;
            painter.rect_filled(
                chip,
                7.0,
                if selected { ca(theme.accent, 44) } else { ca(Color32::WHITE, 9) },
            );
            painter.rect_stroke(
                chip,
                7.0,
                Stroke::new(1.0, if selected { ca(theme.accent, 110) } else { theme.hairline }),
                egui::StrokeKind::Inside,
            );
            painter.text(
                chip.center(),
                Align2::CENTER_CENTER,
                text,
                theme.medium(10.0),
                if selected { mix_color(theme.accent, Color32::WHITE, 0.2) } else { theme.text_muted },
            );
            if pressed_at(ctx, chip, sheet) {
                self.terminal.kind = *kind;
                self.settings.set_shell(*kind);
                self.settings.save();
                self.terminal.restart();
                self.toast(format!("Shell set to {}", kind.label()), Icon::Terminal);
            }
            sx -= width + 8.0;
        }
        y += 44.0;

        y = section_header(&painter, &theme, left, right, y, "ABOUT") + 14.0;
        let card = Rect::from_min_size(Pos2::new(left, y), Vec2::new(right - left, 84.0));
        fx::glass(&painter, card, 12.0, &theme, 0.92);
        let mark = Rect::from_center_size(Pos2::new(card.left() + 38.0, card.center().y), Vec2::splat(46.0));
        widgets::brand_mark(&painter, mark, &theme, self.time);
        painter.text(
            Pos2::new(card.left() + 74.0, card.top() + 18.0),
            Align2::LEFT_TOP,
            "ARther",
            theme.semibold(15.0),
            theme.text,
        );
        painter.text(
            Pos2::new(card.left() + 74.0, card.top() + 38.0),
            Align2::LEFT_TOP,
            format!("v{} · build 2026.11 · pure Rust", VERSION),
            theme.ui(9.5),
            theme.text_muted,
        );
        painter.text(
            Pos2::new(card.left() + 74.0, card.top() + 55.0),
            Align2::LEFT_TOP,
            "GPU glow renderer · no web views",
            theme.ui(9.0),
            theme.text_faint,
        );
        y += 84.0 + 18.0;

        fx::hgrad(
            &painter,
            Rect::from_min_size(Pos2::new(left, y), Vec2::new(right - left, 1.0)),
            ca(Color32::WHITE, 18),
            Color32::TRANSPARENT,
        );
        y += 14.0;
        painter.text(Pos2::new(left, y), Align2::LEFT_CENTER, "ARTHER LABS", theme.semibold(8.5), theme.text_faint);
        painter.text(
            Pos2::new(right, y),
            Align2::RIGHT_CENTER,
            "crafted in rust",
            theme.mono_italic(10.0),
            theme.text_faint,
        );

        ui.set_clip_rect(full_clip);

        self.settings_content_h = y - content_top + 40.0;
    }
}
