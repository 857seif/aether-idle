use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use egui::{Context, Rect, ScrollArea, Ui, Vec2};

use crate::theme::Theme;

const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta";

const MAX_FILE_BYTES: usize = 200_000;

const MAX_TOOL_ROUNDS: usize = 8;

#[derive(Clone, PartialEq, Eq)]
pub enum Role {
    User,
    Model,

    Log,
}

#[derive(Clone)]
pub struct ChatMessage {
    pub role: Role,
    pub text: String,
}

struct TurnResult {
    reply: String,
    tool_log: Vec<String>,
    history: Vec<serde_json::Value>,
}

enum AiEvent {
    Models(Result<Vec<String>, String>),
    Turn(Result<TurnResult, String>),
}

pub struct AiPanel {

    pub open: bool,

    pub started: bool,
    pub api_key: String,
    pub models: Vec<String>,
    pub models_loading: bool,
    pub selected_model: String,
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub busy: bool,
    pub error: Option<String>,

    history: Vec<serde_json::Value>,
    rx: Option<Receiver<AiEvent>>,
}

impl Default for AiPanel {
    fn default() -> Self {
        Self {
            open: false,
            started: false,
            api_key: String::new(),
            models: Vec::new(),
            models_loading: false,
            selected_model: String::new(),
            messages: Vec::new(),
            input: String::new(),
            busy: false,
            error: None,
            history: Vec::new(),
            rx: None,
        }
    }
}

impl AiPanel {

    pub fn poll(&mut self, ctx: &Context) -> bool {
        let Some(rx) = &self.rx else { return false };
        let event = match rx.try_recv() {
            Ok(event) => event,
            Err(_) => return false,
        };
        let mut wrote_files = false;
        match event {
            AiEvent::Models(Ok(models)) => {
                self.models_loading = false;
                if models.is_empty() {
                    self.error = Some(
                        "That key worked, but no model there supports chat (generateContent)."
                            .into(),
                    );
                } else {

                    const DEFAULT_MODEL: &str = "gemini-3.1-flash-lite";
                    self.selected_model = if models.iter().any(|m| m == DEFAULT_MODEL) {
                        DEFAULT_MODEL.to_owned()
                    } else {
                        models[0].clone()
                    };
                    self.models = models;
                    self.started = true;
                    self.messages.push(ChatMessage {
                        role: Role::Log,
                        text: "Connected to Google AI Studio. Pick a model above and say hello."
                            .into(),
                    });
                }
            }
            AiEvent::Models(Err(e)) => {
                self.models_loading = false;
                self.error = Some(e);
            }
            AiEvent::Turn(Ok(turn)) => {
                self.busy = false;
                self.history = turn.history;
                for line in turn.tool_log {
                    if line.starts_with("Wrote ") {
                        wrote_files = true;
                    }
                    self.messages.push(ChatMessage { role: Role::Log, text: line });
                }
                self.messages.push(ChatMessage { role: Role::Model, text: turn.reply });
            }
            AiEvent::Turn(Err(e)) => {
                self.busy = false;
                self.error = Some(e);
            }
        }
        ctx.request_repaint();
        wrote_files
    }

