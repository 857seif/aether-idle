use super::*;

impl App {
    pub(crate) fn draw_welcome(&mut self, ui: &mut Ui, ctx: &Context, rect: Rect) {
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        let time = self.time;
        let cx = rect.center().x;

        let s = ((rect.height() - 48.0) / 418.0).clamp(0.5, 1.0);
        let base = rect.top() + (rect.height() - 418.0 * s) * 0.5 + 44.0 * s;

        fx::radial(
            &painter,
            Pos2::new(cx, base),
            150.0,
            ca(theme.accent, 36),
            Color32::TRANSPARENT,
        );
        fx::radial(
            &painter,
            Pos2::new(cx + 80.0, base + 60.0 * s),
            120.0,
            ca(theme.iris, 26),
            Color32::TRANSPARENT,
        );

        let brand = Rect::from_center_size(Pos2::new(cx, base), Vec2::splat(88.0 * s));
        widgets::brand_mark(&painter, brand, &theme, time);
        widgets::wordmark(
            &painter,
            Pos2::new(cx - 92.0, base + 108.0 * s - 42.0),
            25.0,
            &theme,
        );
        painter.text(
            Pos2::new(cx, base + 108.0 * s),
            Align2::CENTER_CENTER,
            "The editor, elevated.",
            theme.medium(14.0),
            theme.text,
        );
        painter.text(
            Pos2::new(cx, base + 132.0 * s),
            Align2::CENTER_CENTER,
            "GPU-accelerated rendering  ·  hand-tuned syntax  ·  pure Rust",
            theme.ui(10.5),
            theme.text_muted,
        );

        let bar = Rect::from_min_size(Pos2::new(cx - 180.0, base + 158.0 * s), Vec2::new(360.0, 38.0));
        let builder = egui::UiBuilder::new()
            .max_rect(bar)
            .layout(egui::Layout::left_to_right(egui::Align::Center));
        let mut child = ui.new_child(builder);
        if widgets::soft_button(
            &mut child,
            &theme,
            "Open Folder",
            Some(Icon::Folder),
            widgets::ButtonKind::Primary,
            36.0,
        )
        .clicked()
        {
            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                self.open_workspace(path, true);
            }
        }
        child.add_space(10.0);
        if widgets::soft_button(
            &mut child,
            &theme,
            "New File",
            Some(Icon::Plus),
            widgets::ButtonKind::Secondary,
            36.0,
        )
        .clicked()
        {
            self.new_file();
        }

        let foot_y = base + 236.0 * s;
        let shortcuts = [
            ("Ctrl", "P", "Quick open"),
            ("Ctrl", "Shift P", "Command palette"),
            ("Ctrl", "`", "Terminal"),
            ("Ctrl", "B", "Toggle sidebar"),
            ("Ctrl", "S", "Save"),
            ("Ctrl", "M", "Minimap"),
        ];
        for (i, (k1, k2, label)) in shortcuts.iter().enumerate() {
            let y = foot_y + (i % 3) as f32 * 30.0 * s;
            let x = cx - 300.0 + (i / 3) as f32 * 190.0;
            let cap_w = 34.0 + (if k2.len() > 1 { k2.len() as f32 * 5.5 } else { 0.0 });
            let keycap = Rect::from_min_size(Pos2::new(x, y), Vec2::new(cap_w, 20.0));
            widgets::keycap(&painter, keycap, k2, &theme, true);
            painter.text(
                Pos2::new(keycap.right() + 8.0, y + 10.0),
                Align2::LEFT_CENTER,
                *label,
                theme.ui(10.0),
                theme.text_muted,
            );
            let _ = k1;
        }

        if !self.recent.is_empty() {
            let x = cx + 62.0;
            painter.text(
                Pos2::new(x, foot_y + 8.0 * s),
                Align2::LEFT_CENTER,
                "RECENT",
                theme.semibold(9.0),
                theme.text_faint,
            );
            let recent: Vec<PathBuf> = self.recent.iter().take(4).cloned().collect();
            for (i, path) in recent.iter().enumerate() {
                let y = foot_y + 30.0 * s + i as f32 * 28.0 * s;
                let slot = Rect::from_min_size(Pos2::new(x, y), Vec2::new(210.0, 24.0));
                let response = ui.interact(slot, Id::new(("welcome-recent", i)), Sense::click());
                let hover = ctx.animate_bool_with_time(
                    response.id.with("h"),
                    response.hovered(),
                    0.12,
                );
                painter.rect_filled(slot, 7.0, ca(Color32::WHITE, (9.0 * hover) as u8));
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
                    .to_owned();
                widgets::file_glyph(
                    &painter,
                    Rect::from_center_size(Pos2::new(slot.left() + 14.0, slot.center().y), Vec2::splat(15.0)),
                    Language::from_path(path),
                    false,
                );
                painter.text(
                    Pos2::new(slot.left() + 27.0, slot.center().y + 0.5),
                    Align2::LEFT_CENTER,
                    &name,
                    theme.medium(10.5),
                    theme.text_dim,
                );
                if response.clicked() {
                    self.open_file(path, None, true);
                }
            }
        }

        painter.text(
            Pos2::new(cx, rect.bottom() - 22.0),
            Align2::CENTER_CENTER,
            &format!("ARTHER LABS   ·   v{VERSION}"),
            theme.semibold(8.0),
            theme.text_faint,
        );
    }
}
