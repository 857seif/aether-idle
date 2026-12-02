use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Files,
    Search,
    Branch,
    Blocks,
    Settings,
    ChevronRight,
    ChevronDown,
    ChevronLeft,
    Close,
    Minimize,
    Maximize,
    Restore,
    Plus,
    Minus,
    Folder,
    FolderOpen,
    Terminal,
    Play,
    Trash,
    Bell,
    ArrowRight,
    Dot,
    Check,
    Layout,
    Sparkle,
    Sliders,
    Refresh,
    Collapse,
    External,
    Copy,
    Save,
    Split,
    More,
    Warning,
    Error,
    Stop,
    Eye,
    Command,
    File,
    Download,
    FolderPlus,
    Layers,
}

pub fn icon(painter: &Painter, rect: Rect, glyph: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    let w = (size * 0.085).clamp(1.1, 1.8);
    let stroke = Stroke::new(w, color);
    let center = rect.center();
    let p = |x: f32, y: f32| center + Vec2::new(x, y) * (size * 0.5);
    let line = |a: Pos2, b: Pos2| {
        painter.line_segment([a, b], stroke);
    };
    let path = |pts: Vec<Pos2>, close: bool| {
        let mut points = pts;
        if close {
            if let Some(first) = points.first().copied() {
                points.push(first);
            }
        }
        painter.add(Shape::line(points, stroke));
    };

    match glyph {
        Icon::Files => {
            let r = Rect::from_center_size(p(0.03, 0.05), Vec2::splat(size * 0.62));
            painter.rect_stroke(r, 2.0, stroke, StrokeKind::Middle);
            let r2 = Rect::from_center_size(p(-0.07, -0.07), Vec2::splat(size * 0.62));
            painter.rect_filled(r2, 2.0, Color32::TRANSPARENT);
            painter.add(Shape::line(
                vec![r2.left_top(), r2.left_bottom(), r2.right_bottom()],
                Stroke::new(w, color),
            ));
        }
        Icon::Search => {
            painter.circle_stroke(p(-0.08, -0.08), size * 0.27, stroke);
            line(p(0.12, 0.12), p(0.38, 0.38));
        }
        Icon::Branch => {
            painter.circle_stroke(p(-0.22, -0.26), size * 0.12, stroke);
            painter.circle_stroke(p(-0.22, 0.28), size * 0.12, stroke);
            painter.circle_stroke(p(0.24, 0.02), size * 0.12, stroke);
            let mut pts = vec![p(-0.22, -0.14), p(-0.22, 0.16), p(0.24, 0.02)];
            pts.push(p(0.24, -0.1));
            painter.add(Shape::line(pts, Stroke::new(w, color)));
        }
        Icon::Blocks => {
            let s = size * 0.24;
            painter.rect_stroke(
                Rect::from_center_size(p(-0.2, -0.2), Vec2::splat(s)),
                1.5,
                stroke,
                StrokeKind::Middle,
            );
            painter.rect_stroke(
                Rect::from_center_size(p(0.2, -0.2), Vec2::splat(s)),
                1.5,
                stroke,
                StrokeKind::Middle,
            );
            painter.rect_stroke(
                Rect::from_center_size(p(-0.2, 0.2), Vec2::splat(s)),
                1.5,
                stroke,
                StrokeKind::Middle,
            );
            painter.rect_filled(Rect::from_center_size(p(0.2, 0.2), Vec2::splat(s)), 1.5, color);
        }
        Icon::Settings | Icon::Sliders => {
            if glyph == Icon::Settings {
                painter.circle_stroke(center, size * 0.2, stroke);
                for i in 0..8 {
                    let a = i as f32 / 8.0 * std::f32::consts::TAU;
                    line(
                        center + Vec2::angled(a) * size * 0.3,
                        center + Vec2::angled(a) * size * 0.4,
                    );
                }
            } else {
                for (i, y) in [-0.26f32, 0.0, 0.26].iter().enumerate() {
                    line(p(-0.36, *y), p(0.36, *y));
                    let x = [-0.1, 0.18, -0.22][i];
                    painter.circle_filled(p(x, *y), size * 0.07, color);
                }
            }
        }
        Icon::ChevronRight => {
            path(vec![p(-0.12, -0.24), p(0.1, 0.0), p(-0.12, 0.24)], false);
        }
        Icon::ChevronDown => {
            path(vec![p(-0.24, -0.1), p(0.0, 0.12), p(0.24, -0.1)], false);
        }
        Icon::ChevronLeft => {
            path(vec![p(0.12, -0.24), p(-0.1, 0.0), p(0.12, 0.24)], false);
        }
        Icon::Close => {
            line(p(-0.24, -0.24), p(0.24, 0.24));
            line(p(0.24, -0.24), p(-0.24, 0.24));
        }
        Icon::Minimize => line(p(-0.28, 0.0), p(0.28, 0.0)),
        Icon::Maximize => {
            painter.rect_stroke(
                Rect::from_center_size(center, Vec2::splat(size * 0.46)),
                1.5,
                stroke,
                StrokeKind::Middle,
            );
        }
        Icon::Restore => {
            painter.rect_stroke(
                Rect::from_center_size(p(-0.06, 0.06), Vec2::splat(size * 0.4)),
                1.5,
                stroke,
                StrokeKind::Middle,
            );
            painter.add(Shape::line(
                vec![
                    p(-0.14, -0.06),
                    p(0.06, -0.06),
                    p(0.2, 0.08),
                    p(0.2, 0.24),
                ],
                Stroke::new(w, color),
            ));
        }
        Icon::Plus => {
            line(p(-0.26, 0.0), p(0.26, 0.0));
            line(p(0.0, -0.26), p(0.0, 0.26));
        }
        Icon::Minus => line(p(-0.24, 0.0), p(0.24, 0.0)),
        Icon::Folder | Icon::FolderOpen => {
            let w2 = size * 0.62;
            let h2 = size * 0.46;
            let r = Rect::from_center_size(center + Vec2::new(0.0, size * 0.06), Vec2::new(w2, h2));
            let tab = Rect::from_min_size(
                Pos2::new(r.left() + size * 0.06, r.top() - size * 0.12),
                Vec2::new(size * 0.26, size * 0.12),
            );
            if glyph == Icon::FolderOpen {
                painter.rect_filled(r.translate(Vec2::new(0.0, size * 0.02)), 2.0, ca(color, 36));
            }
            painter.rect_stroke(r, 2.5, stroke, StrokeKind::Middle);
            painter.add(Shape::line(
                vec![
                    Pos2::new(tab.left(), r.top() + 1.0),
                    Pos2::new(tab.left(), tab.top()),
                    Pos2::new(tab.right(), tab.top()),
                    Pos2::new(tab.right(), r.top() + 1.0),
                ],
                stroke,
            ));
        }
        Icon::Terminal => {
            let r = Rect::from_center_size(center, Vec2::new(size * 0.74, size * 0.6));
            painter.rect_stroke(r, 3.0, Stroke::new(w, color), StrokeKind::Middle);
            line(p(-0.18, -0.06), p(-0.05, 0.06));
            line(p(-0.05, 0.06), p(-0.18, 0.18));
            line(p(0.02, 0.18), p(0.19, 0.18));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![p(-0.2, -0.28), p(0.28, 0.0), p(-0.2, 0.28)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Stop => {
            painter.rect_filled(
                Rect::from_center_size(center, Vec2::splat(size * 0.34)),
                2.0,
                color,
            );
        }
        Icon::Trash => {
            line(p(-0.24, -0.2), p(0.24, -0.2));
            painter.add(Shape::line(
                vec![
                    p(-0.16, -0.3),
                    p(-0.16, -0.2),
                    p(-0.2, 0.3),
                    p(0.2, 0.3),
                    p(0.16, -0.2),
                    p(0.16, -0.3),
                    p(-0.16, -0.3),
                ],
                stroke,
            ));
            line(p(-0.08, -0.1), p(-0.06, 0.2));
            line(p(0.08, -0.1), p(0.06, 0.2));
        }
        Icon::Bell => {
            painter.add(Shape::line(
                vec![
                    p(-0.24, 0.12),
                    p(-0.16, 0.02),
                    p(-0.16, -0.14),
                    p(-0.1, -0.26),
                    p(0.0, -0.3),
                    p(0.12, -0.22),
                    p(0.16, -0.02),
                    p(0.2, 0.12),
                    p(-0.24, 0.12),
                ],
                stroke,
            ));
            painter.circle_filled(p(0.0, 0.24), size * 0.06, color);
        }
        Icon::ArrowRight => {
            line(p(-0.3, 0.0), p(0.3, 0.0));
            path(vec![p(0.1, -0.2), p(0.3, 0.0), p(0.1, 0.2)], false);
        }
        Icon::Dot => {
            painter.circle_filled(center, size * 0.13, color);
        }
        Icon::Check => path(vec![p(-0.28, 0.02), p(-0.08, 0.22), p(0.3, -0.22)], false),
        Icon::Layout => {
            let r = Rect::from_center_size(center, Vec2::new(size * 0.74, size * 0.62));
            painter.rect_stroke(r, 2.5, stroke, StrokeKind::Middle);
            line(
                Pos2::new(r.left() + r.width() * 0.38, r.top()),
                Pos2::new(r.left() + r.width() * 0.38, r.bottom()),
            );
        }
        Icon::Split => {
            let r = Rect::from_center_size(center, Vec2::new(size * 0.74, size * 0.62));
            painter.rect_stroke(r, 2.5, stroke, StrokeKind::Middle);
            line(
                Pos2::new(r.left(), r.center().y),
                Pos2::new(r.right(), r.center().y),
            );
        }
        Icon::Sparkle => {
            let pts = vec![
                p(0.0, -0.4),
                p(0.08, -0.08),
                p(0.4, 0.0),
                p(0.08, 0.08),
                p(0.0, 0.4),
                p(-0.08, 0.08),
                p(-0.4, 0.0),
                p(-0.08, -0.08),
                p(0.0, -0.4),
            ];
            painter.add(Shape::line(pts, Stroke::new(w * 0.9, color)));
        }
        Icon::Refresh => {
            let mut pts = Vec::new();
            for i in 0..=16 {
                let a = -0.4 + (i as f32 / 16.0) * (std::f32::consts::TAU * 0.78);
                pts.push(center + Vec2::angled(a) * size * 0.28);
            }
            painter.add(Shape::line(pts, stroke));
            line(p(0.2, -0.24), p(0.33, -0.02));
            line(p(0.2, -0.24), p(0.02, -0.16));
        }
        Icon::Collapse => {
            line(p(-0.3, -0.24), p(0.0, -0.24));
            line(p(-0.3, 0.24), p(0.0, 0.24));
            path(vec![p(0.28, -0.24), p(0.06, 0.0), p(0.28, 0.24)], false);
            path(vec![p(0.28, -0.24), p(0.06, 0.0), p(0.28, 0.24)], false);
        }
        Icon::External => {
            let r = Rect::from_center_size(center + Vec2::new(-0.06, 0.06), Vec2::splat(size * 0.46));
            painter.add(Shape::line(
                vec![
                    Pos2::new(r.right(), r.top()),
                    Pos2::new(r.right(), r.bottom()),
                    Pos2::new(r.left(), r.bottom()),
                    Pos2::new(r.left(), r.top()),
                    Pos2::new(center.x, center.y - size * 0.02),
                ],
                stroke,
            ));
            line(p(0.06, -0.06), p(0.34, -0.34));
            line(p(0.12, -0.34), p(0.34, -0.34));
            line(p(0.34, -0.34), p(0.34, -0.12));
        }
        Icon::Copy => {
            painter.rect_stroke(
                Rect::from_center_size(p(-0.06, 0.06), Vec2::splat(size * 0.4)),
                2.0,
                stroke,
                StrokeKind::Middle,
            );
            painter.add(Shape::line(
                vec![
                    p(-0.16, -0.06),
                    p(-0.16, -0.16),
                    p(0.06, -0.16),
                    p(0.06, 0.06),
                ],
                Stroke::new(w, color),
            ));
        }
        Icon::Save => {
            let r = Rect::from_center_size(center, Vec2::splat(size * 0.56));
            painter.rect_stroke(r, 3.0, stroke, StrokeKind::Middle);
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(center.x, r.top() + r.height() * 0.28),
                    Vec2::new(size * 0.24, size * 0.16),
                ),
                1.0,
                ca(color, 90),
            );
            painter.circle_filled(
                Pos2::new(center.x, r.bottom() - r.height() * 0.2),
                size * 0.08,
                color,
            );
        }
        Icon::More => {
            for x in [-0.22, 0.0, 0.22] {
                painter.circle_filled(p(x, 0.0), size * 0.055, color);
            }
        }
        Icon::Warning => {
            painter.add(Shape::line(
                vec![p(0.0, -0.32), p(0.34, 0.28), p(-0.34, 0.28), p(0.0, -0.32)],
                stroke,
            ));
            line(p(0.0, -0.1), p(0.0, 0.1));
            painter.circle_filled(p(0.0, 0.2), size * 0.045, color);
        }
        Icon::Error => {
            painter.circle_stroke(center, size * 0.3, stroke);
            line(p(-0.12, -0.12), p(0.12, 0.12));
            line(p(0.12, -0.12), p(-0.12, 0.12));
        }
        Icon::Eye => {
            let mut top = Vec::new();
            let mut bottom = Vec::new();
            for i in 0..=14 {
                let t = i as f32 / 14.0;
                let x = -0.32 + t * 0.64;
                let y = (1.0 - (x / 0.32).powi(2)).max(0.0).sqrt() * 0.2;
                top.push(p(x, -y));
                bottom.push(p(x, y));
            }
            painter.add(Shape::line(top, stroke));
            painter.add(Shape::line(bottom, stroke));
            painter.circle_filled(center, size * 0.09, color);
        }
        Icon::Command => {
            let r = Rect::from_center_size(center, Vec2::splat(size * 0.44));
            painter.rect_stroke(r, 3.0, stroke, StrokeKind::Middle);
            let o = size * 0.34;
            for (x, y) in [(-o, -o), (o, -o), (-o, o), (o, o)] {
                painter.circle_stroke(p(x * 0.72, y * 0.72), size * 0.08, stroke);
            }
        }
        Icon::File => {
            let r = Rect::from_center_size(center, Vec2::new(size * 0.5, size * 0.62));
            painter.add(Shape::line(
                vec![
                    Pos2::new(r.left(), r.bottom()),
                    Pos2::new(r.left(), r.top()),
                    Pos2::new(r.right() - size * 0.16, r.top()),
                    Pos2::new(r.right(), r.top() + size * 0.16),
                    Pos2::new(r.right(), r.bottom()),
                    Pos2::new(r.left(), r.bottom()),
                ],
                stroke,
            ));
            line(
                Pos2::new(r.right() - size * 0.16, r.top()),
                Pos2::new(r.right() - size * 0.16, r.top() + size * 0.16),
            );
        }
        Icon::Download => {
            line(p(0.0, -0.3), p(0.0, 0.14));
            path(vec![p(-0.2, -0.04), p(0.0, 0.16), p(0.2, -0.04)], false);
            line(p(-0.28, 0.3), p(0.28, 0.3));
        }
        Icon::FolderPlus => {
            let r = Rect::from_center_size(center, Vec2::new(size * 0.66, size * 0.5));
            painter.rect_stroke(r, 2.5, stroke, StrokeKind::Middle);
            line(p(-0.08, 0.0), p(0.08, 0.0));
            line(p(0.0, -0.08), p(0.0, 0.08));
        }
        Icon::Layers => {
            path(vec![p(0.0, -0.32), p(0.34, -0.12), p(0.0, 0.08), p(-0.34, -0.12), p(0.0, -0.32)], false);
            path(vec![p(-0.34, 0.1), p(0.0, 0.3), p(0.34, 0.1)], false);
        }
    }
}