    pub fn start_chat(&mut self) {
        let key = self.api_key.trim().to_owned();
        if key.is_empty() {
            self.error = Some("Paste a Google AI Studio API key first.".into());
            return;
        }
        self.error = None;
        self.models_loading = true;
        let (tx, rx) = channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(AiEvent::Models(list_models(&key)));
        });
    }

    pub fn disconnect(&mut self) {
        let open = self.open;
        *self = AiPanel { open, ..AiPanel::default() };
    }

    pub fn send(&mut self, project_root: Option<PathBuf>) {
        if self.busy || !self.started || self.input.trim().is_empty() {
            return;
        }
        let text = self.input.trim().to_owned();
        self.input.clear();
        self.messages.push(ChatMessage { role: Role::User, text: text.clone() });
        self.busy = true;
        self.error = None;

        let key = self.api_key.trim().to_owned();
        let model = self.selected_model.clone();
        let mut history = self.history.clone();
        history.push(serde_json::json!({ "role": "user", "parts": [{ "text": text }] }));

        let (tx, rx) = channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(AiEvent::Turn(run_turn(&key, &model, history, project_root)));
        });
    }

    pub fn draw(&mut self, ui: &mut Ui, theme: &Theme, rect: Rect, project_root: Option<PathBuf>) {
        let painter = ui.painter().clone();
        painter.rect_filled(rect, 0.0, theme.panel);
        painter.rect_filled(
            Rect::from_min_size(rect.left_top(), Vec2::new(1.0, rect.height())),
            0.0,
            theme.hairline_hi,
        );

        let inner = rect.shrink(14.0);
        let builder = egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::LEFT))
            .id_salt("ai-panel");
        let mut ui = ui.new_child(builder);
        let ui = &mut ui;

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("AI Assistant").color(theme.text).strong().size(15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✕").on_hover_text("Hide (Ctrl+1)").clicked() {
                    self.open = false;
                }
            });
        });
        ui.label(egui::RichText::new("Google AI Studio · Gemini").color(theme.text_muted).size(11.0));
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);

        if !self.started {
            self.draw_connect_screen(ui, theme);
            return;
        }

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Model").color(theme.text_dim).size(11.0));
            egui::ComboBox::from_id_salt("ai-model-pick")
                .selected_text(self.selected_model.clone())
                .show_ui(ui, |ui| {
                    for model in self.models.clone() {
                        ui.selectable_value(&mut self.selected_model, model.clone(), model);
                    }
                });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Disconnect").clicked() {
                    self.disconnect();
                }
            });
        });
        ui.add_space(6.0);

        if project_root.is_none() {
            ui.colored_label(
                theme.warning,
                "No project folder is open — file edits are disabled until you open one.",
            );
            ui.add_space(4.0);
        }
        if let Some(err) = self.error.clone() {
            ui.colored_label(theme.error, err);
            ui.add_space(4.0);
        }

        let reserved_below_chat = 96.0;
        let chat_h = (rect.height() - 150.0 - reserved_below_chat).max(100.0);
        ScrollArea::vertical()
            .id_salt("ai-chat-scroll")
            .max_height(chat_h)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for msg in &self.messages {
                    draw_message(ui, theme, msg);
                }
                if self.busy {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("ARther AI is thinking…")
                            .color(theme.text_muted)
                            .italics()
                            .size(12.0),
                    );
                }
            });

        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);

        let enter_sends = ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
        let edit_resp = ui.add(
            egui::TextEdit::multiline(&mut self.input)
                .hint_text("Ask the assistant to explain or edit the project…")
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        let send_clicked = ui
            .horizontal(|ui| {
                ui.add_enabled(!self.busy, egui::Button::new("Send")).clicked()
            })
            .inner;

        if !self.busy && (send_clicked || (enter_sends && edit_resp.has_focus())) {
            self.send(project_root);
        }
    }

    fn draw_connect_screen(&mut self, ui: &mut Ui, theme: &Theme) {
        ui.label(egui::RichText::new("API key").color(theme.text_dim).size(11.0));
        ui.add_space(4.0);
        ui.add(
            egui::TextEdit::singleline(&mut self.api_key)
                .password(true)
                .hint_text("Paste your Google AI Studio API key")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(10.0);
        if let Some(err) = self.error.clone() {
            ui.colored_label(theme.error, err);
            ui.add_space(8.0);
        }
        let label = if self.models_loading { "Connecting…" } else { "Start Chat" };
        ui.add_enabled_ui(!self.models_loading, |ui| {
            if ui
                .add_sized([ui.available_width(), 32.0], egui::Button::new(label))
                .clicked()
            {
                self.start_chat();
            }
        });
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(
                "Get a free key at aistudio.google.com/app/apikey, paste it above, then press Start Chat.",
            )
            .color(theme.text_faint)
            .size(11.0),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(
                "Once connected, the assistant can read and edit files in whatever project folder is open.",
            )
            .color(theme.text_faint)
            .size(11.0),
        );
    }
}

fn display_arabic_text(text: &str) -> String {
    text.split_inclusive('\n')
        .map(|segment| {
            let (line, newline) = segment.strip_suffix('\n').map(|s| (s, "\n")).unwrap_or((segment, ""));
            let visual = crate::arabic::visual(line).map(|v| v.text).unwrap_or_else(|| line.to_owned());
            format!("{visual}{newline}")
        })
        .fold(String::new(), |mut out, piece| { out.push_str(&piece); out })
}

fn draw_message(ui: &mut Ui, theme: &Theme, msg: &ChatMessage) {
    match msg.role {
        Role::User => {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("You").color(theme.accent).strong().size(11.0));
            let display = display_arabic_text(&msg.text);
            ui.label(egui::RichText::new(display).color(theme.text));
        }
        Role::Model => {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("ARther AI").color(theme.iris).strong().size(11.0));
            let display = display_arabic_text(&msg.text);
            ui.label(egui::RichText::new(display).color(theme.text));
        }
        Role::Log => {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("↳ {}", msg.text))
                    .color(theme.text_muted)
                    .italics()
                    .size(11.0),
            );
        }
    }
}

fn describe_ureq_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            let snippet: String = body.chars().take(300).collect();
            format!("Google AI Studio returned HTTP {code}: {snippet}")
        }
        ureq::Error::Transport(t) => format!("Network error reaching Google AI Studio: {t}"),
    }
}

