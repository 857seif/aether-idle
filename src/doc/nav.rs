use super::*;

impl Document {
    pub fn set_cursor(&mut self, cursor: Cursor, extend: bool) {
        let cursor = Cursor::new(
            cursor.line.min(self.lines.len().saturating_sub(1)),
            cursor.col,
        );
        if extend {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = cursor;
    }

    pub fn move_horizontal(&mut self, dir: i32, extend: bool, word: bool) {
        let mut line = self.cursor.line;
        let mut col = self.cursor.col;
        if !extend {
            if let Some((start, end)) = self.selection() {
                let target = if dir < 0 { start } else { end };
                self.cursor = target;
                self.anchor = None;
                return;
            }
        }
        let text = self.line(line).to_owned();
        let chars: Vec<char> = text.chars().collect();
        if dir < 0 {
            if col == 0 {
                if line > 0 {
                    line -= 1;
                    col = self.line_len(line);
                }
            } else if word {
                let mut i = col;
                while i > 0 && chars[i - 1].is_whitespace() {
                    i -= 1;
                }
                if i > 0 {
                    let c = chars[i - 1];
                    if c.is_alphanumeric() || c == '_' {
                        while i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_') {
                            i -= 1;
                        }
                    } else {
                        i -= 1;
                    }
                }
                col = i;
            } else {
                col -= 1;
            }
        } else if col >= chars.len() {
            if line + 1 < self.lines.len() {
                line += 1;
                col = 0;
            }
        } else if word {
            let mut i = col;
            let mut seen_word = false;
            while i < chars.len() {
                let c = chars[i];
                if c.is_alphanumeric() || c == '_' {
                    seen_word = true;
                    i += 1;
                } else if seen_word {
                    break;
                } else if c.is_whitespace() {
                    i += 1;
                } else {
                    i += 1;
                    break;
                }
            }
            col = i;
        } else {
            col += 1;
        }
        self.set_cursor(Cursor::new(line, col), extend);
    }

    pub fn move_vertical(&mut self, dir: i32, extend: bool) {
        let current_line = self.cursor.line;
        let current_col = self.cursor.col;
        let goal = match self.goal_col {
            Some(goal) => goal,
            None => {
                let goal = self.visual_column(current_line, current_col);
                self.goal_col = Some(goal);
                goal
            }
        };
        let target_line = if dir < 0 {
            current_line.saturating_sub(1)
        } else {
            (current_line + 1).min(self.lines.len().saturating_sub(1))
        };
        if target_line == current_line {
            return;
        }
        let col = self.raw_column(target_line, goal);
        self.set_cursor(Cursor::new(target_line, col), extend);
        self.goal_col = Some(goal);
    }

    pub fn move_home(&mut self, extend: bool) {
        let text = self.line(self.cursor.line).to_owned();
        let indent = indent_width(&text, self.tab_size);
        let first_non_ws = text
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .count();
        let col = if self.visual_column(self.cursor.line, self.cursor.col) <= indent {
            0
        } else {
            first_non_ws
        };
        self.set_cursor(Cursor::new(self.cursor.line, col), extend);
    }

    pub fn move_end(&mut self, extend: bool) {
        let col = self.line_len(self.cursor.line);
        self.set_cursor(Cursor::new(self.cursor.line, col), extend);
    }

    pub fn move_doc(&mut self, to_end: bool, extend: bool) {
        let line = if to_end {
            self.lines.len().saturating_sub(1)
        } else {
            0
        };
        let col = if to_end { self.line_len(line) } else { 0 };
        self.set_cursor(Cursor::new(line, col), extend);
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(Cursor::new(0, 0));
        self.cursor = Cursor::new(
            self.lines.len().saturating_sub(1),
            self.line_len(self.lines.len().saturating_sub(1)),
        );
    }

    pub fn select_word_at(&mut self, line: usize, col: usize) {
        let text = self.line(line).to_owned();
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            self.cursor = Cursor::new(line, 0);
            self.anchor = None;
            return;
        }
        let mut start = col.min(chars.len().saturating_sub(1));
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        if !is_word(chars[start]) {
            self.cursor = Cursor::new(line, (start + 1).min(chars.len()));
            self.anchor = Some(Cursor::new(line, start));
            return;
        }
        while start > 0 && is_word(chars[start - 1]) {
            start -= 1;
        }
        let mut end = col;
        while end < chars.len() && is_word(chars[end]) {
            end += 1;
        }
        self.anchor = Some(Cursor::new(line, start));
        self.cursor = Cursor::new(line, end);
    }

    pub fn move_word(&mut self, dir: i32, extend: bool) {
        let mut line = self.cursor.line;
        let mut col = self.cursor.col;
        if dir < 0 {
            loop {
                if col == 0 {
                    if line == 0 { break; }
                    line -= 1;
                    col = self.line_len(line);
                    break;
                }
                let chars: Vec<char> = self.line(line).chars().collect();
                let mut i = col;
                while i > 0 && chars[i - 1].is_whitespace() { i -= 1; }
                if i > 0 {
                    let c = chars[i - 1];
                    if c.is_alphanumeric() || c == '_' {
                        while i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_') { i -= 1; }
                    } else {
                        i -= 1;
                    }
                }
                col = i;
                break;
            }
        } else {
            let chars: Vec<char> = self.line(line).chars().collect();
            if col >= chars.len() {
                if line + 1 < self.lines.len() { line += 1; col = 0; }
            } else {
                let mut i = col;
                let mut seen_word = false;
                while i < chars.len() {
                    let c = chars[i];
                    if c.is_alphanumeric() || c == '_' {
                        seen_word = true;
                        i += 1;
                    } else if seen_word {
                        break;
                    } else if c.is_whitespace() {
                        i += 1;
                    } else {
                        i += 1;
                        break;
                    }
                }
                col = i;
            }
        }
        self.set_cursor(Cursor::new(line, col), extend);
    }
}
