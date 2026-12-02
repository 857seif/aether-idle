use super::*;

pub(crate) fn paint_gutter(
    painter: &Painter,
    doc: &Document,
    theme: &Theme,
    rect: Rect,
    first_line: usize,
    last_line: usize,
    scroll_y: f32,
    line_h: f32,
    pointer: Option<Pos2>,
    text_left_base: f32,
    _focused: bool,
    logical_at: &dyn Fn(usize) -> usize,
    hidden: &[(usize, usize)],
    gutter_galleys: &mut HashMap<(usize, u8), Arc<Galley>>,
    _dt: f32,
) {
    let hover_line = pointer.and_then(|p| {
        if p.x < text_left_base {
            let row = ((p.y - rect.top() + scroll_y) / line_h).floor().max(0.0) as usize;
            Some(logical_at(row))
        } else {
            None
        }
    });
    let font = theme.mono(10.5);
    for row in first_line..=last_line {
        let line = logical_at(row);
        let y = rect.top() - scroll_y + row as f32 * line_h;
        let is_current = line == doc.cursor.line;
        let is_hover = Some(line) == hover_line;
        if is_hover && !is_current {
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.left() + 2.0, y + 1.0),
                    Vec2::new(text_left_base - rect.left() - 4.0, line_h - 2.0),
                ),
                4.0,
                ca(white(255), 10),
            );
        }
        let state = if is_current { 2 } else if is_hover { 1 } else { 0 };
        let color = if is_current {
            theme.gutter_active
        } else if is_hover {
            theme.text_muted
        } else {
            theme.gutter_text
        };
        let number = (line + 1).to_string();
        let galley = gutter_galleys
            .entry((line, state))
            .or_insert_with(|| painter.layout_no_wrap(number, font.clone(), color))
            .clone();
        let text_size = galley.size();
        painter.galley(
            Pos2::new(
                text_left_base - 14.0 - text_size.x,
                y + (line_h - text_size.y) * 0.5,
            ),
            galley,
            color,
        );

        if let Some(&(_, end)) = hidden.iter().find(|&&(start, _)| start == line) {
            let cx = text_left_base - text_size.x - 24.0;
            let cy = y + line_h * 0.5;
            let fold_color = if is_current { theme.accent } else { theme.text_muted };
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(12.0, 9.0)),
                2.5,
                ca(fold_color, 40),
            );
            painter.add(egui::Shape::line(
                vec![
                    Pos2::new(cx - 4.0, cy),
                    Pos2::new(cx + 4.0, cy),
                ],
                Stroke::new(1.2, fold_color),
            ));
            let count = end - line;
            let count_text = format!("{count}");
            let count_size = painter.layout_no_wrap(count_text.clone(), theme.mono(8.0), theme.text_faint).size();
            painter.text(
                Pos2::new(cx - 16.0 - count_size.x, cy),
                Align2::RIGHT_CENTER,
                count_text,
                theme.mono(8.0),
                theme.text_faint,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_minimap(
    painter: &Painter,
    doc: &Document,
    theme: &Theme,
    runtime: &mut EditorRuntime,
    rect: Rect,
    minimap_rect: Rect,
    mm_scale: f32,
    scroll_y: f32,
    view_h: f32,
    line_h: f32,
    _char_w: f32,
    pointer: Option<Pos2>,
    visible: &[usize],
) {
    painter.rect_filled(minimap_rect, 0.0, ca(Color32::BLACK, 46));
    painter.rect_filled(
        Rect::from_min_size(minimap_rect.left_top(), Vec2::new(1.0, minimap_rect.height())),
        0.0,
        ca(white(255), 12),
    );

    let size_key = (minimap_rect.width().to_bits(), minimap_rect.height().to_bits(), theme.mono_size.to_bits());
    let key = (doc.version, size_key.0, size_key.1 ^ size_key.2);
    if runtime.mm_key != key || runtime.mm_mesh.vertices.is_empty() {
        let mut mesh = Mesh::default();
        let mm_w = 1.15_f32;
        let stride = (visible.len() / 4200).max(1);
        let mut y = minimap_rect.top();
        let mut row = 0usize;
        while row < visible.len() && y < minimap_rect.bottom() {
            let i = visible[row];
            let line_y = minimap_rect.top() + row as f32 * line_h * mm_scale;
            if line_y > minimap_rect.bottom() {
                break;
            }
            let h = (line_h * mm_scale).clamp(1.0, 3.2);
            if i == doc.cursor.line {
                mesh.add_colored_rect(
                    Rect::from_min_size(
                        Pos2::new(minimap_rect.left(), line_y),
                        Vec2::new(minimap_rect.width(), h.max(2.0)),
                    ),
                    ca(theme.accent, 70),
                );
            }
            if let Some(tokens) = doc.tokens.get(i) {
                for token in tokens {
                    if matches!(token.kind, Kind::Plain) {
                        let text = doc.display_line(i);
                        let chunk = &text[token.start as usize..token.end as usize];
                        if chunk.trim().is_empty() {
                            continue;
                        }
                    }
                    let start = minimap_rect.left() + token.start as f32 * mm_w;
                    let width = ((token.end - token.start) as f32 * mm_w).min(2.2);
                    let color = theme.syntax(token.kind);
                    mesh.add_colored_rect(
                        Rect::from_min_size(Pos2::new(start, line_y), Vec2::new(width.max(0.6), h)),
                        ca(color, 96),
                    );
                }
            }
            y = line_y;
            row += stride;
        }
        runtime.mm_mesh = mesh;
        runtime.mm_key = key;
    }
    painter.add(egui::Shape::mesh(runtime.mm_mesh.clone()));

    let vp_y = minimap_rect.top() + scroll_y * mm_scale;
    let vp_h = (view_h * mm_scale).clamp(18.0, minimap_rect.height());
    let vp = Rect::from_min_size(
        Pos2::new(minimap_rect.left() + 2.0, vp_y),
        Vec2::new(minimap_rect.width() - 4.0, vp_h),
    );
    painter.rect_filled(vp, 3.0, ca(theme.accent, 22));
    painter.rect_stroke(
        vp,
        3.0,
        Stroke::new(1.0, ca(theme.accent, 60)),
        egui::StrokeKind::Inside,
    );

    fx::vgrad(
        &painter,
        Rect::from_min_size(minimap_rect.left_top(), Vec2::new(minimap_rect.width(), 22.0)),
        ca(Color32::BLACK, 60),
        Color32::TRANSPARENT,
    );
    fx::vgrad(
        &painter,
        Rect::from_min_size(
            Pos2::new(minimap_rect.left(), minimap_rect.bottom() - 22.0),
            Vec2::new(minimap_rect.width(), 22.0),
        ),
        Color32::TRANSPARENT,
        ca(Color32::BLACK, 60),
    );

    let _ = (rect, pointer);
}