fn list_models(key: &str) -> Result<Vec<String>, String> {
    let url = format!("{API_BASE}/models?key={key}");
    let resp = ureq::get(&url).call().map_err(describe_ureq_error)?;
    let body: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;

    let mut names = Vec::new();
    if let Some(models) = body.get("models").and_then(|m| m.as_array()) {
        for model in models {
            let supports_chat = model
                .get("supportedGenerationMethods")
                .and_then(|v| v.as_array())
                .map(|methods| methods.iter().any(|m| m.as_str() == Some("generateContent")))
                .unwrap_or(false);
            if !supports_chat {
                continue;
            }
            if let Some(name) = model.get("name").and_then(|v| v.as_str()) {
                names.push(name.strip_prefix("models/").unwrap_or(name).to_owned());
            }
        }
    }
    names.sort();
    names.dedup();
    const DEFAULT_MODEL: &str = "gemini-3.1-flash-lite";
    if let Some(pos) = names.iter().position(|name| name == DEFAULT_MODEL) {
        let preferred = names.remove(pos);
        names.insert(0, preferred);
    }
    Ok(names)
}

fn tool_declarations() -> serde_json::Value {
    serde_json::json!([{
        "functionDeclarations": [
            {
                "name": "list_files",
                "description": "List file paths inside the open project (optionally scoped to a sub-folder), relative to the project root.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "path": {
                            "type": "STRING",
                            "description": "Sub-folder to list, relative to the project root. Leave empty to list the whole project."
                        }
                    }
                }
            },
            {
                "name": "read_file",
                "description": "Read the full text contents of one file in the open project.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "path": { "type": "STRING", "description": "File path, relative to the project root." }
                    },
                    "required": ["path"]
                }
            },
            {
                "name": "write_file",
                "description": "Create a new file, or overwrite an existing one, with the given text content. Read the file first if it already exists so you don't accidentally delete unrelated content.",
                "parameters": {
                    "type": "OBJECT",
                    "properties": {
                        "path": { "type": "STRING", "description": "File path, relative to the project root." },
                        "content": { "type": "STRING", "description": "The complete new contents of the file." }
                    },
                    "required": ["path", "content"]
                }
            }
        ]
    }])
}

fn resolve_in_root(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel = rel.trim();
    let root_abs = root.canonicalize().map_err(|e| e.to_string())?;
    if rel.is_empty() {
        return Ok(root_abs);
    }
    let relative = Path::new(rel);
    if relative.is_absolute() || relative.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) {
        return Err("That path is outside the open project folder — refused.".into());
    }
    let candidate = root_abs.join(relative);

    let mut ancestor = candidate.as_path();
    while !ancestor.exists() {
        ancestor = ancestor.parent().ok_or_else(|| "Invalid project path".to_owned())?;
    }
    let ancestor_abs = ancestor.canonicalize().map_err(|e| e.to_string())?;
    if !ancestor_abs.starts_with(&root_abs) {
        return Err("That path is outside the open project folder — refused.".into());
    }
    Ok(candidate)
}

