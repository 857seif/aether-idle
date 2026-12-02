use super::*;

impl Terminal {
    pub fn new(kind: ShellKind, cwd: String) -> Self {
        let mut term = Self {
            kind,
            lines: Vec::new(),
            input: String::new(),
            cwd: cwd.clone(),
            busy: false,
            running: false,
            error: None,
            scroll: 0.0,
            scroll_target: 0.0,
            follow: true,
            sel_anchor: None,
            sel_cursor: None,
            sel_dragging: false,
            history: Vec::new(),
            history_idx: 0,
            child: None,
            stdin: None,
            rx: None,
            pending: Vec::new(),
            line: Vec::new(),
            line_buf: String::new(),
            line_style: Style::default(),
            escape: None,
            input_focused: false,
            last_activity: 0.0,
        };
        term.restart();
        term
    }

    pub fn restart(&mut self) {
        self.kill();
        self.lines.clear();
        self.input.clear();
        self.busy = false;
        self.error = None;
        self.follow = true;
        self.sel_anchor = None;
        self.sel_cursor = None;
        self.sel_dragging = false;
        self.pending.clear();
        self.line.clear();
        self.line_buf.clear();
        self.line_style = Style::default();
        self.escape = None;

        let Some((program, args)) = self.kind.program() else {
            self.running = false;
            self.error = Some(format!("{} is not available on this system.", self.kind.label()));
            return;
        };

        let mut cmd = Command::new(&program);
        cmd.args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .current_dir(&self.cwd);

        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = match cmd.spawn() {
            Ok(child) => child,
            Err(e) => {
                self.running = false;
                self.error = Some(format!("Could not start {program}: {e}"));
                return;
            }
        };

        let stdin = child.stdin.take();
        let (tx, rx) = channel();
        if let Some(stdout) = child.stdout.take() {
            spawn_reader(stdout, tx.clone());
        }
        if let Some(stderr) = child.stderr.take() {
            spawn_reader(stderr, tx.clone());
        }
        self.stdin = stdin;
        self.rx = Some(rx);
        self.child = Some(child);
        self.running = true;
        self.push_system(&format!("ARther Shell · {}", self.kind.label()));
        if self.kind == ShellKind::PowerShell {
            self.send_raw("function prompt { '' }\r\n");
        }
    }

