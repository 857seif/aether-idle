use super::*;

pub(crate) fn hash_line(text: &str, lang: crate::highlight::Language, size: f32, epoch: u64) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    (lang as u8).hash(&mut hasher);
    size.to_bits().hash(&mut hasher);
    epoch.hash(&mut hasher);
    hasher.finish()
}

pub(crate) fn format_for(theme: &Theme, kind: Kind) -> TextFormat {
    let (font, color) = match kind {
        Kind::Keyword => (theme.mono_med(theme.mono_size), theme.syntax(kind)),
        Kind::Control => (theme.mono_med(theme.mono_size), theme.syntax(kind)),
        Kind::Macro => (theme.mono_med(theme.mono_size), theme.syntax(kind)),
        Kind::Number => (theme.mono_med(theme.mono_size), theme.syntax(kind)),
        Kind::Constant => (theme.mono_med(theme.mono_size), theme.syntax(kind)),
        Kind::Comment | Kind::Doc => (theme.mono_italic(theme.mono_size), theme.syntax(kind)),
        Kind::Heading => (theme.mono_bold(theme.mono_size), theme.syntax(kind)),
        Kind::Plain => (theme.mono(theme.mono_size), theme.syntax(kind)),
        _ => (theme.mono(theme.mono_size), theme.syntax(kind)),
    };
    TextFormat {
        font_id: font,
        color,
        ..Default::default()
    }
}

pub(crate) fn layout_line(
    ui: &Ui,
    doc: &Document,
    cache: &mut EditorCache,
    theme: &Theme,
    line: usize,
) -> Arc<Galley> {
    let key = hash_line(doc.display_line(line), doc.lang, theme.mono_size, cache.epoch);
    if let Some(galley) = cache.galleys.get(&key) {
        return galley.clone();
    }
    let text = doc.display_line(line);
    let mut job = LayoutJob::default();
    job.wrap = TextWrapping::no_max_width();
    job.halign = Align::LEFT;
    job.justify = false;

    let plain = format_for(theme, Kind::Plain);
    if let Some(visual) = cache.bidi.get(text) {

        let kinds = char_kinds(text, doc, line);
        let chars: Vec<char> = visual.text.chars().collect();
        let mut current_kind: Option<Kind> = None;
        let mut chunk = String::new();
        for (visual_idx, &logical_idx) in visual.v2l.iter().enumerate() {
            let kind = kinds.get(logical_idx).copied().unwrap_or(Kind::Plain);
            if current_kind != Some(kind) {
                if !chunk.is_empty() {
                    job.append(&chunk, 0.0, format_for(theme, current_kind.unwrap()));
                    chunk.clear();
                }
                current_kind = Some(kind);
            }
            if let Some(ch) = chars.get(visual_idx) {
                chunk.push(*ch);
            }
        }
        if !chunk.is_empty() {
            job.append(&chunk, 0.0, format_for(theme, current_kind.unwrap()));
        }
        if job.is_empty() {
            job.append("", 0.0, plain);
        }
    } else {
        let tokens = doc.tokens.get(line).map(|t| t.as_slice()).unwrap_or(&[]);
        let mut pos = 0u32;
        for token in tokens {
            if token.start > pos {
                let gap = &text[pos as usize..token.start as usize];
                job.append(gap, 0.0, plain.clone());
            }
            if token.end > token.start {
                let chunk = &text[token.start as usize..token.end as usize];
                job.append(chunk, 0.0, format_for(theme, token.kind));
            }
            pos = token.end.max(pos);
        }
        if (pos as usize) < text.len() {
            job.append(&text[pos as usize..], 0.0, plain.clone());
        }
        if job.is_empty() {
            job.append("", 0.0, plain);
        }
    }

    let galley = ui.fonts(|f| f.layout_job(job));
    if cache.galleys.len() > 9000 {
        cache.galleys.clear();
    }
    cache.galleys.insert(key, galley.clone());
    galley
}

pub(crate) fn char_kinds(text: &str, doc: &Document, line: usize) -> Vec<Kind> {
    let count = text.chars().count();
    let mut kinds = vec![Kind::Plain; count];
    let Some(tokens) = doc.tokens.get(line) else {
        return kinds;
    };
    for token in tokens {
        let start_byte = (token.start as usize).min(text.len());
        let end_byte = (token.end as usize).min(text.len());
        let Some(start) = text.get(..start_byte).map(|prefix| prefix.chars().count()) else {
            continue;
        };
        let Some(end) = text.get(..end_byte).map(|prefix| prefix.chars().count()) else {
            continue;
        };
        for kind in kinds.iter_mut().take(end).skip(start) {
            *kind = token.kind;
        }
    }
    kinds
}

pub(crate) fn glyph_x(galley: &Galley, char_idx: usize, fallback: f32) -> f32 {
    let Some(row) = galley.rows.first() else {
        return char_idx as f32 * fallback;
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

pub(crate) fn glyph_at_x(galley: &Galley, x: f32, fallback: f32) -> usize {
    let Some(row) = galley.rows.first() else {
        return (x / fallback).max(0.0).round() as usize;
    };
    for (idx, glyph) in row.glyphs.iter().enumerate() {
        if x <= row.pos.x + glyph.max_x() {
            return idx;
        }
    }
    row.glyphs.len()
}

pub(crate) fn column_x(
    ui: &Ui,
    doc: &Document,
    cache: &mut EditorCache,
    theme: &Theme,
    line: usize,
    col: usize,
    char_w: f32,
    text_left: f32,
) -> f32 {
    let text = doc.display_line(line);
    if let Some(visual) = cache.bidi.get(text) {
        let galley = layout_line(ui, doc, cache, theme, line);
        return text_left + glyph_x(&galley, visual.visual_col(col), char_w);
    }
    text_left + doc.visual_column(line, col) as f32 * char_w
}

pub(crate) fn column_at_x(
    ui: &Ui,
    doc: &Document,
    cache: &mut EditorCache,
    theme: &Theme,
    line: usize,
    x: f32,
    char_w: f32,
) -> usize {
    let text = doc.display_line(line);
    if let Some(visual) = cache.bidi.get(text) {
        let galley = layout_line(ui, doc, cache, theme, line);
        return visual.logical_col(glyph_at_x(&galley, x, char_w));
    }
    doc.raw_column(line, (x / char_w).max(0.0).round() as usize)
}
