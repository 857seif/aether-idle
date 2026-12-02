use super::*;

pub fn keycap(painter: &Painter, rect: Rect, label: &str, theme: &Theme, accent: bool) {
    let alpha = if accent { 34 } else { 16 };
    painter.rect_filled(
        rect,
        4.0,
        ca(if accent { theme.accent } else { white(255) }, alpha),
    );
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, ca(white(255), if accent { 34 } else { 22 })),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme.medium(9.5),
        if accent {
            mix(theme.accent, white(255), 0.3)
        } else {
            theme.text_muted
        },
    );
}

pub fn tooltip_at(ctx: &Context, theme: &Theme, anchor: Rect, text: &str) {
    let pos = Pos2::new(anchor.center().x, anchor.bottom() + 8.0);
    Area::new(Id::new(("arther-tooltip", text)))
        .order(Order::Tooltip)
        .fixed_pos(pos)
        .pivot(Align2::CENTER_TOP)
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(ca(theme::c(0x0B0F17), 248))
                .stroke(Stroke::new(1.0, theme.hairline_hi))
                .corner_radius(8)
                .inner_margin(Margin::symmetric(9, 6))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 5],
                    blur: 18,
                    spread: 0,
                    color: ca(Color32::BLACK, 130),
                })
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(text)
                            .font(theme.medium(11.0))
                            .color(theme.text),
                    );
                });
        });
}

pub fn file_glyph(painter: &Painter, rect: Rect, lang: Language, dim: bool) {
    let tint = theme::c(lang.icon_tint());
    let alpha = if dim { 66 } else { 255 };
    let fill = ca(tint, (28.0 * (alpha as f32 / 255.0)) as u8);
    painter.rect_filled(rect, 3.0, fill);
    let border = if dim { 40 } else { 70 };
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, ca(tint, border)),
        StrokeKind::Inside,
    );
    let text = lang.monogram();
    let size = if text.chars().count() > 2 {
        rect.width() * 0.34
    } else if text.chars().count() == 2 {
        rect.width() * 0.38
    } else {
        rect.width() * 0.48
    };
    painter.text(
        rect.center() + Vec2::new(0.0, 0.4),
        Align2::CENTER_CENTER,
        text,
        FontId::new(size, egui::FontFamily::Name(std::sync::Arc::from(theme::name::MONO_BOLD))),
        ca(tint, alpha),
    );
}

pub fn folder_glyph(painter: &Painter, rect: Rect, open: bool) {
    let tint = theme::c(0xD7A96A);
    let r = Rect::from_center_size(
        rect.center() + Vec2::new(0.0, rect.height() * 0.06),
        Vec2::new(rect.width() * 0.74, rect.height() * 0.56),
    );
    let tab = Rect::from_min_size(
        Pos2::new(r.left(), r.top() - rect.height() * 0.14),
        Vec2::new(rect.width() * 0.34, rect.height() * 0.16),
    );
    let fill = if open { 56 } else { 34 };
    painter.rect_filled(r, 2.5, ca(tint, fill));
    painter.rect_filled(tab, 1.5, ca(tint, fill));
    painter.rect_stroke(
        r,
        2.5,
        Stroke::new(1.0, ca(tint, if open { 170 } else { 120 })),
        StrokeKind::Inside,
    );
    if open {
        painter.add(Shape::line(
            vec![
                Pos2::new(r.left() + 3.0, r.bottom() - 3.0),
                Pos2::new(r.left() + 7.0, r.center().y),
                Pos2::new(r.right() - 1.0, r.center().y),
            ],
            Stroke::new(1.0, ca(tint, 90)),
        ));
    }
}

pub fn sparkline(painter: &Painter, rect: Rect, values: &[f32], color: Color32) {
    if values.len() < 2 {
        return;
    }
    let max = values.iter().cloned().fold(0.0f32, f32::max).max(1.0);
    let min = values.iter().cloned().fold(f32::MAX, f32::min).min(max);
    let span = (max - min).max(1.0);
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + rect.width() * (i as f32 / (values.len() - 1) as f32);
            let y = rect.bottom() - ((v - min) / span) * rect.height() * 0.85 - rect.height() * 0.08;
            Pos2::new(x, y)
        })
        .collect();
    painter.add(Shape::line(pts, Stroke::new(1.0, color)));
}

pub fn status_dot(painter: &Painter, center: Pos2, color: Color32) {
    painter.circle_filled(center, 4.4, ca(color, 34));
    painter.circle_filled(center, 3.0, ca(color, 90));
    painter.circle_filled(center, 2.0, color);
}

pub fn accent_swatch(painter: &Painter, rect: Rect, accent: Accent, selected: bool, hover: f32) {
    let (main, deep) = accent.colors();
    let r = rect.shrink(3.0);
    fx::radial(&painter, r.center(), r.width() * 0.9, ca(main, (40.0 + 30.0 * hover) as u8), Color32::TRANSPARENT);
    painter.circle_filled(r.center(), r.width() * 0.34, main);
    painter.circle_filled(r.center() + Vec2::new(0.0, r.width() * 0.12), r.width() * 0.28, ca(deep, 180));
    if selected {
        painter.circle_stroke(
            r.center(),
            r.width() * 0.47,
            Stroke::new(1.4, ca(main, 220)),
        );
    }
}
