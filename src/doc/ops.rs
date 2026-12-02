use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseMode {
    Upper,
    Lower,
    Title,
    Snake,
    Camel,
}

fn title_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut start = true;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            if start {
                out.extend(ch.to_uppercase());
            } else {
                out.extend(ch.to_lowercase());
            }
            start = false;
        } else {
            out.push(ch);
            start = true;
        }
    }
    out
}

fn snake_case(text: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in text.chars() {
        if ch.is_uppercase() {
            if prev_lower {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
            prev_lower = false;
        } else if ch == ' ' || ch == '-' {
            out.push('_');
            prev_lower = false;
        } else {
            out.push(ch);
            prev_lower = ch.is_lowercase() || ch.is_ascii_digit();
        }
    }
    out
}

fn camel_case(text: &str) -> String {
    let mut out = String::new();
    let mut upper_next = false;
    for ch in text.chars() {
        if ch == '_' || ch == '-' || ch == ' ' {
            upper_next = true;
        } else if upper_next {
            out.extend(ch.to_uppercase());
            upper_next = false;
        } else {
            out.push(ch);
        }
    }
    out
}

impl Document {
    fn line_span(&self) -> (usize, usize) {
        match self.selection() {
            Some((start, end)) => {
                let last = if end.col == 0 && end.line > start.line { end.line - 1 } else { end.line };
                (start.line, last.min(self.lines.len() - 1))
            }
            None => (0, self.lines.len() - 1),
        }
    }

    fn replace_span(&mut self, first: usize, last: usize, replacement: Vec<String>, now: f64) {
        self.snapshot(now, false);
        self.lines.splice(first..=last, replacement);
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        let max_line = self.lines.len() - 1;
        self.cursor.line = self.cursor.line.min(max_line);
        self.cursor.col = self.cursor.col.min(self.lines[self.cursor.line].chars().count());
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn sort_lines(&mut self, descending: bool, now: f64) -> usize {
        let (first, last) = self.line_span();
        let mut block: Vec<String> = self.lines[first..=last].to_vec();
        block.sort_by_key(|l| l.to_lowercase());
        if descending {
            block.reverse();
        }
        let count = block.len();
        self.replace_span(first, last, block, now);
        count
    }

    pub fn reverse_lines(&mut self, now: f64) -> usize {
        let (first, last) = self.line_span();
        let mut block: Vec<String> = self.lines[first..=last].to_vec();
        block.reverse();
        let count = block.len();
        self.replace_span(first, last, block, now);
        count
    }

    pub fn unique_lines(&mut self, now: f64) -> usize {
        let (first, last) = self.line_span();
        let mut seen = std::collections::HashSet::new();
        let before = last - first + 1;
        let block: Vec<String> = self.lines[first..=last]
            .iter()
            .filter(|l| seen.insert((*l).clone()))
            .cloned()
            .collect();
        let removed = before - block.len();
        if removed > 0 {
            self.replace_span(first, last, block, now);
        }
        removed
    }

    pub fn remove_blank_lines(&mut self, now: f64) -> usize {
        let (first, last) = self.line_span();
        let before = last - first + 1;
        let block: Vec<String> = self.lines[first..=last].iter().filter(|l| !l.trim().is_empty()).cloned().collect();
        let removed = before - block.len();
        if removed > 0 {
            self.replace_span(first, last, block, now);
        }
        removed
    }

    pub fn trim_trailing(&mut self, now: f64) -> usize {
        let (first, last) = self.line_span();
        let block: Vec<String> = self.lines[first..=last].iter().map(|l| l.trim_end().to_owned()).collect();
        let changed = block.iter().zip(&self.lines[first..=last]).filter(|(a, b)| a != b).count();
        if changed > 0 {
            self.replace_span(first, last, block, now);
        }
        changed
    }

    pub fn change_case(&mut self, mode: CaseMode, now: f64) -> bool {
        if !self.has_selection() {
            self.select_line_at(self.cursor.line);
        }
        let text = self.selected_text();
        if text.is_empty() {
            return false;
        }
        let converted = match mode {
            CaseMode::Upper => text.to_uppercase(),
            CaseMode::Lower => text.to_lowercase(),
            CaseMode::Title => title_case(&text),
            CaseMode::Snake => snake_case(&text),
            CaseMode::Camel => camel_case(&text),
        };
        if converted == text {
            return false;
        }
        self.insert_text(&converted, now);
        true
    }
}

impl Document {
    pub fn find_matches(&self, query: &str) -> Vec<(usize, usize, usize)> {
        let mut out = Vec::new();
        if query.is_empty() {
            return out;
        }
        let needle: Vec<char> = query.chars().flat_map(|c| c.to_lowercase()).collect();
        for (line_idx, line) in self.lines.iter().enumerate() {
            let chars: Vec<char> = line.chars().flat_map(|c| c.to_lowercase()).collect();
            if needle.len() > chars.len() {
                continue;
            }
            let mut start = 0;
            while start + needle.len() <= chars.len() {
                if chars[start..start + needle.len()] == needle[..] {
                    out.push((line_idx, start, start + needle.len()));
                    start += needle.len().max(1);
                } else {
                    start += 1;
                }
            }
        }
        out
    }

    pub fn replace_in_line(&mut self, line: usize, start: usize, end: usize, replacement: &str, now: f64) {
        if line >= self.lines.len() {
            return;
        }
        self.snapshot(now, false);
        let text = self.lines[line].clone();
        let b0 = char_to_byte(&text, start);
        let b1 = char_to_byte(&text, end);
        let mut new_line = String::with_capacity(text.len() + replacement.len());
        new_line.push_str(&text[..b0]);
        new_line.push_str(replacement);
        new_line.push_str(&text[b1..]);
        self.lines[line] = new_line;
        self.cursor = Cursor::new(line, start + replacement.chars().count());
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
    }

    pub fn replace_all_matches(&mut self, query: &str, replacement: &str, now: f64) -> usize {
        let matches = self.find_matches(query);
        if matches.is_empty() {
            return 0;
        }
        let count = matches.len();
        self.snapshot(now, false);
        let needle_len = query.chars().count();
        let mut lines = std::mem::take(&mut self.lines);
        for (line_idx, start, _end) in matches.into_iter().rev() {
            let text = &mut lines[line_idx];
            let b0 = char_to_byte(text, start);
            let b1 = char_to_byte(text, start + needle_len);
            text.replace_range(b0..b1, replacement);
        }
        self.lines = lines;
        self.cursor.col = self.cursor.col.min(self.line_len(self.cursor.line));
        self.anchor = None;
        self.mark_dirty();
        self.last_edit = now;
        count
    }
}
