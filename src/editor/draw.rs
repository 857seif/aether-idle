use super::*;

#[allow(clippy::too_many_arguments)]
pub fn draw_editor(
    ui: &mut Ui,
    doc: &mut Document,
    cache: &mut EditorCache,
    theme: &Theme,
    rect: Rect,
    active: bool,
    minimap: bool,
    mod_mode: bool,
) {
    let ctx = ui.ctx().clone();
    let time = ctx.input(|i| i.time);
    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
    let now = time;

    let mut runtime = cache.runtimes.remove(&doc.id).unwrap_or_default();

    if cache.char_w <= 1.0 {
        let galley = ui.fonts(|f| {
            f.layout_no_wrap(
                "MMMMMMMMMM".to_owned(),
                theme.mono(theme.mono_size),
                Color32::WHITE,
            )
        });
        cache.char_w = galley.size().x / 10.0;
        let probe = ui.fonts(|f| {
            f.layout_no_wrap(
                "Ay{}_".to_owned(),
                theme.mono(theme.mono_size),
                Color32::WHITE,
            )
        });
        cache.glyph_h = probe.size().y;
    }
    let char_w = cache.char_w;
    let line_h = theme.line_height;

    let painter = ui.painter().with_clip_rect(rect);
    let full_clip = ui.clip_rect();
    let id = Id::new("arther-editor").with(doc.id);
    let overlay = ctx.data(|d| d.get_temp::<bool>(Id::new("arther-overlay")).unwrap_or(false));

    let response = ui.interact(rect, id, Sense::click_and_drag());

    let primary_pressed = ctx.input(|i| i.pointer.primary_pressed());
    let secondary_pressed = ctx.input(|i| i.pointer.secondary_pressed());
    let primary_down = ctx.input(|i| i.pointer.any_down());
    let can_edit = active && !overlay;

    if can_edit && response.is_pointer_button_down_on() {
        ctx.memory_mut(|m| m.request_focus(id));
        cache.focus_doc = Some(doc.id);
    }

    if !active || overlay {
        cache.focus_doc = None;
    } else if cache.focus_doc != Some(doc.id) {
        ctx.memory_mut(|m| m.request_focus(id));
        cache.focus_doc = Some(doc.id);
    }

    if ctx.input(|i| i.pointer.any_pressed()) {
        if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
            if !rect.contains(pos) && ctx.memory(|m| m.has_focus(id)) {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
        }
    }
    let has_focus = ctx.memory(|m| m.has_focus(id));
    if has_focus {

        ctx.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    tab: true,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                },
            )
        });
    }

    let minimap_enabled = minimap;
    let minimap_w = if minimap_enabled { MINIMAP_W } else { 0.0 };
    let text_left_base = rect.left() + GUTTER_W;
    let text_right = rect.right() - minimap_w - SCROLLBAR_W;
    let view_w = text_right - text_left_base;
    let view_h = rect.height();
    let content_h = doc.line_count().saturating_sub(doc.hidden_ranges().iter().map(|&(s, e)| e - s).sum::<usize>()) as f32 * line_h;
    let max_scroll_y = (content_h + 80.0 - view_h).max(0.0);
    let max_scroll_x = (doc.max_visual_width * char_w + 80.0 - view_w).max(0.0);

    let pointer = ctx.input(|i| i.pointer.interact_pos());
    let hovered = pointer.map(|p| rect.contains(p)).unwrap_or(false);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }
    let modifiers = ctx.input(|i| i.modifiers);

    if (hovered || has_focus) && !overlay {

        let delta = ctx.input(|i| i.smooth_scroll_delta);
        if delta != egui::Vec2::ZERO {
            if modifiers.shift {
                doc.scroll_target.x -= delta.y;
            } else {
                doc.scroll_target.y -= delta.y;
                doc.scroll_target.x -= delta.x;
            }
        }
    }
    doc.scroll_target.y = doc.scroll_target.y.clamp(0.0, max_scroll_y);
    doc.scroll_target.x = doc.scroll_target.x.clamp(0.0, max_scroll_x);
    doc.scroll = fx::approach_vec(doc.scroll, doc.scroll_target, 22.0, dt);

    let scroll_y = doc.scroll.y;
    let scroll_x = doc.scroll.x;

    runtime.hidden = doc.hidden_ranges().to_vec();
    let mut visible: Vec<usize> = Vec::with_capacity(doc.line_count());
    let mut skip_until: Option<usize> = None;
    for line in 0..doc.line_count() {
        if let Some(end) = skip_until {
            if line <= end { continue; }
            skip_until = None;
        }
        if let Some(&(_, end)) = runtime.hidden.iter().find(|&&(start, _)| start == line) {
            skip_until = Some(end);
        }
        visible.push(line);
    }
    let logical_at = |row: usize| -> usize { visible.get(row).copied().unwrap_or(row) };
    let row_at = |logical: usize| -> Option<usize> { visible.iter().position(|&l| l == logical) };

    if can_edit && ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary)) {
        if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()).filter(|p| rect.contains(*p)) {
            let (line, col) = pos_to_cursor(
                ui, doc, cache, theme, pos, rect, scroll_x, scroll_y, line_h, char_w,
                text_left_base,
            );
            let clicked = Cursor::new(line, col);
            let inside_selection = doc.selection().is_some_and(|(start, end)| start <= clicked && clicked <= end);
            if !inside_selection {
                doc.goto(line, col);
            }
            ctx.memory_mut(|m| m.request_focus(id));
            cache.focus_doc = Some(doc.id);
        }
    }

    let text_left = text_left_base - scroll_x;
    let first_line = (scroll_y / line_h).floor() as usize;
    let last_line = (((scroll_y + view_h) / line_h).ceil() as usize + 1).min(visible.len().saturating_sub(1));

    let minimap_rect = Rect::from_min_max(
        Pos2::new(rect.right() - minimap_w, rect.top()),
        Pos2::new(rect.right() - SCROLLBAR_W, rect.bottom()),
    );
    let mm_scale = if content_h > 1.0 {
        minimap_rect.height() / content_h
    } else {
        1.0
    };

    if can_edit && secondary_pressed {
        if let Some(pos) = pointer {
            if rect.contains(pos) && pos.x < rect.right() - SCROLLBAR_W {
                let (line, col) = pos_to_cursor(
                    ui, doc, cache, theme, pos, rect, scroll_x, scroll_y, line_h, char_w,
                    text_left_base,
                );
                let clicked = Cursor::new(line, col);
                let inside_selection = doc
                    .selection()
                    .is_some_and(|(start, end)| clicked >= start && clicked <= end);
                if !inside_selection {
                    doc.select_line_at(line);
                }
                ctx.memory_mut(|m| m.request_focus(id));
                cache.focus_doc = Some(doc.id);
            }
        }
    }

    let drag_pos = pointer.map(|p| clamp_to_editor(p, rect));
    if can_edit && primary_pressed {
        if let Some(pos) = pointer {

            let in_scrollbar = pos.x >= rect.right() - SCROLLBAR_W;
            if rect.contains(pos) && !in_scrollbar {
                let in_gutter = pos.x < text_left_base;
                let in_minimap = minimap_enabled && pos.x >= minimap_rect.left();
                runtime.dragging = false;
                runtime.gutter_anchor = None;
                runtime.mm_dragging = false;
                if in_minimap {
                    runtime.mm_dragging = true;
                    runtime.mm_last = pos;
                    let frac = ((pos.y - minimap_rect.top()) / minimap_rect.height()).clamp(0.0, 1.0);
                    doc.scroll_target.y =
                        (frac * content_h - view_h * 0.5).clamp(0.0, max_scroll_y);
                } else if in_gutter {
                    let row = pos_to_line(pos, rect, scroll_y, line_h, visible.len());
                    let line = logical_at(row);
                    doc.select_line_at(line);
                    runtime.gutter_anchor = Some(Cursor::new(line, 0));
                    runtime.dragging = true;
                    runtime.last_drag = pos;
                } else {
                    let (line, col) = pos_to_cursor(
                        ui, doc, cache, theme, pos, rect, scroll_x, scroll_y, line_h, char_w,
                        text_left_base,
                    );
                    let elapsed = now - runtime.click_time;
                    runtime.click_count =
                        if elapsed < 0.38 { runtime.click_count + 1 } else { 1 };
                    runtime.click_time = now;
                    if modifiers.shift {
                        let previous = doc.cursor;
                        doc.goto(line, col);
                        doc.anchor = Some(previous);
                    } else if runtime.click_count >= 3 {
                        doc.select_line_at(line);
                        runtime.gutter_anchor = Some(Cursor::new(line, 0));
                        runtime.click_count = 0;
                    } else if runtime.click_count == 2 {
                        doc.select_word_at(line, col);
                    } else {
                        doc.goto(line, col);
                    }
                    runtime.dragging = true;
                    runtime.last_drag = pos;
                }
            }
        }
    }

    if runtime.gutter_anchor.is_some() {
        if primary_down {
            if let Some(pos) = drag_pos {
                let row = pos_to_line(pos, rect, scroll_y, line_h, visible.len());
                let line = logical_at(row);
                let anchor = runtime.gutter_anchor.unwrap();
                let anchor = Cursor::new(anchor.line, 0);
                let (start, end) = if anchor.line <= line {
                    (anchor, Cursor::new(line, doc.line_len(line)))
                } else {
                    (Cursor::new(line, 0), Cursor::new(anchor.line, doc.line_len(anchor.line)))
                };
                doc.anchor = Some(start);
                doc.cursor = end;
                runtime.last_drag = pos;
            }
        } else {
            runtime.gutter_anchor = None;
            runtime.dragging = false;
        }
    }

    if runtime.dragging && runtime.gutter_anchor.is_none() {
        if primary_down {
            if let Some(pos) = drag_pos {
                if pos != runtime.last_drag {
                    let (line, col) = pos_to_cursor(
                        ui, doc, cache, theme, pos, rect, scroll_x, scroll_y, line_h, char_w,
                        text_left_base,
                    );
                    if doc.anchor.is_none() {
                        doc.anchor = Some(doc.cursor);
                    }
                    doc.cursor = Cursor::new(line, col);
                    runtime.last_drag = pos;
                }
            }
        } else {
            runtime.dragging = false;
            runtime.gutter_anchor = None;
        }
    }

    if runtime.mm_dragging {
        if ctx.input(|i| i.pointer.any_down()) {
            if let Some(pos) = pointer {
                let dy = pos.y - runtime.mm_last.y;
                runtime.mm_last = pos;
                doc.scroll_target.y = (doc.scroll_target.y + dy / mm_scale).clamp(0.0, max_scroll_y);
            }
        } else {
            runtime.mm_dragging = false;
        }
    }
    let _ = row_at;

    let vbar_track = Rect::from_min_max(
        Pos2::new(rect.right() - SCROLLBAR_W + 1.5, rect.top() + 6.0),
        Pos2::new(rect.right() - 1.5, rect.bottom() - 6.0),
    );
    let hbar_track = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - SCROLLBAR_W + 1.5),
        Pos2::new(rect.right() - minimap_w - SCROLLBAR_W, rect.bottom() - 1.5),
    );
    let vbar_hover = pointer.map(|p| vbar_track.contains(p)).unwrap_or(false);
    let hbar_hover = pointer.map(|p| hbar_track.contains(p)).unwrap_or(false);
    let vbar_visible = max_scroll_y > 1.0;
    let hbar_visible = max_scroll_x > 1.0;
    runtime.vbar.update(dt);
    runtime.hbar.update(dt);
    runtime
        .vbar
        .to(if vbar_visible && (vbar_hover || runtime.dragging) { 1.0 } else { 0.35 });
    runtime
        .hbar
        .to(if hbar_visible && (hbar_hover || runtime.dragging) { 1.0 } else { 0.35 });

    if vbar_visible && vbar_hover && ctx.input(|i| i.pointer.primary_down()) {
        if let Some(pos) = pointer {
            if pos != runtime.last_drag || response.drag_started() {
                let frac = ((pos.y - vbar_track.top()) / vbar_track.height()).clamp(0.0, 1.0);
                doc.scroll_target.y = frac * max_scroll_y;
            }
        }
    }

    response.context_menu(|ui| {
        if ui.button("Select All    Ctrl+A").clicked() {
            doc.select_all();
            ui.close();
        }
        ui.separator();
        let has_selection = doc.has_selection();
        if ui.button("Cut    Ctrl+X").clicked() {
            if has_selection {
                let text = doc.selected_text();
                if !text.is_empty() {
                    ctx.copy_text(text);
                    doc.backspace(now);
                }
            } else {
                let line = doc.cursor.line;
                ctx.copy_text(doc.line(line).to_owned());
                doc.select_line_at(line);
                doc.backspace(now);
            }
            ui.close();
        }
        if ui.button("Copy    Ctrl+C").clicked() {
            let text = if has_selection {
                doc.selected_text()
            } else {
                doc.line(doc.cursor.line).to_owned()
            };
            ctx.copy_text(text);
            ui.close();
        }
        if ui.button("Paste    Ctrl+V").clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            ui.close();
        }
        if ui.add_enabled(has_selection, egui::Button::new("Delete selection")).clicked() {
            doc.backspace(now);
            ui.close();
        }
        ui.separator();
        if ui.button("Copy Current Line").clicked() {
            ctx.copy_text(doc.line(doc.cursor.line).to_owned());
            ui.close();
        }
    });

    let events = ctx.input(|i| i.events.clone());
    let mut needs_scroll_fix = false;
    let mut cut_event_handled = false;

    if active && !has_focus {
        for event in &events {
            if let Event::Paste(text) = event {
                runtime.last_activity = now;
                runtime.type_burst_at = now;
                doc.insert_text(text, now);
                needs_scroll_fix = true;
            }
        }
    }
    if has_focus && active {
        for event in &events {
            match event {
                Event::Text(text) => {

                    if modifiers.command && !modifiers.alt {
                        continue;
                    }

                    let text: String = text.chars().filter(|c| !c.is_control() || *c == '\n').collect();
                    let text = &text;
                    if text.is_empty() {
                        continue;
                    }
                    runtime.last_activity = now;
                    runtime.type_burst_at = now;
                    if text.contains('\n') {
                        doc.insert_text(text, now);
                    } else {
                        for ch in text.chars() {
                            doc.type_char(ch, now);
                        }
                    }
                    needs_scroll_fix = true;
                }
                Event::Copy => {

                    let text = doc.selected_text();
                    if !text.is_empty() {
                        ctx.copy_text(text);
                    }
                }
                Event::Cut => {

                    let text = doc.selected_text();
                    if !text.is_empty() {
                        ctx.copy_text(text);
                        if doc.has_selection() {
                            doc.backspace(now);
                            needs_scroll_fix = true;
                            cut_event_handled = true;
                        }
                    }
                }
                Event::Paste(text) => {
                    runtime.last_activity = now;
                    runtime.type_burst_at = now;
                    doc.insert_text(text, now);
                    needs_scroll_fix = true;
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers: ev_mods,
                    ..
                } => {

                    if *key == Key::X && ev_mods.command && cut_event_handled {
                        continue;
                    }
                    if handle_key(
                        ui, doc, &mut runtime, theme, *key, ev_mods, rect, scroll_x, scroll_y,
                        view_h, line_h, char_w, text_left_base, now, dt,
                    ) {
                        runtime.last_activity = now;
                        needs_scroll_fix = true;
                    }
                }
                _ => {}
            }
        }
    }

    if needs_scroll_fix {
        ensure_cursor_visible(
            ui,
            doc,
            cache,
            theme,
            text_left_base,
            view_h,
            view_w,
            line_h,
            char_w,
            max_scroll_y,
            max_scroll_x,
        );
    }

    if has_focus && active {
        let target = caret_target(
            ui, doc, cache, theme, rect, scroll_x, scroll_y, line_h, char_w, text_left,
        );
        runtime.caret_x.to(target.x);
        runtime.caret_y.to(target.y);
    }
    runtime.caret_x.update(dt);
    runtime.caret_y.update(dt);
    let cycle = ((now % 1.05) / 1.05) as f32;
    runtime.blink = if now - runtime.last_activity < 0.45 {
        1.0
    } else if cycle < 0.5 {
        1.0
    } else {
        0.2 + 0.8 * ((1.0 - (cycle - 0.5) / 0.5).clamp(0.0, 1.0))
    };

    fx::vgrad(&painter, rect, theme::c(0x070A11), theme::c(0x05070C));

    fx::radial(
        &painter,
        Pos2::new(rect.left() + rect.width() * 0.2, rect.top()),
        rect.width() * 0.5,
        ca(theme.accent, 8),
        Color32::TRANSPARENT,
    );

    if let Some(cursor_row) = row_at(doc.cursor.line) {
        if cursor_row >= first_line && cursor_row <= last_line {
        let y = rect.top() - scroll_y + cursor_row as f32 * line_h;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(text_right - rect.left(), line_h)),
            4.0,
            theme.line_hl,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(rect.left() + 2.0, y + line_h * 0.5 - 8.0), Vec2::new(2.0, 16.0)),
            1.0,
            ca(theme.accent, 90),
        );
        }
    }

    if let Some((sel_start, sel_end)) = doc.selection() {
        let alpha = if has_focus { 40 } else { 24 };
        let first_sel = row_at(sel_start.line).unwrap_or(first_line).max(first_line);
        let last_sel = row_at(sel_end.line).unwrap_or(last_line).min(last_line);
        for row in first_sel..=last_sel {
            let line = logical_at(row);
            let is_start = line == sel_start.line;
            let is_end = line == sel_end.line;
            let line_len = doc.line_len(line);
            let start_col = if is_start { sel_start.col } else { 0 };
            let end_col = if is_end { sel_end.col } else { line_len };
            let y = rect.top() - scroll_y + row as f32 * line_h;

            if end_col <= start_col {

                if is_end {
                    continue;
                }

                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(text_left, y + 2.5),
                        Vec2::new(char_w * 0.45, line_h - 5.0),
                    ),
                    3.0,
                    ca(theme.accent, alpha),
                );
                continue;
            }

            let whole_line = start_col == 0 && end_col >= line_len;
            let x0 = column_x(
                ui, doc, cache, theme, line, start_col, char_w, text_left,
            )
            .min(text_right);
            let x1 = if whole_line {
                text_right
            } else {
                column_x(ui, doc, cache, theme, line, end_col, char_w, text_left).min(text_right)
            };
            let w = (x1 - x0).max(1.5);
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(x0, y + 2.5), Vec2::new(w, line_h - 5.0)),
                3.0,
                ca(theme.accent, alpha),
            );
            if is_start || is_end {
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x0, y + 2.5), Vec2::new(w, 1.0)),
                    0.0,
                    ca(theme.accent, 90),
                );
            }
        }
    }

    if doc.lang != crate::highlight::Language::Markdown {
        for row in first_line..=last_line {
            let line = logical_at(row);
            let text = doc.display_line(line);
            if text.trim().is_empty() {
                continue;
            }
            let indent = text
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .count();
            let y = rect.top() - scroll_y + row as f32 * line_h;
            for level in 0..indent.min(20) {
                let x = text_left + level as f32 * char_w;
                if x > text_right {
                    break;
                }
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x, y + 3.0), Vec2::new(1.0, line_h - 6.0)),
                    0.0,
                    ca(white(255), 7),
                );
            }
        }
    }

    ui.set_clip_rect(Rect::from_min_max(
        Pos2::new(rect.left(), rect.top()),
        Pos2::new(text_right, rect.bottom()),
    ));

    for row in first_line..=last_line {
        let line = logical_at(row);
        let y = rect.top() - scroll_y + row as f32 * line_h;
        let galley = layout_line(ui, doc, cache, theme, line);
        let gy = y + (line_h - galley.size().y) * 0.5;
        painter.galley(Pos2::new(text_left, gy), galley, Color32::WHITE);
    }

    if let Some((a, b)) = doc.bracket_match() {
        for cursor in [a, b] {
            let Some(row) = row_at(cursor.line) else { continue };
            if row < first_line || row > last_line {
                continue;
            }
            let x = column_x(
                ui, doc, cache, theme, cursor.line, cursor.col, char_w, text_left,
            );
            let y = rect.top() - scroll_y + row as f32 * line_h;
            let r = Rect::from_min_size(
                Pos2::new(x - 2.0, y + (line_h - char_w * 1.2) * 0.5),
                Vec2::new(char_w + 4.0, char_w * 1.2),
            );
            painter.rect_filled(r, 2.0, ca(theme.accent, 26));
            painter.rect_stroke(
                r,
                2.0,
                Stroke::new(1.0, ca(theme.accent, 110)),
                egui::StrokeKind::Inside,
            );
        }
    }

    ui.set_clip_rect(full_clip);

    if let Some(cursor_row) = row_at(doc.cursor.line) {
    if has_focus && cursor_row >= first_line && cursor_row <= last_line {
        let cx = column_x(
            ui,
            doc,
            cache,
            theme,
            doc.cursor.line,
            doc.cursor.col,
            char_w,
            text_left,
        );
        let target_y = rect.top() - scroll_y + cursor_row as f32 * line_h + line_h * 0.5;
        let cx = approach(runtime.caret_x.value, cx, 40.0, dt);
        let cy = approach(runtime.caret_y.value, target_y, 40.0, dt);
        let caret_h = line_h * 0.72;
        let caret_rect = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(2.0, caret_h));
        let alpha = (runtime.blink * 255.0) as u8;
        if alpha > 12 {
            if mod_mode {

                let pulse = 0.65 + 0.35 * (now * 7.0).sin().abs();
                fx::radial(
                    &painter,
                    caret_rect.center(),
                    22.0_f32 + pulse as f32 * 7.0,
                    ca(theme::c(0xFF6A2A), (42.0 * pulse) as u8),
                    Color32::TRANSPARENT,
                );
                fx::radial(
                    &painter,
                    caret_rect.center(),
                    12.0_f32 + pulse as f32 * 3.0,
                    ca(theme::c(0xFFC06A), (68.0 * pulse) as u8),
                    Color32::TRANSPARENT,
                );
            }
            fx::radial(
                &painter,
                caret_rect.center(),
                9.0,
                ca(theme.accent, (alpha as f32 * 0.35) as u8),
                Color32::TRANSPARENT,
            );
            painter.rect_filled(
                caret_rect,
                1.0,
                ca(mix(theme.accent, white(255), 0.2), alpha),
            );
        }
    }
    }

    if mod_mode {
        let cursor_row = row_at(doc.cursor.line).unwrap_or(0);
        let age = (now - runtime.type_burst_at) as f32;
        if (0.0..0.92).contains(&age) && has_focus {
            let cx = column_x(ui, doc, cache, theme, doc.cursor.line, doc.cursor.col, char_w, text_left);
            let cy = rect.top() - scroll_y + cursor_row as f32 * line_h + line_h * 0.5;
            let fade = (1.0 - age / 0.92).clamp(0.0, 1.0);
            let hot = theme::c(0xFFFFD0);
            let gold = theme::c(0xFFFF62);
            let orange = theme::c(0xFFFF3B);
            let red = theme::c(0xFF3A18);
            let palette = [hot, gold, orange, theme::c(0xFF8A25), red];

            for ring in 0..3 {
                let delay = ring as f32 * 0.105;
                let t = ((age - delay) / (0.72 - delay * 0.35)).clamp(0.0, 1.0);
                if age >= delay {
                    let radius = 5.0 + t * (30.0 + ring as f32 * 13.0);
                    let alpha = (155.0 * (1.0 - t) * fade) as u8;
                    painter.circle_stroke(
                        Pos2::new(cx, cy), radius,
                        Stroke::new(2.8 - ring as f32 * 0.55, ca(palette[ring], alpha)),
                    );
                    painter.circle_stroke(
                        Pos2::new(cx, cy), radius + 3.0,
                        Stroke::new(1.0, ca(red, (alpha as f32 * 0.48) as u8)),
                    );
                }
            }

            let throb = 0.65 + 0.35 * (age * 31.0).sin().abs();
            fx::radial(&painter, Pos2::new(cx, cy), 27.0 * throb, ca(orange, (70.0 * fade) as u8), Color32::TRANSPARENT);
            fx::radial(&painter, Pos2::new(cx, cy), 13.0 * throb, ca(hot, (120.0 * fade) as u8), Color32::TRANSPARENT);
            painter.circle_filled(Pos2::new(cx, cy), 3.2 * throb, ca(hot, (230.0 * fade) as u8));

            for i in 0..36 {
                let seed = i as f32;
                let phase = seed * 2.399 + age * (8.0 + (i % 7) as f32 * 1.7);
                let speed = 42.0 + (i % 9) as f32 * 13.0;
                let spread = 8.0 + (i % 6) as f32 * 3.0;
                let drift = phase.sin() * spread + phase.cos() * 5.0;
                let rise = age * speed;
                let pos = Pos2::new(cx + drift, cy - rise - (seed % 4.0) * age * 5.0);
                let radius = (0.8 + (i % 4) as f32 * 0.42) * (0.55 + fade * 0.8);
                let color = palette[i % palette.len()];
                if i % 3 == 0 {
                    let tail = Pos2::new(pos.x - phase.cos() * 5.0, pos.y + 8.0 + age * 4.0);
                    painter.line_segment([tail, pos], Stroke::new(radius * 1.8, ca(color, (150.0 * fade) as u8)));
                }
                painter.circle_filled(pos, radius * 2.8, ca(color, (42.0 * fade) as u8));
                painter.circle_filled(pos, radius, ca(color, (235.0 * fade) as u8));
            }

            for flame in 0..6 {
                let f = flame as f32;
                let sway = (age * 19.0 + f * 1.7).sin();
                let x0 = cx + (f - 2.5) * 3.2;
                let y0 = cy + 2.0;
                let x1 = x0 + sway * (5.0 + f);
                let y1 = cy - 13.0 - age * (20.0 + (flame % 3) as f32 * 8.0);
                let x2 = x1 + (age * 13.0 + f).cos() * 4.0;
                let y2 = y1 - 8.0;
                let alpha = (170.0 * fade) as u8;
                painter.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], Stroke::new(3.0, ca(orange, (alpha as f32 * 0.42) as u8)));
                painter.line_segment([Pos2::new(x1, y1), Pos2::new(x2, y2)], Stroke::new(1.25, ca(hot, alpha)));
            }

            let line_y = rect.top() - scroll_y + cursor_row as f32 * line_h + line_h - 2.0;
            let streak_w = (char_w * 3.0 + age * 118.0).min((rect.width() * 0.72).max(72.0));
            let left = (cx - streak_w * 0.5).max(rect.left());
            let streak = Rect::from_min_size(Pos2::new(left, line_y), Vec2::new(streak_w.min(rect.right() - left), 2.5));
            fx::glow_rect(&painter, streak, 2.0, gold, 12.0, fade * 0.95);
            painter.line_segment([streak.left_top(), streak.right_top()], Stroke::new(1.0, ca(hot, (210.0 * fade) as u8)));
        }

        if has_focus && cursor_row >= first_line && cursor_row <= last_line {

            let rail_red = theme::c(0xFF3A18);
            let rail_gold = theme::c(0xFFFF62);
            let rail_orange = theme::c(0xFFFF3B);
            let y = rect.top() - scroll_y + cursor_row as f32 * line_h + line_h - 1.0;
            let sweep = ((now as f32 * 0.72).sin() * 0.5 + 0.5) * rect.width();
            let x = rect.left() + sweep;
            let rail = Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(rect.width(), 1.0));
            painter.line_segment([rail.left_top(), rail.right_top()], Stroke::new(0.6, ca(rail_red, 22)));
            painter.line_segment([Pos2::new((x - 34.0).max(rect.left()), y), Pos2::new((x + 34.0).min(rect.right()), y)], Stroke::new(2.0, ca(rail_gold, 95)));
            fx::radial(&painter, Pos2::new(x, y), 12.0, ca(rail_orange, 42), Color32::TRANSPARENT);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    paint_gutter(
        &painter,
        doc,
        theme,
        rect,
        first_line,
        last_line,
        scroll_y,
        line_h,
        pointer,
        text_left_base,
        has_focus,
        &logical_at,
        &runtime.hidden,
        &mut cache.gutter_galleys,
        dt,
    );

    let margin_x = text_left + 100.0 * char_w;
    if margin_x < text_right {
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(margin_x, rect.top()),
                Vec2::new(1.0, rect.height()),
            ),
            0.0,
            ca(white(255), 9),
        );
    }

    if minimap_enabled {
        paint_minimap(
            &painter, doc, theme, &mut runtime, rect, minimap_rect, mm_scale,
            scroll_y, view_h, line_h, char_w, pointer, &visible,
        );
    }

    if vbar_visible {
        let alpha = (runtime.vbar.value * 200.0) as u8;
        painter.rect_filled(vbar_track, 3.0, ca(white(255), 6));
        let thumb_h = (view_h / content_h * vbar_track.height()).clamp(22.0, vbar_track.height());
        let frac = (scroll_y / max_scroll_y).clamp(0.0, 1.0);
        let thumb = Rect::from_min_size(
            Pos2::new(vbar_track.left() + 1.5, vbar_track.top() + frac * (vbar_track.height() - thumb_h)),
            Vec2::new(vbar_track.width() - 3.0, thumb_h),
        );
        painter.rect_filled(thumb, 2.5, ca(theme.accent, alpha.max(28)));
    }
    if hbar_visible {
        let alpha = (runtime.hbar.value * 200.0) as u8;
        painter.rect_filled(hbar_track, 3.0, ca(white(255), 6));
        let thumb_w = (view_w / (doc.max_visual_width * char_w + 80.0) * hbar_track.width()).clamp(26.0, hbar_track.width());
        let frac = (scroll_x / max_scroll_x).clamp(0.0, 1.0);
        let thumb = Rect::from_min_size(
            Pos2::new(hbar_track.left() + frac * (hbar_track.width() - thumb_w), hbar_track.top() + 1.5),
            Vec2::new(thumb_w, hbar_track.height() - 3.0),
        );
        painter.rect_filled(thumb, 2.5, ca(theme.accent, alpha.max(28)));
    }

    cache.runtimes.insert(doc.id, runtime);

    if has_focus {
        ctx.request_repaint_after(std::time::Duration::from_millis(30));
    }
}
