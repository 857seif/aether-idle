use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum State {
    Normal,
    Block,
    TripleSingle,
    TripleDouble,
    Template,
    HtmlComment,
    Fence(u8, Language),
}

pub(crate) struct LineLexer<'a> {
    pub(crate) chars: &'a [char],
    pub(crate) i: usize,
    pub(crate) byte: usize,
    pub(crate) tokens: Vec<Token>,
    pub(crate) lang: Language,
    pub(crate) state: State,
}

impl<'a> LineLexer<'a> {
    pub(crate) fn at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.i + offset).copied()
    }

    pub(crate) fn byte_at(&self, char_index: usize) -> usize {
        self.chars[..char_index]
            .iter()
            .map(|c| c.len_utf8())
            .sum()
    }

    pub(crate) fn push(&mut self, kind: Kind, start_byte: usize, end_byte: usize) {
        if end_byte <= start_byte {
            return;
        }
        if let Some(last) = self.tokens.last_mut() {
            if last.kind == kind && last.end as usize == start_byte {
                last.end = end_byte as u32;
                return;
            }
        }
        self.tokens.push(Token {
            start: start_byte as u32,
            end: end_byte as u32,
            kind,
        });
    }

    pub(crate) fn consume_until(&mut self, stop: &[char], allow_escape: bool) -> usize {
        while let Some(ch) = self.at(0) {
            if allow_escape && ch == '\\' {
                self.step();
                self.step();
                continue;
            }
            if stop.contains(&ch) {
                break;
            }
            self.step();
        }
        self.byte
    }

    pub(crate) fn step(&mut self) {
        if let Some(ch) = self.at(0) {
            self.byte += ch.len_utf8();
            self.i += 1;
        }
    }

    pub(crate) fn step_n(&mut self, n: usize) {
        for _ in 0..n {
            self.step();
        }
    }

    pub(crate) fn starts_with(&self, s: &str) -> bool {
        let mut idx = self.i;
        for target in s.chars() {
            match self.chars.get(idx).copied() {
                Some(ch) if ch == target => idx += 1,
                _ => return false,
            }
        }
        true
    }

    pub(crate) fn line_len_bytes(&self) -> usize {
        self.chars.iter().map(|c| c.len_utf8()).sum()
    }
}

pub fn tokenize(lines: &[String], lang: Language, tab: usize) -> Vec<Vec<Token>> {
    let mut out = Vec::with_capacity(lines.len());
    let mut state = State::Normal;

    for line in lines {
        let expanded = expand_tabs(line, tab);
        let chars: Vec<char> = expanded.chars().collect();
        let mut lexer = LineLexer {
            chars: &chars,
            i: 0,
            byte: 0,
            tokens: Vec::new(),
            lang,
            state,
        };
        lexer.run();
        state = lexer.state;
        out.push(lexer.tokens);
    }
    out
}

pub fn expand_tabs(line: &str, tab: usize) -> String {
    if !line.contains('\t') {
        return line.to_owned();
    }
    let mut out = String::with_capacity(line.len() + 8);
    for ch in line.chars() {
        if ch == '\t' {
            for _ in 0..tab {
                out.push(' ');
            }
        } else {
            out.push(ch);
        }
    }
    out
}

