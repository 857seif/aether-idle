use super::*;

impl App {
    pub(crate) fn draw_terminal(&mut self, ui: &mut Ui, ctx: &Context, rect: Rect) {
        let theme = self.theme.clone();
        let painter = ui.painter().clone();
        let time = self.time;

        fx::shadow(&painter, rect, 12.0, 0.5);
        fx::glass(&painter, rect, 12.0, &theme, 0.98);

        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left() + 16.0, rect.top()),
                Vec2::new(rect.width() - 32.0, 1.0),
            ),
            0.0,
            ca(theme.accent, 66),
        );

        let header_h = 30.0;
        let cy = rect.top() + header_h * 0.5;
        let mut tx = rect.left() + 16.0;

        let label = "TERMINAL";
        let size = painter
            .layout_no_wrap(label.to_owned(), theme.semibold(9.5), Color32::WHITE)
            .size();
        painter.text(
            Pos2::new(tx, cy),
            Align2::LEFT_CENTER,
            label,
            theme.semibold(9.5),
            theme.accent,
        );
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(tx, rect.top() + header_h - 2.0),
                Vec2::new(size.x, 2.0),
            ),
            1.0,
            ca(theme.accent, 180),
        );
        tx += size.x + 18.0;

        for ghost in ["OUTPUT", "PROBLEMS"] {
            let size = painter
                .layout_no_wrap(ghost.to_owned(), theme.semibold(9.5), Color32::WHITE)
                .size();
            let slot = Rect::from_min_size(Pos2::new(tx, rect.top()), Vec2::new(size.x, header_h));
            let response = ui.interact(slot, Id::new(("terminal-tab", ghost)), Sense::click());
            let hover = ctx.animate_bool_with_time(
                response.id.with("h"),
                response.hovered(),
                0.12,
            );
            painter.text(
                Pos2::new(tx, cy),
                Align2::LEFT_CENTER,
                ghost,
                theme.semibold(9.5),
                mix_color(theme.text_faint, theme.text_dim, hover),
            );
            if response.clicked() {
                let message = match ghost {
                    "OUTPUT" => "Output buffer is empty — run a command",
                    _ => "No problems detected",
                };
                self.toast(message, Icon::Sparkle);
            }
            tx += size.x + 18.0;
        }

        let mut rx = rect.right() - 14.0;
        let collapse_slot = Rect::from_center_size(Pos2::new(rx - 11.0, cy), Vec2::splat(22.0));
        let collapse_response = ui.interact(collapse_slot, Id::new("terminal-collapse"), Sense::click());
        let collapse_hover = ctx.animate_bool_with_time(
            Id::new("terminal-collapse").with("h"),
            collapse_response.hovered(),
            0.12,
        );
        if collapse_hover > 0.01 {
            painter.rect_filled(collapse_slot, 6.0, ca(Color32::WHITE, (10.0 * collapse_hover) as u8));
        }
        widgets::icon(&painter, collapse_slot, Icon::ChevronDown, mix_color(theme.text_muted, theme.text, collapse_hover));
        if collapse_response.clicked() {
            self.terminal_open = false;
        }
        rx -= 30.0;

        let clear_slot = Rect::from_center_size(Pos2::new(rx - 11.0, cy), Vec2::splat(22.0));
        let clear_response = ui.interact(clear_slot, Id::new("terminal-clear"), Sense::click());
        let clear_hover = ctx.animate_bool_with_time(
            Id::new("terminal-clear").with("h"),
            clear_response.hovered(),
            0.12,
        );
        if clear_hover > 0.01 {
            painter.rect_filled(clear_slot, 6.0, ca(Color32::WHITE, (10.0 * clear_hover) as u8));
        }
        widgets::icon(&painter, clear_slot, Icon::Trash, mix_color(theme.text_muted, theme.text, clear_hover));
        if clear_response.hovered() {
            widgets::tooltip_at(ctx, &theme, clear_slot, "Clear terminal");
        }
        if clear_response.clicked() {
            self.terminal.clear();
        }
        rx -= 30.0;

        let restart_slot = Rect::from_center_size(Pos2::new(rx - 11.0, cy), Vec2::splat(22.0));
        let restart_response = ui.interact(restart_slot, Id::new("terminal-restart"), Sense::click());
        let restart_hover = ctx.animate_bool_with_time(
            Id::new("terminal-restart").with("h"),
            restart_response.hovered(),
            0.12,
        );
        if restart_hover > 0.01 {
            painter.rect_filled(restart_slot, 6.0, ca(Color32::WHITE, (10.0 * restart_hover) as u8));
        }
        widgets::icon(&painter, restart_slot, Icon::Refresh, mix_color(theme.text_muted, theme.text, restart_hover));
        if restart_response.hovered() {
            widgets::tooltip_at(ctx, &theme, restart_slot, "Restart shell");
        }
        if restart_response.clicked() {
            self.terminal.restart();
            self.toast("Shell restarted", Icon::Terminal);
        }
        rx -= 36.0;

        let shell_label = self.terminal.kind.label().to_owned();
        let size = painter
            .layout_no_wrap(shell_label.clone(), theme.medium(10.0), Color32::WHITE)
            .size();
        let cycler_w = size.x + 32.0;
        let cycler = Rect::from_center_size(
            Pos2::new(rx - cycler_w * 0.5, cy),
            Vec2::new(cycler_w, 20.0),
        );
        let response = ui.interact(cycler, Id::new("terminal-shell-cycle"), Sense::click());
        let hover = ctx.animate_bool_with_time(
            Id::new("terminal-shell-cycle").with("h"),
            response.hovered(),
            0.12,
        );
        painter.rect_filled(cycler, 10.0, ca(theme.accent, (16.0 + 14.0 * hover) as u8));
        painter.rect_stroke(
            cycler,
            10.0,
            Stroke::new(1.0, ca(theme.accent, (44.0 + 40.0 * hover) as u8)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            cycler.center() - Vec2::new(6.0, 0.0),
            Align2::CENTER_CENTER,
            shell_label,
            theme.medium(10.0),
            mix_color(theme.accent, Color32::WHITE, 0.35),
        );
        let glyph = Rect::from_center_size(
            Pos2::new(cycler.right() - 12.0, cycler.center().y),
            Vec2::splat(10.0),
        );
        widgets::icon(&painter, glyph, Icon::ChevronDown, theme.accent);
        if response.hovered() {
            widgets::tooltip_at(ctx, &theme, cycler, "Cycle shell  ·  PowerShell / CMD / Bash");
        }
        if response.clicked() {
            let kinds = crate::terminal::ShellKind::ALL;
            let index = kinds
                .iter()
                .position(|k| *k == self.terminal.kind)
                .unwrap_or(0);
            let next = kinds[(index + 1) % kinds.len()];
            self.terminal.kind = next;
            self.settings.set_shell(next);
            self.settings.save();
            self.terminal.restart();
            self.toast(format!("Shell set to {}", next.label()), Icon::Terminal);
        }

        let body = Rect::from_min_max(
            Pos2::new(rect.left() + 4.0, rect.top() + header_h + 4.0),
            Pos2::new(rect.right() - 4.0, rect.bottom() - 4.0),
        );
        self.terminal.draw(ui, &theme, body, true, time, self.dt);
    }
}
