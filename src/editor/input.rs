use super::*;

pub(crate) fn clamp_to_editor(pos: Pos2, rect: Rect) -> Pos2 {
    Pos2::new(
        pos.x.clamp(rect.left(), rect.right() - 1.0),
        pos.y.clamp(rect.top(), rect.bottom() - 1.0),
    )
}

pub(crate) fn pos_to_line(
    pos: Pos2,
    rect: Rect,
    scroll_y: f32,
    line_h: f32,
    line_count: usize,
) -> usize {
    let y = (pos.y - rect.top() + scroll_y) / line_h;
    (y.floor().max(0.0) as usize).min(line_count.saturating_sub(1))
}

pub(crate) fn pos_to_cursor(
    ui: &Ui,
    doc: &Document,
    cache: &mut EditorCache,
    theme: &Theme,
    pos: Pos2,
    rect: Rect,
    scroll_x: f32,
    scroll_y: f32,
    line_h: f32,
    char_w: f32,
    text_left_base: f32,
) -> (usize, usize) {
    let line = pos_to_line(pos, rect, scroll_y, line_h, doc.line_count());
    let x = pos.x - (text_left_base - scroll_x);
    (
        line,
        column_at_x(ui, doc, cache, theme, line, x.max(0.0), char_w),
    )
}

pub(crate) fn caret_target(
    ui: &Ui,
    doc: &Document,
    cache: &mut EditorCache,
    theme: &Theme,
    rect: Rect,
    scroll_x: f32,
    scroll_y: f32,
    line_h: f32,
    char_w: f32,
    text_left_base: f32,
) -> Pos2 {
    Pos2::new(
        column_x(
            ui,
            doc,
            cache,
            theme,
            doc.cursor.line,
            doc.cursor.col,
            char_w,
            text_left_base - scroll_x,
        ),
        rect.top() - scroll_y + doc.cursor.line as f32 * line_h + line_h * 0.5,
    )
}