impl<'a> LineLexer<'a> {
    pub(crate) fn run(&mut self) {
        match self.lang {
            Language::Markdown => return self.markdown(),
            Language::Html => return self.html(),
            Language::Plain => {}
            _ => {}
        }

        if self.lang == Language::Plain {
            self.push(Kind::Plain, 0, self.line_len_bytes());
            return;
        }

        match self.state {
            State::Block => self.block_comment(true),
            State::TripleDouble => self.multiline_string('"', true),
            State::TripleSingle => self.multiline_string('\'', true),
            State::Template => self.multiline_string('`', true),
            _ => {}
        }

        while self.i < self.chars.len() {
            let start = self.byte;
            let start_i = self.i;
            let ch = self.chars[self.i];

            if ch.is_whitespace() {
                self.step();
                self.push(Kind::Plain, start, self.byte);
                continue;
            }

            if self.lang.block_comments() && self.starts_with("/*") {
                self.step_n(2);
                self.block_comment(false);
                continue;
            }
            if self.lang.use_hash_comments() && ch == '#' && !self.is_shebang_or_directive() {
                self.push(Kind::Comment, start, self.line_len_bytes());
                self.i = self.chars.len();
                self.byte = self.line_len_bytes();
                continue;
            }
            if self.lang == Language::Lua && self.starts_with("--") {
                self.push(Kind::Comment, start, self.line_len_bytes());
                self.i = self.chars.len();
                self.byte = self.line_len_bytes();
                continue;
            }
            if self.starts_with("//") {
                let kind = if self.starts_with("///") || self.starts_with("//!") {
                    Kind::Doc
                } else {
                    Kind::Comment
                };
                self.push(kind, start, self.line_len_bytes());
                self.i = self.chars.len();
                self.byte = self.line_len_bytes();
                continue;
            }

            if self.lang == Language::Rust && self.starts_with("#[") {
                let end = self.consume_balanced('[', ']');
                self.push(Kind::Macro, start, end);
                continue;
            }
            if matches!(self.lang, Language::TypeScript | Language::JavaScript)
                && ch == '@'
            {
                self.step();
                while matches!(self.at(0), Some(c) if c.is_alphanumeric() || c == '_') {
                    self.step();
                }
                self.push(Kind::Macro, start, self.byte);
                continue;
            }

            if self.lang == Language::Rust && ch == '\'' {
                let next = self.at(1);
                let after = self.at(2);
                let looks_lifetime = matches!(next, Some(n) if n.is_alphabetic() || n == '_')
                    && after != Some('\'');
                if looks_lifetime {
                    self.step();
                    while matches!(self.at(0), Some(c) if c.is_alphanumeric() || c == '_') {
                        self.step();
                    }
                    self.push(Kind::Type, start, self.byte);
                    continue;
                }
            }

            if self.lang == Language::Rust && (ch == 'r' || ch == 'b') {
                let mut look = 0;
                if ch == 'b' && self.at(1) == Some('r') {
                    look = 1;
                }
                if self.at(look + 1) == Some('"') || self.at(look + 1) == Some('#') {
                    if self.try_raw_string(start, look) {
                        continue;
                    }
                }
            }

            if ch == '"' {
                if self.lang == Language::Python && self.starts_with("\"\"\"") {
                    self.step_n(3);
                    self.multiline_string('"', false);
                    continue;
                }
                self.step();
                let end = self.consume_until(&['"', '\n'], true);
                if self.at(0) == Some('"') {
                    self.step();
                }
                self.push(Kind::String, start, end.max(self.byte));
                continue;
            }
            if ch == '\'' {
                if self.lang == Language::Python && self.starts_with("'''") {
                    self.step_n(3);
                    self.multiline_string('\'', false);
                    continue;
                }
                self.step();
                let end = self.consume_until(&['\'', '\n'], true);
                if self.at(0) == Some('\'') {
                    self.step();
                }
                self.push(Kind::String, start, end.max(self.byte));
                continue;
            }
            if ch == '`' && matches!(self.lang, Language::TypeScript | Language::JavaScript) {
                self.step();
                self.multiline_string('`', false);
                continue;
            }

            if ch.is_ascii_digit() {
                self.number(start);
                continue;
            }

            if ch.is_alphabetic() || ch == '_' || ch == '$' {
                self.ident(start, start_i);
                continue;
            }

            if "()[]{}<>;:,.".contains(ch) {
                self.step();
                self.push(Kind::Punct, start, self.byte);
                continue;
            }
            if "=+-*/%!&|^~?@#\\".contains(ch) {
                self.step();
                while self.at(0).map_or(false, |c| "=+-*/%!&|^~?@".contains(c)) {
                    self.step();
                }
                self.push(Kind::Operator, start, self.byte);
                continue;
            }

            self.step();
            self.push(Kind::Plain, start, self.byte);
        }

        if self.byte < self.line_len_bytes() {
            self.push(Kind::Plain, self.byte, self.line_len_bytes());
        }
    }

    pub(crate) fn is_shebang_or_directive(&self) -> bool {
        self.i == 0
            && matches!(
                self.lang,
                Language::Shell | Language::Python | Language::Yaml | Language::Toml
            )
    }

