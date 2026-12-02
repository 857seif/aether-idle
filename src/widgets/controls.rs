use super::*;

pub fn measure(ui: &Ui, text: &str, font: FontId) -> Vec2 {
    ui.fonts(|f| {
        f.layout_no_wrap(text.to_owned(), font, Color32::WHITE)
            .size()
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn soft_button(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    glyph: Option<Icon>,
    kind: ButtonKind,
    height: f32,
) -> Response {
    let font = theme.medium(12.5);
    let text_size = measure(ui, label, font.clone());
    let icon_w = if glyph.is_some() { 18.0 } else { 0.0 };
    let width = text_size.x + icon_w + 30.0;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let id = response.id;
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.15);
    let press = if response.is_pointer_button_down_on() {
        0.5
    } else {
        0.0
    };
    let glow = hover * (1.0 - press * 0.4);
    let painter = ui.painter();
    let radius = 9.0;

    match kind {
        ButtonKind::Primary => {
            painter.rect_filled(rect, radius, ca(theme.accent, (26.0 + 16.0 * hover) as u8));
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, ca(theme.accent, (80.0 + 70.0 * hover) as u8)),
                StrokeKind::Inside,
            );
            fx::glow_rect(&painter, rect, radius, theme.accent, 9.0, glow * 0.7);
            fx::vgrad(
                painter,
                rect,
                ca(white(255), (10.0 + 8.0 * hover) as u8),
                Color32::TRANSPARENT,
            );
        }
        ButtonKind::Secondary => {
            painter.rect_filled(rect, radius, ca(white(255), (9.0 + 10.0 * hover) as u8));
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, ca(white(255), (20.0 + 22.0 * hover) as u8)),
                StrokeKind::Inside,
            );
        }
        ButtonKind::Ghost => {
            painter.rect_filled(rect, radius, ca(white(255), (8.0 * hover) as u8));
        }
        ButtonKind::Danger => {
            painter.rect_filled(rect, radius, ca(theme.error, (18.0 + 18.0 * hover) as u8));
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, ca(theme.error, (70.0 + 50.0 * hover) as u8)),
                StrokeKind::Inside,
            );
        }
    }

    let text_color = match kind {
        ButtonKind::Primary => mix(theme.accent, white(255), 0.55),
        ButtonKind::Danger => mix(theme.error, white(255), 0.4),
        _ => mix(theme.text_dim, theme.text, hover),
    };
    let mut cursor_x = rect.center().x - (text_size.x + icon_w) * 0.5;
    if let Some(glyph) = glyph {
        let icon_rect = Rect::from_center_size(
            Pos2::new(cursor_x + 7.0, rect.center().y),
            Vec2::splat(15.0),
        );
        icon(painter, icon_rect, glyph, text_color);
        cursor_x += icon_w;
    }
    painter.text(
        Pos2::new(cursor_x, rect.center().y + 0.5),
        Align2::LEFT_CENTER,
        label,
        font,
        text_color,
    );
    response
}

pub fn icon_button(
    ui: &mut Ui,
    theme: &Theme,
    glyph: Icon,
    size: f32,
    active: bool,
    tooltip: Option<&str>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id.with("h"), response.hovered(), 0.14);
    let painter = ui.painter();
    if hover > 0.01 || active {
        painter.rect_filled(
            rect.shrink(2.0),
            7.0,
            ca(white(255), (9.0 * hover + if active { 8.0 } else { 0.0 }) as u8),
        );
    }
    let color = if active {
        theme.accent
    } else {
        mix(theme.text_muted, theme.text, hover)
    };
    icon(painter, rect.shrink(size * 0.28), glyph, color);
    if hover > 0.05 && !active {
        fx::radial(
            painter,
            rect.center(),
            size * 0.5,
            ca(theme.accent, (10.0 * hover) as u8),
            Color32::TRANSPARENT,
        );
    }
    if let Some(text) = tooltip {
        if response.hovered() {
            tooltip_at(ui.ctx(), theme, rect, text);
        }
    }
    response
}

