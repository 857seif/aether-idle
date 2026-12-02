use super::*;

pub fn brand_mark(painter: &Painter, rect: Rect, theme: &Theme, time: f64) {
    let center = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    let pulse = 0.5 + 0.5 * ((time as f32) * 1.2).sin();

    fx::radial(
        painter,
        center,
        r * 2.2,
        ca(theme.accent, (26.0 + pulse * 8.0) as u8),
        Color32::TRANSPARENT,
    );

    let top = center + Vec2::new(0.0, -r * 0.92);
    let right = center + Vec2::new(r * 0.78, 0.0);
    let bottom = center + Vec2::new(0.0, r * 0.92);
    let left = center + Vec2::new(-r * 0.78, 0.0);

    painter.add(Shape::convex_polygon(
        vec![top, right, center],
        ca(mix(theme.accent, white(255), 0.25), 220),
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![top, center, left],
        ca(theme.accent, 150),
        Stroke::NONE,
    ));

    painter.add(Shape::convex_polygon(
        vec![left, center, bottom],
        ca(mix(theme.iris, theme.accent_deep, 0.35), 190),
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![center, right, bottom],
        ca(theme.iris, 120),
        Stroke::NONE,
    ));

    painter.add(Shape::line(
        vec![top, right, bottom, left, top],
        Stroke::new(1.0, ca(white(255), 120)),
    ));

    painter.circle_filled(center, r * 0.09, ca(white(255), 220));
    fx::radial(
        painter,
        center,
        r * 0.42,
        ca(white(255), 48),
        Color32::TRANSPARENT,
    );

    let orbit = Rect::from_center_size(center, Vec2::new(rect.width() * 1.08, rect.height() * 0.62));
    painter.add(Shape::line(
        arc_points(orbit.center(), orbit.size() * 0.5, -0.35, 2.35, 22),
        Stroke::new(1.0, ca(theme.accent, 60)),
    ));
}

pub(crate) fn arc_points(center: Pos2, radius: Vec2, start: f32, end: f32, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let a = start + (end - start) * (i as f32 / steps as f32);
            center + Vec2::new(a.cos() * radius.x, a.sin() * radius.y)
        })
        .collect()
}

pub fn wordmark(painter: &Painter, left_top: Pos2, size: f32, theme: &Theme) {
    let font = theme.semibold(size);
    let text = "ARTHER";
    let letters: Vec<&str> = text.split("").filter(|s| !s.is_empty()).collect();
    let mut x = left_top.x;
    let n = letters.len().max(1) as f32;
    for (i, ch) in letters.iter().enumerate() {
        let t = i as f32 / (n - 1.0).max(1.0);
        let color = mix(theme.text, theme.accent, t * 0.9);
        let galley = painter.layout_no_wrap((*ch).to_owned(), font.clone(), color);
        painter.galley(Pos2::new(x, left_top.y), galley.clone(), color);
        x += galley.size().x + size * 0.26;
    }
}