    pub(crate) fn try_raw_string(&mut self, start: usize, prefix: usize) -> bool {
        let mut idx = self.i + prefix + 1;
        let mut hashes = 0usize;
        while self.chars.get(idx) == Some(&'#') {
            hashes += 1;
            idx += 1;
        }
        if self.chars.get(idx) != Some(&'"') {
            return false;
        }
        self.i = idx + 1;
        self.byte = self.byte_at(self.i);
        loop {
            match self.at(0) {
                Some('"') => {
                    self.step();
                    let mut h = 0;
                    while h < hashes && self.at(0) == Some('#') {
                        self.step();
                        h += 1;
                    }
                    if h == hashes {
                        break;
                    }
                }
                Some(_) => self.step(),
                None => break,
            }
        }
        self.push(Kind::String, start, self.byte);
        true
    }

    pub(crate) fn block_comment(&mut self, resumed: bool) {
        let start = if resumed { 0 } else { self.byte };

        loop {
            if self.starts_with("*/") {
                self.step_n(2);
                self.state = State::Normal;
                break;
            }
            if self.lang == Language::Rust && self.starts_with("/*") {
                self.step_n(2);
                self.block_comment(false);
                continue;
            }
            if self.at(0).is_none() {
                self.state = State::Block;
                break;
            }
            self.step();
        }
        let end = self.byte;
        let text_start = start.min(end);
        if end > text_start {
            self.push(Kind::Comment, text_start, end);
        }
    }

    pub(crate) fn multiline_string(&mut self, quote: char, resumed: bool) {
        let start = if resumed { 0 } else { self.byte };
        loop {
            if self.at(0) == Some('\\') {
                self.step();
                self.step();
                continue;
            }
            if self.at(0) == Some(quote) {

                if quote != '`'
                    && self.lang == Language::Python
                    && self.at(1) == Some(quote)
                    && self.at(2) == Some(quote)
                {
                    self.step_n(3);
                } else {
                    self.step();
                }
                self.state = State::Normal;
                break;
            }
            if self.at(0).is_none() {
                self.state = match quote {
                    '`' => State::Template,
                    '\'' => State::TripleSingle,
                    _ => State::TripleDouble,
                };
                break;
            }
            self.step();
        }
        let end = self.byte;
        if end > start {
            self.push(Kind::String, start, end);
        }
    }

    pub(crate) fn number(&mut self, start: usize) {
        self.step();
        if self.chars.get(self.i - 1) == Some(&'0') {
            match self.at(0) {
                Some('x') | Some('X') => {
                    self.step();
                    while matches!(self.at(0), Some(c) if c.is_ascii_hexdigit() || c == '_') {
                        self.step();
                    }
                    self.push(Kind::Number, start, self.byte);
                    return;
                }
                Some('b') | Some('B') => {
                    self.step();
                    while matches!(self.at(0), Some('0' | '1' | '_')) {
                        self.step();
                    }
                    self.push(Kind::Number, start, self.byte);
                    return;
                }
                _ => {}
            }
        }
        while matches!(self.at(0), Some(c) if c.is_ascii_digit() || c == '_') {
            self.step();
        }
        if self.at(0) == Some('.') && matches!(self.at(1), Some(c) if c.is_ascii_digit()) {
            self.step();
            while matches!(self.at(0), Some(c) if c.is_ascii_digit() || c == '_') {
                self.step();
            }
        }
        if matches!(self.at(0), Some('e' | 'E')) {
            self.step();
            if matches!(self.at(0), Some('+' | '-')) {
                self.step();
            }
            while matches!(self.at(0), Some(c) if c.is_ascii_digit()) {
                self.step();
            }
        }

        while matches!(self.at(0), Some(c) if c.is_alphanumeric()) {
            self.step();
        }
        self.push(Kind::Number, start, self.byte);
    }

    pub(crate) fn ident(&mut self, start: usize, start_i: usize) {
        while matches!(self.at(0), Some(c) if c.is_alphanumeric() || c == '_' || c == '$') {
            self.step();
        }
        let word: String = self.chars[start_i..self.i].iter().collect();
        let next = self.next_nonspace_char();

        let kind = classify_ident(self.lang, &word, next);

        if kind == Kind::Variable && next == Some('!') && self.lang == Language::Rust {
            self.push(Kind::Macro, start, self.byte);
            return;
        }

        if kind == Kind::Variable && next == Some('(') && !is_keyword(self.lang, &word) {
            self.push(Kind::Function, start, self.byte);
            return;
        }

        if kind == Kind::Variable && self.is_after_dot() {
            self.push(Kind::Property, start, self.byte);
            return;
        }
        self.push(kind, start, self.byte);
    }

