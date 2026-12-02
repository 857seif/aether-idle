use super::*;

impl Document {
    pub(crate) fn delete_range(&mut self, start: Cursor, end: Cursor) {
        if start.line == end.line {
            let line = &mut self.lines[start.line];
            let a = char_to_byte(line, start.col);
            let b = char_to_byte(line, end.col);
            line.replace_range(a..b, "");
        } else {
            let head = slice_chars(self.line(start.line), 0, start.col).to_owned();
            let tail = slice_chars(self.line(end.line), end.col, usize::MAX).to_owned();
            let merged = format!("{head}{tail}");
            self.lines.drain((start.line + 1)..=end.line.min(self.lines.len() - 1));
            self.lines[start.line] = merged;
        }
        self.cursor = start;
        self.anchor = None;
    }

    pub(crate) fn insert_raw(&mut self, text: &str) {
        let Cursor { line, col } = self.cursor;
        if line >= self.lines.len() {
            return;
        }
        let byte = char_to_byte(&self.lines[line], col);
        let (head, tail) = {
            let l = &self.lines[line];
            (l[..byte].to_owned(), l[byte..].to_owned())
        };
        let mut pieces: Vec<&str> = text.split('\n').collect();
        if pieces.len() == 1 {
            let piece = pieces[0];
            self.lines[line] = format!("{head}{piece}{tail}");
            self.cursor.col = col + piece.chars().count();
            return;
        }
        let first = pieces.remove(0);
        let last = pieces.pop().unwrap_or("");
        self.lines[line] = format!("{head}{first}");
        let mut idx = line + 1;
        for piece in pieces {
            self.lines.insert(idx, piece.to_owned());
            idx += 1;
        }
        self.lines.insert(idx, format!("{last}{tail}"));
        self.cursor = Cursor::new(idx, last.chars().count());
        self.anchor = None;
    }

    pub fn insert_text(&mut self, text: &str, now: f64) {
        if text.is_empty() {
            return;
        }
        self.snapshot(now, true);
        if let Some((start, end)) = self.selection() {
            self.delete_range(start, end);
        }
        self.insert_raw(&text.replace("\r\n", "\n").replace('\r', ""));
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn type_char(&mut self, ch: char, now: f64) {
        let pair = match ch {
            '(' => Some(('(', ')')),
            '[' => Some(('[', ']')),
            '{' => Some(('{', '}')),
            '"' => Some(('"', '"')),
            '\'' => Some(('\'', '\'')),
            '`' => Some(('`', '`')),
            _ => None,
        };

        if matches!(ch, ')' | ']' | '}' | '"' | '\'' | '`') {
            let next = self
                .lines
                .get(self.cursor.line)
                .and_then(|l| l.chars().nth(self.cursor.col));
            if next == Some(ch) {
                self.cursor.col += 1;
                self.anchor = None;
                self.refresh_goal();
                return;
            }
        }

        let prev_is_word = self
            .line(self.cursor.line)
            .chars()
            .nth(self.cursor.col.saturating_sub(1))
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let pair = if matches!(ch, '"' | '\'' | '`') && prev_is_word {
            None
        } else {
            pair
        };

        if let Some((open, close)) = pair {
            if let Some((start, end)) = self.selection() {
                let selected = self.selected_text();
                self.snapshot(now, true);
                self.delete_range(start, end);
                self.insert_raw(&format!("{open}{selected}{close}"));
                let inner_start = Cursor::new(start.line, start.col + 1);
                let inner_end = advance_cursor(inner_start, &selected);
                self.anchor = Some(inner_start);
                self.cursor = inner_end;
                self.mark_dirty();
                self.last_edit = now;
                return;
            }
            self.snapshot(now, true);
            self.insert_raw(&format!("{open}{close}"));
            self.cursor.col = self.cursor.col.saturating_sub(1);
            self.mark_dirty();
            self.last_edit = now;
            return;
        }

        self.insert_text(&ch.to_string(), now);
    }

    pub fn newline(&mut self, now: f64) {
        self.snapshot(now, false);
        if let Some((start, end)) = self.selection() {
            self.delete_range(start, end);
        }
        let line_idx = self.cursor.line;
        let col = self.cursor.col;
        let line = self.line(line_idx).to_owned();
        let before = slice_chars(&line, 0, col).to_owned();
        let indent = leading_ws(&before).to_owned();
        let trimmed = before.trim_end();
        let opens = trimmed.ends_with('{')
            || trimmed.ends_with('(')
            || trimmed.ends_with('[')
            || (self.lang == Language::Python && trimmed.ends_with(':'));
        let unit = " ".repeat(self.tab_size);
        let mut inner = indent.clone();
        if opens {
            inner.push_str(&unit);
        }
        let next_char = line.chars().nth(col);
        let closes = matches!(next_char, Some('}') | Some(')') | Some(']'));
        if opens && closes && line.trim().chars().count() <= 1 {

            self.insert_raw(&format!("\n{inner}\n{indent}"));
            self.cursor.line = line_idx + 1;
            self.cursor.col = inner.chars().count();
        } else {
            self.insert_raw(&format!("\n{inner}"));
        }
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn backspace(&mut self, now: f64) {
        if self.has_selection() {
            self.snapshot(now, false);
            let (start, end) = self.selection().unwrap();
            self.delete_range(start, end);
            self.mark_dirty();
            self.last_edit = now;
            return;
        }
        let Cursor { line, col } = self.cursor;
        if col == 0 {
            if line == 0 {
                return;
            }
            self.snapshot(now, false);
            let prev_len = self.line_len(line - 1);
            let tail = self.line(line).to_owned();
            self.lines[line - 1].push_str(&tail);
            self.lines.remove(line);
            self.cursor = Cursor::new(line - 1, prev_len);
            self.mark_dirty();
            self.last_edit = now;
            return;
        }

        self.snapshot(now, false);
        let line_text = self.line(line).to_owned();
        let before = slice_chars(&line_text, 0, col).to_owned();
        let remove = if before.chars().all(|c| c == ' ') && col > 0 {
            let rem = (col % self.tab_size).max(1).min(col);
            rem
        } else {
            1
        };
        let start = Cursor::new(line, col.saturating_sub(remove));
        self.delete_range(start, Cursor::new(line, col));
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn delete_forward(&mut self, now: f64) {
        if self.has_selection() {
            self.backspace(now);
            return;
        }
        let Cursor { line, col } = self.cursor;
        let len = self.line_len(line);
        if col >= len {
            if line + 1 >= self.lines.len() {
                return;
            }
            self.snapshot(now, false);
            let next = self.lines.remove(line + 1);
            self.lines[line].push_str(&next);
            self.mark_dirty();
            self.last_edit = now;
            return;
        }
        self.snapshot(now, false);
        self.delete_range(Cursor::new(line, col), Cursor::new(line, col + 1));
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn delete_word_backward(&mut self, now: f64) {
        if self.has_selection() {
            self.backspace(now);
            return;
        }
        let Cursor { line, col } = self.cursor;
        if col == 0 {
            self.backspace(now);
            return;
        }
        let text = self.line(line).to_owned();
        let chars: Vec<char> = text.chars().collect();
        let mut i = col;
        while i > 0 && chars[i - 1].is_whitespace() {
            i -= 1;
        }
        if i > 0 {
            let word = chars[i - 1];
            if word.is_alphanumeric() || word == '_' {
                while i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_') {
                    i -= 1;
                }
            } else {
                i -= 1;
            }
        }
        self.snapshot(now, false);
        self.delete_range(Cursor::new(line, i), Cursor::new(line, col));
        self.mark_dirty();
        self.last_edit = now;
    }
}