pub fn switch_at(painter: &egui::Painter, rect: egui::Rect, _on: bool, theme: &Theme, t_anim: f32) {
    let track = Rect::from_center_size(rect.center(), Vec2::new(36.0, 20.0));
    painter.rect_filled(track, 10.0, mix(theme.raised, ca(theme.accent, 60), t_anim));
    painter.rect_stroke(
        track,
        10.0,
        Stroke::new(
            1.0,
            mix(theme.hairline_hi, ca(theme.accent, 150), t_anim),
        ),
        StrokeKind::Inside,
    );
    let knob_x = track.left() + 10.0 + t_anim * (track.width() - 20.0);
    let knob = Pos2::new(knob_x, track.center().y);
    if t_anim > 0.6 {
        fx::radial(
            painter,
            knob,
            13.0,
            ca(theme.accent, 40),
            Color32::TRANSPARENT,
        );
    }
    painter.circle_filled(knob, 7.0, mix(theme.text_muted, white(255), t_anim));
}

pub fn switch(ui: &mut Ui, theme: &Theme, on: &mut bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(38.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    let t = ui.ctx().animate_bool_with_time(
        response.id.with("switch"),
        *on,
        0.22,
    );
    let painter = ui.painter();
    let track = Rect::from_center_size(rect.center(), Vec2::new(36.0, 20.0));
    painter.rect_filled(
        track,
        10.0,
        mix(theme.raised, ca(theme.accent, 60), t),
    );
    painter.rect_stroke(
        track,
        10.0,
        Stroke::new(
            1.0,
            mix(theme.hairline_hi, ca(theme.accent, 150), t),
        ),
        StrokeKind::Inside,
    );
    let knob_x = track.left() + 10.0 + t * (track.width() - 20.0);
    let knob = Pos2::new(knob_x, track.center().y);
    if *on {
        fx::radial(
            painter,
            knob,
            14.0,
            ca(theme.accent, 40),
            Color32::TRANSPARENT,
        );
    }
    painter.circle_filled(knob, 7.0, mix(theme.text_muted, white(255), t));
    response
}

pub fn segmented(
    ui: &mut Ui,
    theme: &Theme,
    options: &[&str],
    selected: usize,
    width: Option<f32>,
) -> Option<usize> {
    let font = theme.medium(11.0);
    let mut widths = Vec::new();
    let mut total = 0.0;
    for opt in options {
        let w = measure(ui, opt, font.clone()).x + 24.0;
        widths.push(w);
        total += w;
    }
    let width = width.unwrap_or(total).max(total);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 8.0, ca(theme.void, 140));
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, theme.hairline),
        StrokeKind::Inside,
    );

    let extra = (width - total).max(0.0);
    let start = rect.left() + extra * 0.5;
    let mut x = start;
    let mut hit = None;
    let mut pill: Option<Rect> = None;
    for (i, opt) in options.iter().enumerate() {
        let w = widths[i];
        let item = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(w, rect.height()));
        let response = ui.interact(item, ui.id().with(("seg", i)), Sense::click());
        if response.clicked() {
            hit = Some(i);
        }
        let selected_pill = selected == i;
        if selected_pill {
            pill = Some(item);
        }
        let color = if selected_pill {
            mix(theme.text, white(255), 0.2)
        } else {
            mix(
                theme.text_muted,
                theme.text,
                ui.ctx()
                    .animate_bool_with_time(response.id.with("h"), response.hovered(), 0.12),
            )
        };
        painter.text(
            item.center(),
            Align2::CENTER_CENTER,
            *opt,
            font.clone(),
            color,
        );
        x += w;
    }
    if let Some(pill) = pill {
        let glow = ca(theme.accent, 34);
        painter.rect_filled(
            pill.shrink2(Vec2::new(3.0, 3.0)),
            6.0,
            ca(theme.accent, 26),
        );
        painter.rect_stroke(
            pill.shrink2(Vec2::new(3.0, 3.0)),
            6.0,
            Stroke::new(1.0, glow),
            StrokeKind::Inside,
        );
    }
    hit
}
