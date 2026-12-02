use super::*;

impl App {
    pub(crate) fn open_find_bar(&mut self, replace: bool, ctx: &Context) {
        self.find_open = true;
        self.find_replace_mode = replace;
        self.find_cache = None;
        if let Some(doc) = self.active_doc() {
            if doc.has_selection() {
                let sel = doc.selected_text();
                if !sel.contains('\n') && sel.chars().count() < 120 {
                    self.find_query = sel;
                }
            }
        }
        self.find_refresh();
        let cursor = self.active_doc().map(|d| (d.cursor.line, d.cursor.col));
        if let Some((cl, cc)) = cursor {
            if let Some(pos) = self
                .find_matches
                .iter()
                .position(|&(l, s, _)| (l, s) >= (cl, cc))
            {
                self.find_jump(pos);
            } else if !self.find_matches.is_empty() {
                self.find_jump(0);
            }
        }
        ctx.memory_mut(|m| m.request_focus(Id::new("arther-find-field")));
    }

    pub(crate) fn close_find_bar(&mut self, ctx: &Context) {
        self.find_open = false;
        ctx.memory_mut(|m| {
            m.surrender_focus(Id::new("arther-find-field"));
            m.surrender_focus(Id::new("arther-replace-field"));
        });
    }

    fn find_refresh(&mut self) {
        if self.tabs.is_empty() {
            self.find_matches.clear();
            self.find_cache = None;
            return;
        }
        if let Some(doc) = self.active_doc() {
            let key = (doc.id, doc.version, self.find_query.clone());
            if self.find_cache.as_ref() != Some(&key) {
                self.find_matches = doc.find_matches(&self.find_query);
                self.find_cache = Some(key);
                if self.find_idx >= self.find_matches.len() {
                    self.find_idx = 0;
                }
            }
        }
    }

    fn find_jump(&mut self, idx: usize) {
        let Some(&(line, start, end)) = self.find_matches.get(idx) else {
            return;
        };
        let line_height = self.theme.line_height;
        if let Some(doc) = self.active_doc_mut() {
            doc.anchor = Some(crate::doc::Cursor::new(line, start));
            doc.cursor = crate::doc::Cursor::new(line, end);
            doc.scroll_target.y = (line as f32 * line_height - 140.0).max(0.0);
        }
        self.find_idx = idx;
    }

    fn find_next(&mut self) {
        if !self.find_matches.is_empty() {
            let next = (self.find_idx + 1) % self.find_matches.len();
            self.find_jump(next);
        }
    }

    fn find_prev(&mut self) {
        if !self.find_matches.is_empty() {
            let len = self.find_matches.len();
            let prev = (self.find_idx + len - 1) % len;
            self.find_jump(prev);
        }
    }

    fn find_replace_current(&mut self) {
        let Some(&(line, start, end)) = self.find_matches.get(self.find_idx) else {
            return;
        };
        let replacement = self.replace_query.clone();
        let now = self.time;
        if let Some(doc) = self.active_doc_mut() {
            doc.replace_in_line(line, start, end, &replacement, now);
        }
        self.find_cache = None;
        self.find_refresh();
        if !self.find_matches.is_empty() {
            let idx = self.find_idx.min(self.find_matches.len() - 1);
            self.find_jump(idx);
        }
    }

    fn find_replace_all(&mut self) {
        let query = self.find_query.clone();
        if query.is_empty() {
            return;
        }
        let replacement = self.replace_query.clone();
        let now = self.time;
        let mut count = 0;
        if let Some(doc) = self.active_doc_mut() {
            count = doc.replace_all_matches(&query, &replacement, now);
        }
        self.find_cache = None;
        self.find_refresh();
        self.toast(
            if count == 1 {
                "Replaced 1 match".to_owned()
            } else {
                format!("Replaced {count} matches")
            },
            Icon::Check,
        );
    }

