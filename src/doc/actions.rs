use super::*;

impl Document {
    pub fn join_lines(&mut self, now: f64) {
        if self.cursor.line + 1 >= self.lines.len() { return; }
        self.snapshot(now, false);
        let next = self.lines.remove(self.cursor.line + 1);
        let col = self.line_len(self.cursor.line);
        let trimmed = next.trim_start();
        if !trimmed.is_empty() {
            let current = self.lines[self.cursor.line].trim_end().to_owned();
            self.lines[self.cursor.line] = format!("{current} {trimmed}");
        } else {
            let current = self.lines[self.cursor.line].trim_end().to_owned();
            self.lines[self.cursor.line] = current;
        }
        self.cursor = Cursor::new(self.cursor.line, col + 1);
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn select_bracket_block(&mut self, now: f64) {
        if let Some((a, b)) = self.bracket_match() {
            self.snapshot(now, false);
            self.anchor = Some(a);
            self.cursor = Cursor::new(b.line, b.col + 1);
            self.last_edit = now;
        }
    }

    pub fn toggle_fold(&mut self, now: f64) -> Option<(usize, usize)> {
        let (a, b) = self.bracket_match()?;
        self.snapshot(now, false);
        if self.folded.iter().any(|&(s, e)| s == a.line && e == b.line) {
            self.folded.retain(|&(s, e)| !(s == a.line && e == b.line));
        } else {
            self.folded.push((a.line, b.line));
            self.folded.sort_by_key(|&(s, _)| s);
        }
        self.cursor = a;
        self.anchor = None;
        self.mark_dirty();
        Some((a.line, b.line))
    }

    pub fn hidden_ranges(&self) -> &[(usize, usize)] {
        &self.folded
    }

    pub fn select_line_at(&mut self, line: usize) {
        self.anchor = Some(Cursor::new(line, 0));
        self.cursor = Cursor::new(
            (line + 1).min(self.lines.len().saturating_sub(1)),
            if line + 1 < self.lines.len() {
                0
            } else {
                self.line_len(line)
            },
        );
    }

    pub fn goto(&mut self, line: usize, col: usize) {
        self.cursor = Cursor::new(line, col);
        self.anchor = None;
        self.goal_col = None;
    }

    pub fn goto_line(&mut self, line: usize) {
        let line = line.min(self.lines.len().saturating_sub(1));
        let indent = self
            .line(line)
            .chars()
            .take_while(|c| c.is_whitespace())
            .count();
        self.goto(line, indent);
    }

    pub fn indent_selection(&mut self, dedent: bool, now: f64) {
        self.snapshot(now, false);
        let (start, end) = self
            .selection()
            .unwrap_or((self.cursor, self.cursor));
        let unit = " ".repeat(self.tab_size);
        if start.line == end.line && !dedent {

            let vcol = self.visual_column(self.cursor.line, self.cursor.col);
            let add = self.tab_size - (vcol % self.tab_size);
            self.anchor = None;
            self.insert_raw(&" ".repeat(add));
            self.mark_dirty();
            return;
        }
        let last_line = end.line.min(self.lines.len().saturating_sub(1));
        for line in start.line..=last_line {
            if dedent {
                let text = self.line(line).to_owned();
                let mut remove = 0;
                for ch in text.chars().take(self.tab_size) {
                    if ch == ' ' {
                        remove += 1;
                    } else if ch == '\t' {
                        remove = 1;
                        break;
                    } else {
                        break;
                    }
                }
                if remove > 0 {
                    let s = char_to_byte(&text, 0);
                    let e = char_to_byte(&text, remove);
                    self.lines[line].replace_range(s..e, "");
                }
            } else if !self.line(line).is_empty() {
                self.lines[line].insert_str(0, &unit);
            }
        }
        let adjust = |c: Cursor| Cursor::new(c.line, if dedent { c.col.saturating_sub(self.tab_size) } else { c.col + self.tab_size });
        self.cursor = adjust(self.cursor);
        if let Some(anchor) = self.anchor {
            self.anchor = Some(adjust(anchor));
        }
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn toggle_comment(&mut self, now: f64) {
        self.snapshot(now, false);
        let (start, end) = self
            .selection()
            .unwrap_or((self.cursor, self.cursor));
        let prefix = self.lang.comment_prefix();
        let strip = prefix.trim_end();
        let last = end.line.min(self.lines.len().saturating_sub(1));
        let all_commented = (start.line..=last).all(|l| {
            let t = self.line(l).trim_start();
            t.is_empty() || t.starts_with(strip)
        });
        for line in start.line..=last {
            let text = self.line(line).to_owned();
            if text.trim().is_empty() {
                continue;
            }
            let indent_len = text.len() - text.trim_start().len();
            let indent = text[..indent_len].to_owned();
            let body = text[indent_len..].to_owned();
            let new_line = if all_commented {
                let body = body
                    .strip_prefix(strip)
                    .map(|s| s.strip_prefix(' ').unwrap_or(s))
                    .unwrap_or(&body)
                    .to_owned();
                format!("{indent}{body}")
            } else {
                format!("{indent}{prefix}{body}")
            };
            self.lines[line] = new_line;
        }
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn duplicate_line(&mut self, down: bool, now: f64) {
        self.snapshot(now, false);
        let line = self.cursor.line;
        let text = self.line(line).to_owned();
        if down {
            self.lines.insert(line + 1, text);
            self.cursor.line = line + 1;
        } else {
            self.lines.insert(line, text);
        }
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn move_line(&mut self, dir: i32, now: f64) {
        let line = self.cursor.line;
        let target = if dir < 0 {
            line.checked_sub(1)
        } else if line + 1 < self.lines.len() {
            Some(line + 1)
        } else {
            None
        };
        let Some(target) = target else { return };
        self.snapshot(now, false);
        self.lines.swap(line, target);
        self.cursor.line = target;
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn insert_line_below(&mut self, now: f64) {
        let line = self.cursor.line;
        let indent = leading_ws(self.line(line)).to_owned();
        self.snapshot(now, false);
        self.lines.insert(line + 1, indent);
        self.cursor = Cursor::new(line + 1, self.lines[line + 1].chars().count());
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn delete_line(&mut self, now: f64) {
        if self.lines.len() == 1 {
            self.snapshot(now, false);
            self.lines[0].clear();
            self.cursor = Cursor::new(0, 0);
            self.anchor = None;
            self.mark_dirty();
            return;
        }
        self.snapshot(now, false);
        let line = self.cursor.line;
        self.lines.remove(line);
        let target = line.min(self.lines.len() - 1);
        let indent = self
            .line(target)
            .chars()
            .take_while(|c| c.is_whitespace())
            .count();
        self.cursor = Cursor::new(target, indent);
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }
}