    pub(crate) fn next_nonspace_char(&self) -> Option<char> {
        let mut idx = self.i;
        while let Some(&ch) = self.chars.get(idx) {
            if ch == ' ' || ch == '\t' {
                idx += 1;
            } else {
                return Some(ch);
            }
        }
        None
    }

    pub(crate) fn is_after_dot(&self) -> bool {
        let mut idx = self.i;
        while idx > 0 {
            idx -= 1;
            let ch = self.chars[idx];
            if ch == ' ' || ch == '.' {
                if ch == '.' {
                    return true;
                }
                continue;
            }
            return false;
        }
        false
    }

    pub(crate) fn consume_balanced(&mut self, open: char, close: char) -> usize {
        let mut depth = 0i32;
        while let Some(ch) = self.at(0) {
            self.step();
            if ch == open {
                depth += 1;
            } else if ch == close {
                depth -= 1;
                if depth <= 0 {
                    break;
                }
            }
        }
        self.byte
    }

    pub(crate) fn markdown(&mut self) {
        let total = self.line_len_bytes();
        let text: String = self.chars.iter().collect();
        let trimmed = text.trim_start();
        let indent_bytes = text.len() - trimmed.len();

        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            if let State::Fence(ticks, _) = self.state {
                self.push(Kind::Punct, 0, total);
                self.state = State::Normal;
                let _ = ticks;
                return;
            }
            let marker = trimmed.chars().next().unwrap_or('`');
            let ticks = trimmed.chars().take_while(|c| *c == marker).count() as u8;
            let lang_name = trimmed[ticks as usize..].trim();
            let lang = match lang_name.split_whitespace().next().unwrap_or("") {
                "rust" | "rs" => Language::Rust,
                "ts" | "typescript" => Language::TypeScript,
                "js" | "javascript" => Language::JavaScript,
                "py" | "python" => Language::Python,
                "json" => Language::Json,
                "toml" => Language::Toml,
                "sh" | "bash" | "shell" => Language::Shell,
                "go" => Language::Go,
                "html" => Language::Html,
                "css" => Language::Css,
                _ => Language::Plain,
            };
            self.state = State::Fence(ticks, lang);
            self.push(Kind::Macro, 0, total);
            return;
        }
        if let State::Fence(_, lang) = self.state {

            let mut inner = LineLexer {
                chars: self.chars,
                i: 0,
                byte: 0,
                tokens: Vec::new(),
                lang,
                state: State::Normal,
            };
            inner.run();
            self.tokens = inner.tokens;
            return;
        }

        if trimmed.starts_with('#') {
            self.push(Kind::Heading, 0, total);
            return;
        }
        if trimmed.starts_with('>') {
            self.push(Kind::Doc, 0, total);
            return;
        }
        if trimmed.starts_with('-') || trimmed.starts_with('*') || trimmed.starts_with('+') {
            self.push(Kind::Operator, indent_bytes, indent_bytes + 1);
        }