    pub(crate) fn draw_find_bar(&mut self, ui: &mut Ui, ctx: &Context, editor_rect: Rect) {
        self.find_refresh();
        let theme = self.theme.clone();
        let painter = ui.painter().clone();
        let replace_mode = self.find_replace_mode;
        let w = 500.0_f32.min(editor_rect.width() - 24.0);
        let h = if replace_mode { 92.0 } else { 56.0 };
        let bar = Rect::from_min_size(
            Pos2::new(editor_rect.right() - w - 14.0, editor_rect.top() + 8.0),
            Vec2::new(w, h),
        );
        fx::shadow(&painter, bar, 12.0, 0.6);
        fx::glass(&painter, bar, 10.0, &theme, 1.0);
        painter.rect_filled(
            Rect::from_min_size(bar.left_top(), Vec2::new(bar.width(), 2.0)),
            1.0,
            ca(theme.accent, 110),
        );

        let mut do_next = false;
        let mut do_prev = false;
        let mut do_replace = false;
        let mut do_all = false;
        let mut do_close = false;
        let mut jump_zero = false;

        let row_h = 34.0;
        let row1 = Rect::from_min_size(
            Pos2::new(bar.left() + 10.0, bar.top() + if replace_mode { 8.0 } else { (h - row_h) / 2.0 }),
            Vec2::new(w - 20.0, row_h),
        );
        {
            let builder = egui::UiBuilder::new()
                .max_rect(row1)
                .layout(egui::Layout::left_to_right(egui::Align::Center));
            let mut c = ui.new_child(builder);
            let find_resp = c.add(
                egui::TextEdit::singleline(&mut self.find_query)
                    .id(Id::new("arther-find-field"))
                    .desired_width(180.0)
                    .hint_text("Find in file"),
            );
            if find_resp.changed() {
                self.find_cache = None;
                jump_zero = true;
            }
            if find_resp.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter)) {
                if ctx.input(|i| i.modifiers.shift) {
                    do_prev = true;
                } else {
                    do_next = true;
                }
            }
            c.add_space(8.0);
            let count_label = if self.find_query.is_empty() {
                String::new()
            } else if self.find_matches.is_empty() {
                "No matches".to_owned()
            } else {
                format!("{} of {}", self.find_idx + 1, self.find_matches.len())
            };
            c.label(
                egui::RichText::new(count_label)
                    .size(10.5)
                    .color(theme.text_dim),
            );
            c.add_space(8.0);
            if widgets::soft_button(&mut c, &theme, "Prev", None, widgets::ButtonKind::Secondary, 26.0).clicked() {
                do_prev = true;
            }
            c.add_space(4.0);
            if widgets::soft_button(&mut c, &theme, "Next", None, widgets::ButtonKind::Secondary, 26.0).clicked() {
                do_next = true;
            }
            c.add_space(4.0);
            if widgets::soft_button(&mut c, &theme, "Close", Some(Icon::Close), widgets::ButtonKind::Secondary, 26.0).clicked() {
                do_close = true;
            }
        }

        if replace_mode {
            let row2 = Rect::from_min_size(
                Pos2::new(bar.left() + 10.0, row1.bottom() + 6.0),
                Vec2::new(w - 20.0, row_h),
            );
            let builder = egui::UiBuilder::new()
                .max_rect(row2)
                .layout(egui::Layout::left_to_right(egui::Align::Center));
            let mut c = ui.new_child(builder);
            let replace_resp = c.add(
                egui::TextEdit::singleline(&mut self.replace_query)
                    .id(Id::new("arther-replace-field"))
                    .desired_width(180.0)
                    .hint_text("Replace with"),
            );
            if replace_resp.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter)) {
                do_replace = true;
            }
            c.add_space(8.0);
            if widgets::soft_button(&mut c, &theme, "Replace", None, widgets::ButtonKind::Secondary, 26.0).clicked() {
                do_replace = true;
            }
            c.add_space(4.0);
            if widgets::soft_button(&mut c, &theme, "Replace All", None, widgets::ButtonKind::Primary, 26.0).clicked() {
                do_all = true;
            }
        }

        if do_close {
            self.close_find_bar(ctx);
        } else if jump_zero && !self.find_matches.is_empty() {
            self.find_jump(0);
        } else if do_prev {
            self.find_prev();
        } else if do_next {
            self.find_next();
        } else if do_replace {
            self.find_replace_current();
        } else if do_all {
            self.find_replace_all();
        }
    }
}
