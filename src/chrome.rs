use egui::{Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::theme::{ca, Theme};
use crate::widgets::{self, Icon};

pub fn shorten_left(text: String, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        text
    } else {
        let tail: String = chars[chars.len() - (max_chars - 1)..].iter().collect();
        format!("…{tail}")
    }
}

pub fn draw_chip(
    painter: &egui::Painter,
    theme: &Theme,
    pos: Pos2,
    icon: Icon,
    text: &str,
    accent: bool,
) -> f32 {
    let font = theme.medium(9.0);
    let size = painter
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size();
    let width = size.x + 30.0;
    let rect = Rect::from_min_size(pos, Vec2::new(width, 15.0));
    let (fill, border, color) = if accent {
        (
            ca(theme.accent, 22),
            ca(theme.accent, 80),
            theme.accent,
        )
    } else {
        (
            ca(Color32::WHITE, 9),
            ca(Color32::WHITE, 22),
            theme.text_dim,
        )
    };
    painter.rect_filled(rect, 7.5, fill);
    painter.rect_stroke(rect, 7.5, Stroke::new(1.0, border), StrokeKind::Inside);
    let glyph = Rect::from_center_size(
        Pos2::new(rect.left() + 9.5, rect.center().y),
        Vec2::splat(10.0),
    );
    widgets::icon(painter, glyph, icon, color);
    painter.text(
        Pos2::new(rect.left() + 19.0, rect.center().y + 0.5),
        egui::Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
    rect.right()
}

pub fn outline_symbol(kind: crate::highlight::Kind) -> (Icon, &'static str, Color32) {
    use crate::highlight::Kind;
    match kind {
        Kind::Function => (Icon::Sparkle, "ƒ", crate::theme::c(0x86D5FF)),
        Kind::Type => (Icon::Blocks, "T", crate::theme::c(0xC8A9FF)),
        Kind::Macro => (Icon::Sparkle, "!", crate::theme::c(0xF1A8CB)),
        Kind::Constant => (Icon::Sparkle, "C", crate::theme::c(0xFFD5A0)),
        Kind::Keyword => (Icon::Sparkle, "K", crate::theme::c(0xB8A6FF)),
        _ => (Icon::File, "·", crate::theme::c(0x8A94A6)),
    }
}