pub(crate) fn ensure_cursor_visible(
    ui: &Ui,
    doc: &mut Document,
    cache: &mut EditorCache,
    theme: &Theme,
    text_left_base: f32,
    view_h: f32,
    view_w: f32,
    line_h: f32,
    char_w: f32,
    max_scroll_y: f32,
    max_scroll_x: f32,
) {
    let cursor_y = doc.cursor.line as f32 * line_h;
    let margin = line_h * 2.0;
    if cursor_y < doc.scroll_target.y + margin {
        doc.scroll_target.y = (cursor_y - margin).max(0.0);
    } else if cursor_y + line_h > doc.scroll_target.y + view_h - margin {
        doc.scroll_target.y = (cursor_y + line_h + margin - view_h).min(max_scroll_y);
    }
    doc.scroll_target.y = doc.scroll_target.y.clamp(0.0, max_scroll_y);
    let cursor_x = column_x(
        ui,
        doc,
        cache,
        theme,
        doc.cursor.line,
        doc.cursor.col,
        char_w,
        0.0,
    ) - text_left_base;
    if cursor_x < doc.scroll_target.x + 60.0 {
        doc.scroll_target.x = (cursor_x - 60.0).max(0.0);
    } else if cursor_x > doc.scroll_target.x + view_w - 80.0 {
        doc.scroll_target.x = (cursor_x - view_w + 80.0).min(max_scroll_x);
    }
    doc.scroll_target.x = doc.scroll_target.x.clamp(0.0, max_scroll_x);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_key(
    ui: &Ui,
    doc: &mut Document,
    runtime: &mut EditorRuntime,
    theme: &Theme,
    key: Key,
    mods: &egui::Modifiers,
    rect: Rect,
    scroll_x: f32,
    scroll_y: f32,
    view_h: f32,
    line_h: f32,
    char_w: f32,
    text_left_base: f32,
    now: f64,
    _dt: f32,
) -> bool {
    let _ = (theme, rect, scroll_x, scroll_y, view_h, line_h, char_w, text_left_base, _dt);
    let ctx = ui.ctx();
    let shift = mods.shift;
    let cmd = mods.command;
    let mut handled = true;

    if cmd {
        match key {
            Key::A => doc.select_all(),
            Key::C => {
                let text = if doc.has_selection() {
                    doc.selected_text()
                } else {

                    doc.line(doc.cursor.line).to_owned()
                };
                if !text.is_empty() {
                    ctx.copy_text(text);
                }
            }
            Key::X => {
                if doc.has_selection() {
                    let text = doc.selected_text();
                    if !text.is_empty() {
                        ctx.copy_text(text);
                        doc.backspace(now);
                    }
                } else {

                    let line = doc.cursor.line;
                    let text = doc.line(line).to_owned();
                    if !text.is_empty() {
                        ctx.copy_text(text);
                        doc.select_line_at(line);
                        doc.backspace(now);
                    }
                }
            }
            Key::V => {

                ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            }
            Key::Z => {
                if shift {
                    doc.redo(now);
                } else {
                    doc.undo(now);
                }
            }
            Key::Y => {
                doc.redo(now);
            }
            Key::D => {
                doc.duplicate_line(true, now);
            }
            Key::Backspace => {
                doc.delete_word_backward(now);
            }
            Key::Enter => {
                doc.insert_line_below(now);
            }
            Key::Slash => {
                doc.toggle_comment(now);
            }

            Key::OpenBracket if shift => {
                doc.toggle_fold(now);
            }

            Key::K if shift => {
                doc.delete_line(now);
            }

            Key::L => {
                let line = doc.cursor.line;
                doc.select_line_at(line);
            }
            Key::ArrowLeft => doc.move_word(-1, shift),
            Key::ArrowRight => doc.move_word(1, shift),
            Key::J => doc.join_lines(now),
            Key::M if shift => doc.select_bracket_block(now),
            Key::Home => doc.move_doc(false, shift),
            Key::End => doc.move_doc(true, shift),
            Key::ArrowUp => doc.move_vertical(-1, shift),
            Key::ArrowDown => doc.move_vertical(1, shift),
            _ => handled = false,
        }
    } else {
        match key {
            Key::ArrowLeft => doc.move_horizontal(-1, shift, false),
            Key::ArrowRight => doc.move_horizontal(1, shift, false),
            Key::ArrowUp => {
                if mods.alt && shift {
                    doc.duplicate_line(false, now);
                } else if mods.alt {
                    doc.move_line(-1, now);
                } else {
                    doc.move_vertical(-1, shift);
                }
            }
            Key::ArrowDown => {
                if mods.alt && shift {
                    doc.duplicate_line(true, now);
                } else if mods.alt {
                    doc.move_line(1, now);
                } else {
                    doc.move_vertical(1, shift);
                }
            }
            Key::Home => doc.move_home(shift),
            Key::End => doc.move_end(shift),
            Key::PageUp => {
                let steps = ((view_h / line_h).max(1.0) as usize).max(1);
                let dir = if shift { -1 } else { -1 };
                let target = doc
                    .cursor
                    .line
                    .saturating_sub(steps);
                doc.set_cursor(Cursor::new(target, doc.cursor.col), false);
                let _ = dir;
            }
            Key::PageDown => {
                let steps = ((view_h / line_h).max(1.0) as usize).max(1);
                let target = (doc.cursor.line + steps).min(doc.line_count().saturating_sub(1));
                doc.set_cursor(Cursor::new(target, doc.cursor.col), false);
            }
            Key::Enter => {
                doc.newline(now);
            }
            Key::Tab => {
                doc.indent_selection(shift, now);
            }
            Key::Backspace => {
                if mods.alt || mods.mac_cmd {
                    doc.delete_word_backward(now);
                } else {
                    doc.backspace(now);
                }
            }
            Key::Delete => {
                doc.delete_forward(now);
            }
            Key::Escape => {
                doc.anchor = None;
                if let Some(id) = ctx.memory(|m| m.focused()) {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
            }
            _ => handled = false,
        }
    }
    let _ = runtime;
    handled
}