    pub(crate) fn kill(&mut self) {
        if let Some(mut child) = self.child.take() {

            #[cfg(windows)]
            {
                let pid = child.id().to_string();
                let mut killer = Command::new("taskkill");
                killer.args(["/PID", pid.as_str(), "/T", "/F"]);
                killer.creation_flags(CREATE_NO_WINDOW);
                let _ = killer.output();
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        self.stdin = None;
        self.rx = None;
    }

    pub fn interrupt(&mut self) {
        let transcript = std::mem::take(&mut self.lines);
        self.restart();
        self.lines = transcript;
        self.push_system("Process interrupted; shell restarted.");
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.scroll = 0.0;
        self.scroll_target = 0.0;
        self.follow = true;
        self.sel_anchor = None;
        self.sel_cursor = None;
    }

    pub fn push_system(&mut self, text: &str) {
        self.lines.push(TermLine::new(
            vec![Span {
                text: text.to_owned(),
                style: Style {
                    fg: Some(theme::c(0x6C7A92)),
                    italic: true,
                    ..Default::default()
                },
            }],
            LineKind::System,
        ));
        self.follow = true;
        self.scroll_target = f32::MAX;
    }

    pub(crate) fn send_raw(&mut self, text: &str) {
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = stdin.write_all(text.as_bytes());
            let _ = stdin.flush();
        }
    }

    pub fn send_command(&mut self, command: &str) {
        if !self.running || self.busy {
            return;
        }
        let command = command.trim();
        if command.is_empty() {
            return;
        }
        self.busy = true;
        self.history.push(command.to_owned());
        self.history_idx = self.history.len();

        self.lines.push(TermLine::new(
            vec![
                Span {
                    text: "❯ ".to_owned(),
                    style: Style {
                        fg: Some(theme::c(0x7BF0D6)),
                        bold: true,
                        ..Default::default()
                    },
                },
                Span {
                    text: command.to_owned(),
                    style: Style {
                        fg: Some(theme::c(0xF2F6FC)),
                        ..Default::default()
                    },
                },
            ],
            LineKind::Command,
        ));
        self.input.clear();
        self.follow = true;
        self.sel_anchor = None;
        self.sel_cursor = None;
        let cwd_expr = match self.kind {
            ShellKind::PowerShell => "$((Get-Location).Path)",
            ShellKind::Cmd => "%CD%",
            ShellKind::Bash => "$PWD",
        };
        let payload = format!("{command}{}\r\n", self.kind.marker(cwd_expr));
        self.send_raw(&payload);
        self.scroll_target = f32::MAX;
    }

    pub fn poll(&mut self, now: f64) -> bool {
        let mut chunks = Vec::new();
        let mut got = false;
        if let Some(rx) = &self.rx {
            while let Ok(chunk) = rx.try_recv() {
                chunks.push(chunk);
            }
        }
        for chunk in chunks {
            got = true;
            self.feed(&chunk);
        }
        if got {
            self.last_activity = now;
            if self.follow {
                self.scroll_target = f32::MAX;
            }
        }
        got
    }

    pub(crate) fn feed(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
        loop {
            match std::str::from_utf8(&self.pending) {
                Ok(text) => {
                    let text = text.to_owned();

                    self.pending.clear();
                    for ch in text.chars() {
                        self.feed_char(ch);
                    }
                    break;
                }
                Err(err) => {
                    let valid = err.valid_up_to();
                    let error_len = err.error_len();
                    if valid > 0 {
                        let text = String::from_utf8_lossy(&self.pending[..valid]).into_owned();
                        self.pending.drain(..valid);
                        for ch in text.chars() {
                            self.feed_char(ch);
                        }
                    }
                    match error_len {

                        Some(len) => {
                            self.pending.drain(..len.min(self.pending.len()));
                            self.feed_char('\u{FFFD}');
                        }

                        None => break,
                    }
                }
            }
        }
    }

    pub(crate) fn feed_char(&mut self, ch: char) {
        if let Some(esc) = self.escape.as_mut() {
            esc.push(ch);

            if ch as u32 >= 0x40 && ch as u32 <= 0x7E {
                let seq = self.escape.take().unwrap_or_default();
                self.apply_escape(&seq);
            }
            return;
        }
        match ch {
            '\x1b' => self.escape = Some(String::new()),
            '\n' => self.flush_line(),
            '\r' => {
                self.line.clear();
                self.line_buf.clear();
            }
            '\x08' => {
                self.flush_buf();
                self.line.pop();
            }
            _ => self.line_buf.push(ch),
        }
    }

    pub(crate) fn flush_buf(&mut self) {
        if self.line_buf.is_empty() {
            return;
        }
        let text = std::mem::take(&mut self.line_buf);
        if let Some(last) = self.line.last_mut() {
            if last.style == self.line_style {
                last.text.push_str(&text);
                return;
            }
        }
        self.line.push(Span {
            text,
            style: self.line_style,
        });
    }

    pub(crate) fn flush_line(&mut self) {
        self.flush_buf();
        let spans = std::mem::take(&mut self.line);
        let text: String = spans.iter().map(|s| s.text.as_str()).collect();
        if let Some(marker_pos) = text.find("::ARTHER_DONE::") {
            let rest = text[marker_pos + "::ARTHER_DONE::".len()..].trim();
            if !rest.is_empty() {
                self.cwd = rest.to_owned();
            }
            self.busy = false;
            return;
        }
        if spans.is_empty() {
            return;
        }
        let kind = if text.contains("error") || text.contains("Error") || text.contains("ERROR") {
            LineKind::Error
        } else {
            LineKind::Output
        };
        self.lines.push(TermLine::new(spans, kind));
        if self.lines.len() > 1500 {
            let drain = self.lines.len() - 1500;
            self.lines.drain(0..drain);

            self.sel_anchor = self.sel_anchor.and_then(|i| i.checked_sub(drain));
            self.sel_cursor = self.sel_cursor.and_then(|i| i.checked_sub(drain));
        }
    }

    pub(crate) fn apply_escape(&mut self, seq: &str) {
        let body = seq.strip_prefix('[').unwrap_or(seq);
        let params: Vec<&str> = body.split(';').collect();
        match body.chars().last() {
            Some('m') => {
                let mut i = 0;
                while i < params.len() {
                    let p = params[i];
                    match p.parse::<u16>().unwrap_or(0) {
                        0 => self.line_style = Style::default(),
                        1 => self.line_style.bold = true,
                        2 => self.line_style.dim = true,
                        3 => self.line_style.italic = true,
                        4 => {}
                        22 => {
                            self.line_style.bold = false;
                            self.line_style.dim = false;
                        }
                        23 => self.line_style.italic = false,
                        30..=37 => {
                            self.line_style.fg = Some(ANSI_COLORS[(p.parse::<usize>().unwrap_or(30) - 30) % 8]);
                        }
                        90..=97 => {
                            self.line_style.fg =
                                Some(ANSI_BRIGHT[(p.parse::<usize>().unwrap_or(90) - 90) % 8]);
                        }
                        39 => self.line_style.fg = None,
                        38 => {

                            if params.get(i + 1).and_then(|s| s.parse::<u16>().ok()) == Some(2) {
                                if let (Some(r), Some(g), Some(b)) = (
                                    params.get(i + 2).and_then(|s| s.parse::<u8>().ok()),
                                    params.get(i + 3).and_then(|s| s.parse::<u8>().ok()),
                                    params.get(i + 4).and_then(|s| s.parse::<u8>().ok()),
                                ) {
                                    self.line_style.fg = Some(Color32::from_rgb(r, g, b));
                                }
                                i += 4;
                            } else if params.get(i + 1).and_then(|s| s.parse::<u16>().ok()) == Some(5) {
                                if let Some(n) = params.get(i + 2).and_then(|s| s.parse::<u8>().ok()) {
                                    self.line_style.fg = Some(xterm256(n));
                                }
                                i += 2;
                            }
                        }
                        49 => {}
                        _ => {}
                    }
                    i += 1;
                }
            }
            Some('J') => {
                if params.first().map(|s| *s == "2").unwrap_or(false) {
                    self.lines.clear();
                }
            }
            Some('K') => {
                self.line.clear();
                self.line_buf.clear();
            }
            _ => {}
        }
    }

    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        let a = self.sel_anchor?;
        let b = self.sel_cursor?;
        if self.lines.is_empty() {
            return None;
        }
        let (start, end) = if a <= b { (a, b) } else { (b, a) };
        Some((
            start.min(self.lines.len() - 1),
            end.min(self.lines.len() - 1),
        ))
    }

