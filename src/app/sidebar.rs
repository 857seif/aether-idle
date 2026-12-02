use super::*;

impl App {
    pub(crate) fn draw_sidebar(&mut self, ui: &mut Ui, ctx: &Context, rect: Rect) {
        let painter = ui.painter().clone();
        let theme = self.theme.clone();
        let width = rect.width();

        fx::vgrad(&painter, rect, theme::c(0x080C13), theme::c(0x060910));

        let title = match self.sidebar_view {
            SidebarView::Explorer => "EXPLORER",
            SidebarView::Search => "SEARCH",
            SidebarView::Scm => "SOURCE CONTROL",
            SidebarView::Languages => "LANGUAGES & TOOLCHAINS",
            SidebarView::Insights => "INSIGHTS",
        };
        painter.text(
            Pos2::new(rect.left() + 16.0, rect.top() + 25.0),
            Align2::LEFT_CENTER,
            title,
            theme.semibold(9.5),
            theme.text_muted,
        );

        let mut header_x = rect.right() - 14.0;
        if self.sidebar_view == SidebarView::Explorer {
            let buttons = [
                (Icon::Collapse, "Collapse all folders", 0),
                (Icon::Refresh, "Refresh file tree", 1),
                (Icon::Plus, "New file", 2),
                (Icon::ChevronLeft, "Back to previous folder", 3),
                (Icon::ChevronRight, "Forward to next folder", 4),
            ];
            for (glyph, tip, id) in buttons {
                header_x -= 25.0;
                let slot = Rect::from_min_size(
                    Pos2::new(header_x, rect.top() + 14.0),
                    Vec2::new(22.0, 22.0),
                );
                let response = ui.interact(slot, Id::new(("sidebar-btn", id)), Sense::click());
                let hover = ctx.animate_bool_with_time(
                    response.id.with("h"),
                    response.hovered(),
                    0.12,
                );
                if hover > 0.01 {
                    painter.rect_filled(slot, 6.0, ca(Color32::WHITE, (10.0 * hover) as u8));
                }
                if false {

                } else {
                    widgets::icon(
                        &painter,
                        slot.shrink(4.0),
                        glyph,
                        mix_color(theme.text_muted, theme.text, hover),
                    );
                }
                if response.hovered() {
                    widgets::tooltip_at(ctx, &theme, slot, tip);
                }
                if response.clicked() {
                    match id {
                        0 => self.tree.collapse_all(),
                        3 if !self.workspace_back.is_empty() => self.navigate_workspace(true),
                        4 if !self.workspace_forward.is_empty() => self.navigate_workspace(false),
                        3 | 4 => {},
                        1 => {
                            self.tree.refresh();
                            self.toast("File tree refreshed", Icon::Refresh);
                        }
                        _ => self.new_file(),
                    }
                }
                header_x -= 3.0;
            }
        } else if self.sidebar_view == SidebarView::Scm {
            header_x -= 25.0;
            let slot = Rect::from_min_size(
                Pos2::new(header_x, rect.top() + 14.0),
                Vec2::new(22.0, 22.0),
            );
            let response = ui.interact(slot, Id::new("sidebar-scm-refresh"), Sense::click());
            let hover = ctx.animate_bool_with_time(
                Id::new("sidebar-scm-refresh").with("h"),
                response.hovered(),
                0.12,
            );
            if hover > 0.01 {
                painter.rect_filled(slot, 6.0, ca(Color32::WHITE, (10.0 * hover) as u8));
            }
            widgets::icon(
                &painter,
                slot.shrink(4.0),
                Icon::Refresh,
                mix_color(theme.text_muted, theme.text, hover),
            );
            if response.hovered() {
                widgets::tooltip_at(ctx, &theme, slot, "Refresh status");
            }
            if response.clicked() {
                self.scm.refresh();
                self.git_branch = self.scm.branch.clone();
            }
        } else if self.sidebar_view == SidebarView::Insights {
            header_x -= 25.0;
            let slot = Rect::from_min_size(
                Pos2::new(header_x, rect.top() + 14.0),
                Vec2::new(22.0, 22.0),
            );
            let response = ui.interact(slot, Id::new("sidebar-insights-refresh"), Sense::click());
            let hover = ctx.animate_bool_with_time(
                Id::new("sidebar-insights-refresh").with("h"),
                response.hovered(),
                0.12,
            );
            if hover > 0.01 {
                painter.rect_filled(slot, 6.0, ca(Color32::WHITE, (10.0 * hover) as u8));
            }
            widgets::icon(
                &painter,
                slot.shrink(4.0),
                Icon::Refresh,
                mix_color(theme.text_muted, theme.text, hover),
            );
            if response.hovered() {
                widgets::tooltip_at(ctx, &theme, slot, "Refresh workspace analysis");
            }
            if response.clicked() {
                let root = self.tree.root.clone();
                self.insights.refresh(root.as_deref());
                self.toast("Workspace analysis refreshed", Icon::Refresh);
            }
        } else if self.sidebar_view == SidebarView::Languages {
            header_x -= 25.0;
            let slot = Rect::from_min_size(
                Pos2::new(header_x, rect.top() + 14.0),
                Vec2::new(22.0, 22.0),
            );
            let response = ui.interact(slot, Id::new("sidebar-langs-scan"), Sense::click());
            let hover = ctx.animate_bool_with_time(
                Id::new("sidebar-langs-scan").with("h"),
                response.hovered(),
                0.12,
            );
            if hover > 0.01 {
                painter.rect_filled(slot, 6.0, ca(Color32::WHITE, (10.0 * hover) as u8));
            }
            widgets::icon(
                &painter,
                slot.shrink(4.0),
                Icon::Refresh,
                mix_color(theme.text_muted, theme.text, hover),
            );
            if response.hovered() {
                widgets::tooltip_at(ctx, &theme, slot, "Rescan installed toolchains");
            }
            if response.clicked() {
                self.toolchains.rescan();
            }
        } else {
            let hint = Rect::from_min_size(
                Pos2::new(rect.right() - 54.0, rect.top() + 17.0),
                Vec2::new(42.0, 16.0),
            );
            widgets::keycap(&painter, hint, "Ctrl ⇧F", &theme, false);
        }

        match self.sidebar_view {
            SidebarView::Explorer => {

                if let Some(root) = self.tree.root.clone() {
                    let card = Rect::from_min_size(
                        Pos2::new(rect.left() + 12.0, rect.top() + 44.0),
                        Vec2::new(width - 24.0, 60.0),
                    );
                    fx::glass(&painter, card, 12.0, &theme, 0.9);
                    widgets::folder_glyph(
                        &painter,
                        Rect::from_center_size(
                            Pos2::new(card.left() + 24.0, card.center().y),
                            Vec2::splat(24.0),
                        ),
                        true,
                    );
                    let name = root
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("workspace")
                        .to_owned();
                    painter.text(
                        Pos2::new(card.left() + 42.0, card.top() + 10.0),
                        Align2::LEFT_TOP,
                        name,
                        theme.semibold(12.0),
                        theme.text,
                    );
                    let path_text = shorten_left(root.display().to_string(), 38);
                    painter.text(
                        Pos2::new(card.left() + 42.0, card.top() + 28.0),
                        Align2::LEFT_TOP,
                        path_text,
                        theme.ui(9.0),
                        theme.text_muted,
                    );
                    let mut chip_x = card.left() + 42.0;
                    let chip_y = card.bottom() - 19.0;
                    if let Some(branch) = self.git_branch.clone() {
                        chip_x = draw_chip(
                            &painter,
                            &theme,
                            Pos2::new(chip_x, chip_y),
                            Icon::Branch,
                            &branch,
                            false,
                        ) + 6.0;
                    }
                    let changes = self.scm.entries.len();
                    if changes > 0 {
                        draw_chip(
                            &painter,
                            &theme,
                            Pos2::new(chip_x, chip_y),
                            Icon::Warning,
                            &format!("+{changes}"),
                            true,
                        );
                    }
                }

                let outline_h = if self.outline_open { 172.0 } else { 28.0 };
                let tree_top = rect.top() + 112.0;
                let tree_rect = Rect::from_min_max(
                    Pos2::new(rect.left() + 4.0, tree_top),
                    Pos2::new(rect.right() - 4.0, rect.bottom() - outline_h - 4.0),
                );
                let active = self.active_path();
                let symbols = self
                    .active_doc()
                    .map(|doc| doc.symbols.clone())
                    .unwrap_or_default();
                let builder = egui::UiBuilder::new()
                    .max_rect(tree_rect)
                    .layout(egui::Layout::top_down(egui::Align::LEFT))
                    .id_salt("arther-tree");
                let mut child = ui.new_child(builder);
                let action = self.tree.draw(&mut child, &theme, tree_rect.width(), active.as_deref(), self.time);

                let outline_top = rect.bottom() - outline_h;
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(rect.left() + 12.0, outline_top),
                        Vec2::new(width - 24.0, 1.0),
                    ),
                    0.0,
                    theme.hairline,
                );
                let toggle_rect = Rect::from_min_size(
                    Pos2::new(rect.left() + 10.0, outline_top + 5.0),
                    Vec2::new(width - 20.0, 20.0),
                );
                let toggle = ui.interact(toggle_rect, Id::new("outline-toggle"), Sense::click());
                painter.text(
                    Pos2::new(toggle_rect.left() + 2.0, toggle_rect.center().y),
                    Align2::LEFT_CENTER,
                    "OUTLINE",
                    theme.semibold(9.0),
                    theme.text_muted,
                );
                if !symbols.is_empty() {
                    let count_text = symbols.len().to_string();
                    let size = painter
                        .layout_no_wrap(count_text.clone(), theme.ui(8.5), Color32::WHITE)
                        .size()
                        .x
                        + 14.0;
                    let count = Rect::from_min_size(
                        Pos2::new(toggle_rect.left() + 58.0, toggle_rect.center().y - 8.0),
                        Vec2::new(size, 16.0),
                    );
                    painter.rect_filled(count, 8.0, ca(Color32::WHITE, 10));
                    painter.text(
                        count.center(),
                        Align2::CENTER_CENTER,
                        count_text,
                        theme.ui(8.5),
                        theme.text_muted,
                    );
                }
                if toggle.clicked() {
                    self.outline_open = !self.outline_open;
                }

                if self.outline_open {
                    let rows_rect = Rect::from_min_size(
                        Pos2::new(rect.left() + 8.0, outline_top + 28.0),
                        Vec2::new(width - 16.0, outline_h - 36.0),
                    );
                    let builder = egui::UiBuilder::new()
                        .max_rect(rows_rect)
                        .layout(egui::Layout::top_down(egui::Align::LEFT))
                        .id_salt("arther-outline");
                    let mut child = ui.new_child(builder);
                    egui::ScrollArea::vertical()
                        .id_salt("arther-outline-scroll")
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                        .show(&mut child, |ui| {
                            for symbol in symbols.iter().take(80) {
                                let (row, response) = ui.allocate_exact_size(
                                    Vec2::new(rows_rect.width(), 22.0),
                                    Sense::click(),
                                );
                                let hover = ui.ctx().animate_bool_with_time(
                                    response.id.with("h"),
                                    response.hovered(),
                                    0.12,
                                );
                                if hover > 0.01 {
                                    ui.painter().rect_filled(
                                        row,
                                        5.0,
                                        ca(Color32::WHITE, (9.0 * hover) as u8),
                                    );
                                }
                                let (glyph, letter, color) = outline_symbol(symbol.kind);
                                let chip = Rect::from_center_size(
                                    Pos2::new(row.left() + 11.0, row.center().y),
                                    Vec2::splat(14.0),
                                );
                                ui.painter().rect_stroke(
                                    chip,
                                    4.5,
                                    Stroke::new(1.0, ca(color, 130)),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().circle_filled(chip.center(), 1.2, ca(color, 130));
                                ui.painter().text(
                                    chip.center(),
                                    Align2::CENTER_CENTER,
                                    letter,
                                    theme.mono_bold(9.0),
                                    color,
                                );
                                let _ = glyph;
                                ui.painter().text(
                                    Pos2::new(row.left() + 26.0, row.center().y + 0.5),
                                    Align2::LEFT_CENTER,
                                    &symbol.name,
                                    theme.mono(10.5),
                                    theme.text_dim,
                                );
                                ui.painter().text(
                                    row.right_center() - Vec2::new(6.0, 0.0),
                                    Align2::RIGHT_CENTER,
                                    format!("{}", symbol.line + 1),
                                    theme.mono(9.0),
                                    theme.text_faint,
                                );
                                if response.clicked() {
                                    let line_height = self.theme.line_height;
                                    if let Some(doc) = self.active_doc_mut() {
                                        doc.goto(symbol.line, symbol.col);
                                        doc.scroll_target.y = (symbol.line as f32
                                            * line_height)
                                            .max(0.0);
                                    }
                                }
                            }
                        });
                }

                if let Some(action) = action {
                    match action {
                        FileAction::Open(path) => {

                            if path.is_dir() {
                                self.open_workspace(path, true);
                            } else {
                                self.open_file(&path, Option::<usize>::None, true);
                            }
                        }
                        FileAction::Reveal(path) => platform::reveal(&path),
                        FileAction::CopyPath(path) => {
                            ctx.copy_text(path.display().to_string());
                            self.toast("Path copied to clipboard", Icon::Copy);
                        }
                        FileAction::Copy(path) => {
                            self.file_clipboard = Some((path, false));
                            self.toast("File or folder copied", Icon::Copy);
                        }
                        FileAction::Cut(path) => {
                            self.file_clipboard = Some((path, true));
                            self.toast("File or folder ready to move", Icon::Copy);
                        }
                        FileAction::Paste(target) => {
                            self.paste_explorer_item(&target);
                        }
                        FileAction::Delete(path) => {
                            self.delete_explorer_item(&path);
                        }
                    }
                }
            }
            SidebarView::Search => {
                let area = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.top() + 44.0),
                    Vec2::new(width, rect.height() - 52.0),
                );
                let builder = egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::LEFT))
                    .id_salt("arther-search");
                let mut child = ui.new_child(builder);
                if let Some(path) = self.search.draw(&mut child, &theme, area) {
                    self.open_file(&path, Option::<usize>::None, true);
                }
            }
            SidebarView::Scm => {
                let area = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.top() + 44.0),
                    Vec2::new(width, rect.height() - 52.0),
                );
                let builder = egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::LEFT))
                    .id_salt("arther-scm");
                let mut child = ui.new_child(builder);
                if let Some(path) = self.scm.draw(&mut child, &theme, area) {
                    self.open_file(&path, Option::<usize>::None, true);
                }
            }
            SidebarView::Languages => {
                let area = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.top() + 44.0),
                    Vec2::new(width, rect.height() - 52.0),
                );
                let builder = egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::LEFT))
                    .id_salt("arther-toolchains");
                let mut child = ui.new_child(builder);
                self.toolchains.draw(&mut child, &theme, area);
            }
            SidebarView::Insights => {
                let area = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.top() + 44.0),
                    Vec2::new(width, rect.height() - 52.0),
                );
                let builder = egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::LEFT))
                    .id_salt("arther-insights");
                let mut child = ui.new_child(builder);
                let root = self.tree.root.clone();
                if let Some(path) = self.insights.draw(&mut child, &theme, root.as_deref()) {
                    self.open_file(&path, None, true);
                }
            }
        }
    }
}
