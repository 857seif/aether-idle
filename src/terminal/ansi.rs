use super::*;

pub(crate) const ANSI_COLORS: [Color32; 8] = [
    theme::c(0x2A3448),
    theme::c(0xFF9BA6),
    theme::c(0x93E8C6),
    theme::c(0xF0CE93),
    theme::c(0x8FC9FF),
    theme::c(0xD9A9F0),
    theme::c(0x93E8E8),
    theme::c(0xD8E2F0),
];

pub(crate) const ANSI_BRIGHT: [Color32; 8] = [
    theme::c(0x4E5B74),
    theme::c(0xFFB4BE),
    theme::c(0xB6F4DC),
    theme::c(0xFFE2B4),
    theme::c(0xB0DBFF),
    theme::c(0xE9C6FA),
    theme::c(0xB6F4F4),
    theme::c(0xFFFFFF),
];

pub(crate) fn galley_char_x(galley: &Galley, char_idx: usize) -> f32 {
    let Some(row) = galley.rows.first() else {
        return galley.size().x;
    };
    match row.glyphs.get(char_idx) {
        Some(glyph) => row.pos.x + glyph.pos.x,
        None => row
            .glyphs
            .last()
            .map(|glyph| row.pos.x + glyph.max_x())
            .unwrap_or(0.0),
    }
}

pub(crate) fn span_color(style: Style, kind: LineKind, theme: &Theme) -> Color32 {
    let mut color = style.fg.unwrap_or(match kind {
        LineKind::Error => theme.error,
        LineKind::System => theme.text_muted,
        LineKind::Command => theme.text,
        LineKind::Output => theme.text_dim,
    });
    if style.dim {
        color = mix(color, theme::c(0x000000), 0.35);
    }
    color
}

pub(crate) fn append_styled_line(job: &mut LayoutJob, spans: &[Span], kind: LineKind, theme: &Theme) {
    let full: String = spans.iter().map(|span| span.text.as_str()).collect();
    if let Some(visual) = arabic::visual(&full) {
        let mut chars: Vec<(char, Style)> = Vec::with_capacity(full.chars().count());
        for span in spans {
            for ch in span.text.chars() {
                chars.push((ch, span.style));
            }
        }
        if chars.len() == visual.v2l.len() {
            let shaped: Vec<char> = visual.text.chars().collect();
            let mut current_style: Option<Style> = None;
            let mut chunk = String::new();
            for (visual_idx, &logical_idx) in visual.v2l.iter().enumerate() {
                let style = chars[logical_idx].1;
                if current_style != Some(style) {
                    if !chunk.is_empty() {
                        job.append(
                            &chunk,
                            0.0,
                            TextFormat {
                                font_id: theme.mono(12.0),
                                color: span_color(current_style.unwrap(), kind, theme),
                                italics: current_style.unwrap().italic,
                                ..Default::default()
                            },
                        );
                        chunk.clear();
                    }
                    current_style = Some(style);
                }
                if let Some(ch) = shaped.get(visual_idx) {
                    chunk.push(*ch);
                }
            }
            if !chunk.is_empty() {
                job.append(
                    &chunk,
                    0.0,
                    TextFormat {
                        font_id: theme.mono(12.0),
                        color: span_color(current_style.unwrap(), kind, theme),
                        italics: current_style.unwrap().italic,
                        ..Default::default()
                    },
                );
            }
            return;
        }
    }

    for span in spans {
        let color = span_color(span.style, kind, theme);
        job.append(
            &span.text,
            0.0,
            TextFormat {
                font_id: theme.mono(12.0),
                color,
                italics: span.style.italic,
                ..Default::default()
            },
        );
    }
}