    pub(crate) fn selected_text(&self) -> String {
        let Some((start, end)) = self.selection() else {
            return String::new();
        };
        let mut out = String::new();
        for line in &self.lines[start..=end] {
            for span in &line.spans {
                out.push_str(&span.text);
            }
            out.push('\n');
        }
        out
    }

    pub(crate) fn select_all(&mut self) {
        if self.lines.is_empty() {
            return;
        }
        self.sel_anchor = Some(0);
        self.sel_cursor = Some(self.lines.len() - 1);
    }

    pub(crate) fn line_at(&self, pos: Pos2, body: Rect, line_h: f32) -> usize {
        let line = ((pos.y - body.top() + self.scroll) / line_h).floor().max(0.0) as usize;
        line.min(self.lines.len().saturating_sub(1))
    }

    pub fn draw(&mut self, ui: &mut Ui, theme: &Theme, rect: Rect, open: bool, now: f64, dt: f32) {
        let _ = open;
        let ctx = ui.ctx().clone();
        let painter = ui.painter().clone();

        fx::glass(&painter, rect, 12.0, theme, 0.9);
        fx::shadow(&painter, rect, 12.0, 0.5);
        painter.rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), 26.0)),
            12.0,
            ca(white(255), 6),
        );

        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left() + 14.0, rect.top()),
                Vec2::new(rect.width() - 28.0, 1.0),
            ),
            0.0,
            ca(theme.accent, 60),
        );

        let id = Id::new("arther-terminal-input");
        let input_rect = Rect::from_min_size(
            Pos2::new(rect.left() + 14.0, rect.bottom() - 34.0),
            Vec2::new(rect.width() - 28.0, 26.0),
        );
        let response = ui.interact(input_rect, id, Sense::click());
        if response.clicked() {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        let focused = ctx.memory(|m| m.has_focus(id));
        if focused != self.input_focused {
            self.input_focused = focused;
        }

        let body = Rect::from_min_max(
            Pos2::new(rect.left() + 4.0, rect.top() + 32.0),
            Pos2::new(rect.right() - 14.0, input_rect.top() - 6.0),
        );
        let body_response = ui.interact(body, Id::new("arther-terminal-body"), Sense::click_and_drag());
        if body_response.clicked() || body_response.drag_started() {
            ctx.memory_mut(|m| m.request_focus(id));
        }

        let line_h = 19.0;
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let primary_pressed = ctx.input(|i| i.pointer.primary_pressed());
        let primary_down = ctx.input(|i| i.pointer.any_down());
        if primary_pressed
            && pointer.is_some_and(|p| body.contains(p))
            && !self.lines.is_empty()
        {
            if let Some(pos) = pointer {
                let line = self.line_at(pos, body, line_h);
                self.sel_anchor = Some(line);
                self.sel_cursor = Some(line);
                self.sel_dragging = true;
                self.follow = false;
            }
        }
        if self.sel_dragging {
            if primary_down {
                if let Some(pos) = pointer {
                    let pos = Pos2::new(
                        pos.x.clamp(body.left(), body.right()),
                        pos.y.clamp(body.top(), body.bottom() - 1.0),
                    );
                    self.sel_cursor = Some(self.line_at(pos, body, line_h));
                }
            } else {
                self.sel_dragging = false;
            }
        }

        if body_response.clicked() {
            self.sel_anchor = None;
            self.sel_cursor = None;
        }

        let full_clip = ui.clip_rect();
        ui.set_clip_rect(body);
        let total = self.lines.len() as f32 * line_h;
        let view_h = body.height();
        let max_scroll = (total + 80.0 - view_h).max(0.0);

        if body_response.hovered() {
            let dy = ctx.input(|i| i.smooth_scroll_delta.y);
            if dy != 0.0 {
                self.follow = false;
                if self.scroll_target >= f32::MAX / 2.0 {
                    self.scroll_target = self.scroll;
                }
                self.scroll_target = (self.scroll_target - dy).clamp(0.0, max_scroll);
            }
        }

        if self.follow {
            self.scroll = max_scroll;
            self.scroll_target = max_scroll;
        } else {
            self.scroll_target = self.scroll_target.clamp(0.0, max_scroll);
            self.scroll = fx::approach(self.scroll, self.scroll_target, 18.0, dt);
            if self.scroll >= max_scroll - 1.0 {
                self.follow = true;
            }
        }
        let first = (self.scroll / line_h).floor() as usize;
        let last = (((self.scroll + view_h) / line_h).ceil() as usize + 1).min(self.lines.len());
        let selection = self.selection();

        for i in first..last {
            let y = body.top() - self.scroll + i as f32 * line_h;
            if let Some((start, end)) = selection {
                if i >= start && i <= end {
                    painter.rect_filled(
                        Rect::from_min_size(
                            Pos2::new(body.left(), y + 1.0),
                            Vec2::new(body.width(), line_h - 2.0),
                        ),
                        2.0,
                        ca(theme.accent, 40),
                    );
                }
            }
            let line = &mut self.lines[i];
            let key = ((theme.mono_size.to_bits() as u64) << 32)
                ^ (line.kind as u64).wrapping_mul(0x9E37_79B9);
            if line.galley.is_none() || line.galley_key != key {
                let mut job = LayoutJob::default();
                job.wrap = TextWrapping::no_max_width();
                append_styled_line(&mut job, &line.spans, line.kind, theme);
                line.galley = Some(ui.fonts(|f| f.layout_job(job)));
                line.galley_key = key;
            }
            if let Some(galley) = line.galley.clone() {
                painter.galley(
                    Pos2::new(body.left(), y + (line_h - galley.size().y) * 0.5),
                    galley,
                    theme.text,
                );
            }
        }
        ui.set_clip_rect(full_clip);

        let input_center = input_rect.center();
        let prompt_x = input_rect.left() + 10.0;
        painter.text(
            Pos2::new(prompt_x, input_center.y + 0.5),
            Align2::LEFT_CENTER,
            "❯",
            theme.semibold(13.0),
            theme.accent,
        );
        let text_x = prompt_x + 20.0;
        let text_rect = Rect::from_min_size(
            Pos2::new(text_x, input_rect.top()),
            Vec2::new(input_rect.width() - 40.0, input_rect.height()),
        );
        let input_font = theme.mono(12.5);
        let empty = self.input.is_empty();
        let text_color = if empty {
            theme.text_faint
        } else {
            theme.text
        };
        let arabic_input = if empty {
            None
        } else {
            arabic::visual(&self.input)
        };
        let shown = if empty && !focused {
            "Type a command…".to_owned()
        } else if let Some(visual) = &arabic_input {
            visual.text.clone()
        } else {
            self.input.clone()
        };
        let galley = painter.layout_no_wrap(shown, input_font.clone(), text_color);
        painter.galley(
            Pos2::new(text_rect.left(), input_rect.top() + (input_rect.height() - galley.size().y) * 0.5),
            galley.clone(),
            text_color,
        );

        let caret_x = if let Some(visual) = &arabic_input {
            text_rect.left()
                + galley_char_x(&galley, visual.visual_col(self.input.chars().count()))
                + 1.0
        } else {
            text_rect.left() + galley.size().x + 1.0
        };
        if focused {

            let blink = 0.55 + 0.45 * ((now * 2.4).sin() * 0.5 + 0.5);
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(caret_x, input_center.y - 8.0),
                    Vec2::new(2.0, 16.0),
                ),
                1.0,
                ca(theme.accent, (255.0 * blink) as u8),
            );
        } else if !empty {
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(caret_x, input_center.y - 7.0),
                    Vec2::new(2.0, 14.0),
                ),
                1.0,
                ca(theme.accent, 90),
            );
        }

        let cwd_text = shorten_path(&self.cwd);
        let cwd_size = painter.layout_no_wrap(cwd_text.clone(), theme.ui(10.5), Color32::WHITE).size();
        painter.text(
            Pos2::new(input_rect.right() - cwd_size.x, input_center.y + 0.5),
            Align2::RIGHT_CENTER,
            cwd_text,
            theme.ui(10.5),
            theme.text_muted,
        );
        if self.busy {
            let center = Pos2::new(input_rect.right() - cwd_size.x - 14.0, input_center.y);
            let r = 4.0;
            let mut pts = Vec::new();
            for i in 0..10 {
                let a = now as f32 * 4.0 + i as f32 / 10.0 * std::f32::consts::TAU;
                pts.push(center + Vec2::angled(a) * r);
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.4, ca(theme.accent, 200))));
        }

        if focused {
            let events = ctx.input(|i| i.events.clone());
            for event in &events {
                match event {
                    Event::Text(t) => {
                        self.sel_anchor = None;
                        self.sel_cursor = None;
                        self.input.push_str(t);
                    }
                    Event::Paste(t) => {
                        self.sel_anchor = None;
                        self.sel_cursor = None;
                        self.input.push_str(t);
                    }
                    Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => match key {
                        Key::Enter => {
                            let command = self.input.clone();
                            self.send_command(&command);
                        }
                        Key::Backspace => {
                            self.input.pop();
                        }
                        Key::ArrowUp => {
                            if !self.history.is_empty() && self.history_idx > 0 {
                                self.history_idx -= 1;
                                self.input = self.history[self.history_idx].clone();
                            }
                        }
                        Key::ArrowDown => {
                            if self.history_idx + 1 < self.history.len() {
                                self.history_idx += 1;
                                self.input = self.history[self.history_idx].clone();
                            } else {
                                self.history_idx = self.history.len();
                                self.input.clear();
                            }
                        }
                        Key::Escape => {
                            self.sel_anchor = None;
                            self.sel_cursor = None;
                            ctx.memory_mut(|m| m.surrender_focus(id));
                        }
                        _ => {
                            if modifiers.command {
                                match key {
                                    Key::C => {
                                        let text = self.selected_text();
                                        if text.is_empty() {

                                            self.interrupt();
                                        } else {
                                            ctx.copy_text(text);
                                        }
                                    }
                                    Key::A => self.select_all(),
                                    Key::L => self.clear(),
                                    Key::U => self.input.clear(),
                                    _ => {}
                                }
                            }
                        }
                    },
                    _ => {}
                }
            }
        }
    }

}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.kill();
    }
}

pub(crate) fn spawn_reader<R: Read + Send + 'static>(reader: R, tx: Sender<Vec<u8>>) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut buf = [0u8; 4096];
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
}

pub(crate) fn shorten_path(path: &str) -> String {
    if path.len() > 28 {
        let mut out: String = path.chars().rev().take(24).collect();
        out = out.chars().rev().collect();
        format!("…{out}")
    } else {
        path.to_owned()
    }
}

pub(crate) fn xterm256(n: u8) -> Color32 {
    if n < 16 {
        return ANSI_COLORS.get(n as usize).copied().unwrap_or(theme::c(0xD8E2F0));
    }
    if n < 232 {
        let n = n - 16;
        let r = (n / 36) % 6;
        let g = (n / 6) % 6;
        let b = n % 6;
        let conv = |v: u8| -> u8 {
            if v == 0 {
                0
            } else {
                55 + v * 40
            }
        };
        Color32::from_rgb(conv(r), conv(g), conv(b))
    } else {
        let v = 8 + (n - 232) * 10;
        Color32::from_rgb(v, v, v)
    }
}