fn collect_files(dir: &Path, root: &Path, out: &mut Vec<String>, depth: u8) {
    if depth > 6 || out.len() >= 400 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if out.len() >= 400 {
            return;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, root, out, depth + 1);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

fn run_tool(name: &str, args: &serde_json::Value, root: Option<&Path>) -> (serde_json::Value, String) {
    let Some(root) = root else {
        return (
            serde_json::json!({ "error": "No project folder is open in ARther." }),
            format!("{name}: no project open"),
        );
    };
    match name {
        "list_files" => {
            let sub = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
            match resolve_in_root(root, sub) {
                Ok(dir) => {
                    let mut out = Vec::new();
                    collect_files(&dir, root, &mut out, 0);
                    let count = out.len();
                    (serde_json::json!({ "files": out }), format!("Listed {count} file(s)"))
                }
                Err(e) => (serde_json::json!({ "error": e }), format!("list_files failed: {e}")),
            }
        }
        "read_file" => {
            let Some(path) = args.get("path").and_then(|v| v.as_str()) else {
                return (serde_json::json!({ "error": "missing 'path'" }), "read_file: missing path".into());
            };
            match resolve_in_root(root, path) {
                Ok(full) => match std::fs::read_to_string(&full) {
                    Ok(content) => {
                        let truncated = content.len() > MAX_FILE_BYTES;
                        let content = if truncated {
                            content.chars().take(MAX_FILE_BYTES).collect()
                        } else {
                            content
                        };
                        (
                            serde_json::json!({ "content": content, "truncated": truncated }),
                            format!("Read {path}"),
                        )
                    }
                    Err(e) => (
                        serde_json::json!({ "error": e.to_string() }),
                        format!("read_file failed: {path} ({e})"),
                    ),
                },
                Err(e) => (serde_json::json!({ "error": e.clone() }), format!("read_file refused: {path} ({e})")),
            }
        }
        "write_file" => {
            let path = args.get("path").and_then(|v| v.as_str());
            let content = args.get("content").and_then(|v| v.as_str());
            let (Some(path), Some(content)) = (path, content) else {
                return (
                    serde_json::json!({ "error": "missing 'path' or 'content'" }),
                    "write_file: missing args".into(),
                );
            };
            match resolve_in_root(root, path) {
                Ok(full) => {
                    if let Some(parent) = full.parent() {
                        if let Err(e) = std::fs::create_dir_all(parent) {
                            return (serde_json::json!({ "error": e.to_string() }), format!("write_file failed: {path} ({e})"));
                        }
                    }
                    match std::fs::write(&full, content) {
                    Ok(()) => (
                        serde_json::json!({ "ok": true }),
                        format!("Wrote {path} ({} bytes)", content.len()),
                    ),
                    Err(e) => (
                        serde_json::json!({ "error": e.to_string() }),
                        format!("write_file failed: {path} ({e})"),
                    ),
                    }
                },
                Err(e) => (serde_json::json!({ "error": e.clone() }), format!("write_file refused: {path} ({e})")),
            }
        }
        other => (
            serde_json::json!({ "error": format!("unknown tool '{other}'") }),
            format!("Model asked for unknown tool '{other}'"),
        ),
    }
}

fn run_turn(
    key: &str,
    model: &str,
    mut history: Vec<serde_json::Value>,
    project_root: Option<PathBuf>,
) -> Result<TurnResult, String> {
    if model.trim().is_empty() {
        return Err("Pick a model first.".into());
    }
    let url = format!("{API_BASE}/models/{model}:generateContent?key={key}");

    let system_note = match &project_root {
        Some(p) => format!(
            "You are ARther's built-in coding assistant inside the user's code editor. The open project's root is '{}'. You have REAL filesystem tools: list_files, read_file, and write_file. Use them to inspect and edit the actual project, not merely suggest code. Before editing, inspect the relevant files and understand surrounding code; preserve unrelated work; write changes to disk; then report exact files changed and any tests run. If the user writes Arabic, reply in clear, correctly written Arabic (Egyptian colloquial when appropriate), never reverse Arabic characters, and keep code/paths in their original left-to-right form. If the user writes English, reply in English. Do not claim a file was changed unless write_file succeeded.",
            p.display()
        ),
        None => "You are ARther's built-in coding assistant. No project folder is open yet, so file tools are unavailable. Reply in the user's language; if they write Arabic, use clear correctly ordered Arabic. Ask them to open a project folder before making project-file edits."
            .to_owned(),
    };

    let mut tool_log = Vec::new();

    for _ in 0..MAX_TOOL_ROUNDS {
        let body = serde_json::json!({
            "contents": history,
            "tools": tool_declarations(),
            "systemInstruction": { "parts": [{ "text": system_note }] },
        });

        let resp = ureq::post(&url)
            .set("Content-Type", "application/json")
            .send_json(body)
            .map_err(describe_ureq_error)?;
        let data: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;

        let parts = data
            .get("candidates")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(|p| p.as_array())
            .cloned()
            .unwrap_or_default();

        if parts.is_empty() {
            let reason = data
                .get("promptFeedback")
                .map(|f| f.to_string())
                .or_else(|| data.get("candidates").and_then(|c| c.get(0)).and_then(|c| c.get("finishReason")).map(|r| r.to_string()));
            return Err(reason.unwrap_or_else(|| "Empty response from Gemini.".to_owned()));
        }

        history.push(serde_json::json!({ "role": "model", "parts": parts }));

        let mut calls = Vec::new();
        let mut text = String::new();
        for part in &parts {
            if let Some(call) = part.get("functionCall") {
                calls.push(call.clone());
            } else if let Some(t) = part.get("text").and_then(|v| v.as_str()) {
                text.push_str(t);
            }
        }

        if calls.is_empty() {
            return Ok(TurnResult { reply: text, tool_log, history });
        }

        let mut response_parts = Vec::new();
        for call in calls {
            let name = call.get("name").and_then(|v| v.as_str()).unwrap_or("").to_owned();
            let args = call.get("args").cloned().unwrap_or_else(|| serde_json::json!({}));
            let (result, log_line) = run_tool(&name, &args, project_root.as_deref());
            tool_log.push(log_line);
            response_parts.push(serde_json::json!({
                "functionResponse": { "name": name, "response": result }
            }));
        }
        history.push(serde_json::json!({ "role": "function", "parts": response_parts }));
    }

    Err("Stopped after too many tool calls for one message — ask again in a smaller step.".into())
}