        let mut i = 0usize;
        let mut byte = 0usize;
        let chars = self.chars;
        while i < chars.len() {
            let start = byte;
            let ch = chars[i];
            byte += ch.len_utf8();
            i += 1;
            if ch == '`' {
                let mut j = i;
                while j < chars.len() && chars[j] != '`' {
                    j += 1;
                }
                let mut end = byte;
                for c in &chars[i..j.min(chars.len())] {
                    end += c.len_utf8();
                }
                self.push(Kind::String, start, end);
                i = (j + 1).min(chars.len());
                byte = end;
                if j < chars.len() {
                    byte += 1;
                }
                continue;
            }
            if ch == '[' {

                if let Some(close) = chars[i..].iter().position(|c| *c == ']') {
                    let after = i + close + 1;
                    if chars.get(after) == Some(&'(') {
                        if let Some(endp) = chars[after..].iter().position(|c| *c == ')') {
                            let mut end = start;
                            for c in &chars[(i - 1)..=(after + endp)] {
                                end += c.len_utf8();
                            }
                            self.push(Kind::Link, start, end);
                            i = after + endp + 1;
                            byte = end;
                            continue;
                        }
                    }
                }
            }
            if ch == '<' {
                if let Some(close) = chars[i..].iter().position(|c| *c == '>') {
                    let mut end = byte;
                    for c in &chars[i..(i + close)] {
                        end += c.len_utf8();
                    }
                    if close < 80 {
                        self.push(Kind::Tag, start, end);
                        i += close + 1;
                        byte = end;
                        continue;
                    }
                }
            }
            if ch.is_alphabetic() {
                let mut j = i;
                while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '-') {
                    j += 1;
                }
                let word_end: String = chars[(i - 1)..j].iter().collect();
                let parent_bold = start >= 2 && self.chars.get(i.saturating_sub(2)) == Some(&'*');
                let kind = if is_markdown_keyword(&word_end) {
                    Kind::Link
                } else if parent_bold {
                    Kind::Heading
                } else {
                    Kind::Plain
                };
                let mut end = byte;
                for c in &chars[i..j] {
                    end += c.len_utf8();
                }
                if kind != Kind::Plain {
                    self.push(kind, start, end);
                }
                i = j;
                byte = end;
            }
        }
    }

    pub(crate) fn html(&mut self) {
        let total = self.line_len_bytes();
        if self.state == State::HtmlComment {
            let text: String = self.chars.iter().collect();
            match text.find("-->") {
                Some(pos) => {
                    let end_bytes = pos + 3;
                    let consumed_chars = text[..end_bytes].chars().count();
                    let end: usize = self.chars[..consumed_chars]
                        .iter()
                        .map(|c| c.len_utf8())
                        .sum();
                    self.push(Kind::Comment, 0, end);
                    self.state = State::Normal;
                    self.i = 0;
                    self.byte = end;

                    let remainder: Vec<char> = self.chars[consumed_chars..].to_vec();
                    let mut inner = LineLexer {
                        chars: &remainder,
                        i: 0,
                        byte: 0,
                        tokens: Vec::new(),
                        lang: Language::Html,
                        state: State::Normal,
                    };
                    inner.run();
                    for t in inner.tokens {
                        self.tokens.push(Token {
                            start: t.start + end as u32,
                            end: t.end + end as u32,
                            kind: t.kind,
                        });
                    }
                }
                None => self.push(Kind::Comment, 0, total),
            }
            self.i = self.chars.len();
            self.byte = total;
            return;
        }

        while self.i < self.chars.len() {
            let start = self.byte;
            if self.starts_with("<!--") {
                self.step_n(4);
                let text: String = self.chars[self.i..].iter().collect();
                if let Some(pos) = text.find("-->") {
                    let mut end = self.byte;
                    for ch in self.chars[self.i..(self.i + text[..pos].chars().count() + 3)]
                        .iter()
                    {
                        end += ch.len_utf8();
                    }
                    self.i += text[..pos].chars().count() + 3;
                    self.byte = end;
                    self.push(Kind::Comment, start, end);
                } else {
                    self.i = self.chars.len();
                    self.byte = total;
                    self.push(Kind::Comment, start, total);
                    self.state = State::HtmlComment;
                }
                continue;
            }
            if self.at(0) == Some('<') {
                self.step();
                self.push(Kind::Punct, start, self.byte);
                let name_start = self.byte;
                while matches!(self.at(0), Some(c) if c.is_alphanumeric() || c == '-' || c == ':' || c == '/')
                {
                    self.step();
                }
                if self.byte > name_start {
                    self.push(Kind::Tag, name_start, self.byte);
                }

                while let Some(ch) = self.at(0) {
                    if ch == '>' {
                        let s = self.byte;
                        self.step();
                        self.push(Kind::Punct, s, self.byte);
                        break;
                    }
                    let s = self.byte;
                    if ch == '"' || ch == '\'' {
                        self.step();
                        let end = self.consume_until(&[ch, '\n'], true);
                        if self.at(0) == Some(ch) {
                            self.step();
                        }
                        self.push(Kind::String, s, end.max(self.byte));
                        continue;
                    }
                    if ch.is_alphabetic() || ch == '_' || ch == ':' {
                        while matches!(self.at(0), Some(c) if c.is_alphanumeric() || c == '_' || c == ':' || c == '-')
                        {
                            self.step();
                        }
                        self.push(Kind::Property, s, self.byte);
                        continue;
                    }
                    self.step();
                    if !ch.is_whitespace() {
                        self.push(Kind::Operator, s, self.byte);
                    }
                }
                continue;
            }
            if self.at(0) == Some('&') {

                let end = self.consume_until(&[';', ' ', '\n'], false);
                if self.at(0) == Some(';') {
                    self.step();
                }
                self.push(Kind::Constant, start, end.max(self.byte));
                continue;
            }
            self.step();
        }
        if self.byte < total {
            self.push(Kind::Plain, self.byte, total);
        }
    }
}
