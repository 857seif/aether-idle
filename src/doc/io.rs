use super::*;

impl Document {
    pub fn save(&mut self) -> std::io::Result<()> {
        let Some(path) = self.path.clone() else {
            return Ok(());
        };
        let sep = if self.crlf { "\r\n" } else { "\n" };
        let text = self.lines.join(sep);
        std::fs::write(&path, text)?;
        self.dirty = false;
        self.mtime = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok();
        Ok(())
    }

    pub fn save_as(&mut self, path: PathBuf) -> std::io::Result<()> {
        self.path = Some(path.clone());
        self.name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("untitled")
            .to_owned();
        self.lang = Language::from_path(&path);
        self.save()?;
        self.relex();
        Ok(())
    }

    pub fn bracket_match(&self) -> Option<(Cursor, Cursor)> {
        let line = self.cursor.line;
        let col = self.cursor.col;
        for probe in [col, col.saturating_sub(1)] {
            let Some(ch) = self.line(line).chars().nth(probe) else {
                continue;
            };
            let (open, close, forward) = match ch {
                '(' => ('(', ')', true),
                '[' => ('[', ']', true),
                '{' => ('{', '}', true),
                ')' => ('(', ')', false),
                ']' => ('[', ']', false),
                '}' => ('{', '}', false),
                _ => continue,
            };
            let _ = line;
            if let Some((match_line, match_col)) = self.find_bracket(line, probe, open, close, forward) {
                return Some((Cursor::new(line, probe), Cursor::new(match_line, match_col)));
            }
        }
        None
    }

    fn find_bracket(
        &self,
        line: usize,
        col: usize,
        open: char,
        close: char,
        forward: bool,
    ) -> Option<(usize, usize)> {
        let mut depth = 0i32;
        let mut l = line;
        let mut c = col;
        let limit = 4000;
        for _ in 0..limit {
            if forward {
                let text = self.line(l);
                let chars: Vec<char> = text.chars().collect();
                c += 1;
                if c >= chars.len() {
                    l += 1;
                    c = 0;
                    if l >= self.lines.len() {
                        return None;
                    }
                    continue;
                }
                let ch = chars[c];
                if ch == open {
                    depth += 1;
                } else if ch == close {
                    if depth == 0 {
                        return Some((l, c));
                    }
                    depth -= 1;
                }
            } else {
                if c == 0 {
                    if l == 0 {
                        return None;
                    }
                    l -= 1;
                    c = self.line_len(l);
                    continue;
                }
                c -= 1;
                let ch = self.line(l).chars().nth(c)?;
                if ch == close {
                    depth += 1;
                } else if ch == open {
                    if depth == 0 {
                        return Some((l, c));
                    }
                    depth -= 1;
                }
            }
        }
        None
    }

    pub fn refresh_goal(&mut self) {
        self.goal_col = None;
    }
}
