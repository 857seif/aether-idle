use std::f32::consts::TAU;

use egui::{
    epaint::{Mesh, Vertex},
    Color32, ColorImage, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, TextureHandle,
    TextureOptions, TextureWrapMode, Vec2,
};

use crate::theme::{self, ca, white, Theme};

pub fn vgrad(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: rect.left_top(), uv: Pos2::ZERO, color: top });
    mesh.vertices.push(Vertex { pos: rect.right_top(), uv: Pos2::ZERO, color: top });
    mesh.vertices.push(Vertex { pos: rect.left_bottom(), uv: Pos2::ZERO, color: bottom });
    mesh.vertices.push(Vertex { pos: rect.right_bottom(), uv: Pos2::ZERO, color: bottom });
    mesh.indices.extend_from_slice(&[0, 1, 2, 2, 1, 3]);
    painter.add(Shape::mesh(mesh));
}

pub fn hgrad(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: rect.left_top(), uv: Pos2::ZERO, color: left });
    mesh.vertices.push(Vertex { pos: rect.right_top(), uv: Pos2::ZERO, color: right });
    mesh.vertices.push(Vertex { pos: rect.left_bottom(), uv: Pos2::ZERO, color: left });
    mesh.vertices.push(Vertex { pos: rect.right_bottom(), uv: Pos2::ZERO, color: right });
    mesh.indices.extend_from_slice(&[0, 1, 2, 2, 1, 3]);
    painter.add(Shape::mesh(mesh));
}

pub fn radial(painter: &Painter, center: Pos2, radius: f32, inner: Color32, outer: Color32) {
    const SEGMENTS: usize = 64;
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: center, uv: Pos2::ZERO, color: inner });
    for i in 0..=SEGMENTS {
        let a = (i as f32 / SEGMENTS as f32) * TAU;
        mesh.vertices.push(Vertex {
            pos: center + Vec2::angled(a) * radius,
            uv: Pos2::ZERO,
            color: outer,
        });
    }
    for i in 1..=SEGMENTS as u32 {
        mesh.indices.extend_from_slice(&[0, i, i + 1]);
    }
    painter.add(Shape::mesh(mesh));
}

pub fn radial_scaled(
    painter: &Painter,
    center: Pos2,
    radius: Vec2,
    inner: Color32,
    outer: Color32,
) {
    const SEGMENTS: usize = 64;
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: center, uv: Pos2::ZERO, color: inner });
    for i in 0..=SEGMENTS {
        let a = (i as f32 / SEGMENTS as f32) * TAU;
        mesh.vertices.push(Vertex {
            pos: center + Vec2::new(a.cos() * radius.x, a.sin() * radius.y),
            uv: Pos2::ZERO,
            color: outer,
        });
    }
    for i in 1..=SEGMENTS as u32 {
        mesh.indices.extend_from_slice(&[0, i, i + 1]);
    }
    painter.add(Shape::mesh(mesh));
}

pub fn glass(painter: &Painter, rect: Rect, radius: f32, theme: &Theme, strength: f32) {
    let top = ca(theme.panel_hi, (190.0 * strength) as u8);
    let bottom = ca(theme.panel, (205.0 * strength) as u8);
    vgrad(painter, rect, top, bottom);
    let sheen_h = (rect.height() * 0.55).min(220.0);
    let sheen = Rect::from_min_size(rect.min, Vec2::new(rect.width(), sheen_h));
    vgrad(painter, sheen, white(10), Color32::TRANSPARENT);
    painter.rect_stroke(rect, radius, Stroke::new(1.0, theme.hairline), StrokeKind::Inside);
    let hl = Rect::from_min_size(
        rect.min + Vec2::new(radius * 0.7, 0.0),
        Vec2::new(rect.width() - radius * 1.4, 1.0),
    );
    let half = hl.width() / 2.0;
    hgrad(
        painter,
        Rect::from_min_size(hl.min, Vec2::new(half, 1.0)),
        Color32::TRANSPARENT,
        ca(white(255), 52),
    );
    hgrad(
        painter,
        Rect::from_min_size(Pos2::new(hl.left() + half, hl.top()), Vec2::new(half, 1.0)),
        ca(white(255), 52),
        Color32::TRANSPARENT,
    );
}

pub fn shadow(painter: &Painter, rect: Rect, radius: f32, alpha: f32) {
    let layers = 7;
    for i in 0..layers {
        let t = i as f32 / (layers - 1) as f32;
        let grow = 2.0 + t * 26.0;
        let a = ((1.0 - t).powf(2.4) * alpha * 62.0) as u8;
        painter.rect_filled(
            rect.expand(grow).translate(Vec2::new(0.0, grow * 0.35)),
            radius + grow,
            ca(Color32::BLACK, a),
        );
    }
}

pub fn glow_rect(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    color: Color32,
    spread: f32,
    strength: f32,
) {
    let layers = 5;
    for i in 0..layers {
        let t = i as f32 / (layers - 1) as f32;
        let grow = spread * t;
        let alpha = ((1.0 - t).powf(1.7) * 58.0 * strength) as u8;
        painter.rect_stroke(
            rect.expand(grow),
            radius + grow,
            Stroke::new(1.3, ca(color, alpha)),
            StrokeKind::Inside,
        );
    }
}

pub fn circle_glow(painter: &Painter, center: Pos2, radius: f32, color: Color32, strength: f32) {
    painter.circle_filled(center, radius * 1.9, ca(color, (12.0 * strength) as u8));
    painter.circle_filled(center, radius * 1.35, ca(color, (26.0 * strength) as u8));
    painter.circle_filled(center, radius, color);
}

pub fn accent_line(painter: &Painter, rect: Rect, color: Color32) {
    painter.rect_filled(rect, 1.0, ca(color, 220));
    radial_scaled(
        painter,
        rect.center(),
        Vec2::new(rect.width() * 0.75, 9.0),
        ca(color, 26),
        Color32::TRANSPARENT,
    );
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_out_quint(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(5)
}

pub fn approach(current: f32, target: f32, speed: f32, dt: f32) -> f32 {
    let factor = 1.0 - (-speed * dt).exp();
    current + (target - current) * factor.clamp(0.0, 1.0)
}

pub fn approach_vec(current: Vec2, target: Vec2, speed: f32, dt: f32) -> Vec2 {
    Vec2::new(
        approach(current.x, target.x, speed, dt),
        approach(current.y, target.y, speed, dt),
    )
}

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub speed: f32,
}

impl Spring {
    pub fn new(value: f32, speed: f32) -> Self {
        Self { value, target: value, speed }
    }
    pub fn to(&mut self, target: f32) -> &mut Self {
        self.target = target;
        self
    }
    pub fn update(&mut self, dt: f32) -> f32 {
        self.value = approach(self.value, self.target, self.speed, dt);
        if (self.value - self.target).abs() < 0.0005 {
            self.value = self.target;
        }
        self.value
    }
}

struct Mote {
    x: f32,
    y: f32,
    phase: f32,
    amp: f32,
    speed: f32,
    size: f32,
    alpha: f32,
    warm: bool,
}

pub struct Atmosphere {
    noise: Option<TextureHandle>,
    motes: Vec<Mote>,
    pub enabled: bool,
    pub motion: bool,
    boost: f32,
}

impl Atmosphere {
    pub fn new(ctx: &egui::Context) -> Self {
        let mut seed: u32 = 0x9E3779B9;
        let mut motes = Vec::with_capacity(46);
        for i in 0..46 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let r = |s: u32| ((seed >> s) & 0xFFFF) as f32 / 65535.0;
            motes.push(Mote {
                x: r(4),
                y: r(8),
                phase: r(12) * TAU,
                amp: 4.0 + r(16) * 26.0,
                speed: 0.015 + r(20) * 0.05,
                size: 0.6 + r(24) * 1.5,
                alpha: 18.0 + r(2) * 46.0,
                warm: i % 7 == 0,
            });
        }

        let dim = 128u32;
        let mut pixels = Vec::with_capacity((dim * dim) as usize);
        let mut h: u32 = 0x1234_5678;
        for y in 0..dim {
            for x in 0..dim {
                h ^= h << 13;
                h ^= h >> 17;
                h ^= h << 5;
                let n = (h >> 24) as u8;
                let vign = {
                    let dx = (x as i32 - 64) as f32 / 64.0;
                    let dy = (y as i32 - 64) as f32 / 64.0;
                    (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0)
                };
                let a = ((n as f32 / 255.0) * 15.0 * vign) as u8;
                pixels.push(Color32::from_rgba_premultiplied(
                    (a as f32 * 0.9) as u8,
                    (a as f32 * 0.95) as u8,
                    a,
                    a,
                ));
            }
        }
        let image = ColorImage::new([dim as usize, dim as usize], pixels);
        let noise = Some(ctx.load_texture(
            "arther-grain",
            image,
            TextureOptions {
                magnification: egui::TextureFilter::Linear,
                minification: egui::TextureFilter::Linear,
                wrap_mode: TextureWrapMode::Repeat,
                mipmap_mode: None,
            },
        ));

        Self { noise, motes, enabled: true, motion: true, boost: 1.0 }
    }

    pub fn boost(&mut self, factor: f32) {
        self.boost = factor.clamp(0.5, 5.0);
    }

    pub fn draw(
        &mut self,
        painter: &Painter,
        rect: Rect,
        time: f64,
        theme: &Theme,
        dt: f32,
    ) {
        vgrad(painter, rect, theme::c(0x070A12), theme::c(0x03050A));

        let t = time as f32;
        let drift = if self.motion { 1.0 } else { 0.0 };
        let bloom_a = Pos2::new(
            rect.left() + rect.width() * (0.16 + 0.02 * (t * 0.07).sin() * drift),
            rect.top() + rect.height() * (0.06 + 0.02 * (t * 0.05).cos() * drift),
        );
        radial_scaled(
            painter,
            bloom_a,
            Vec2::new(rect.width() * 0.62, rect.height() * 0.52),
            ca(theme.accent, 26),
            Color32::TRANSPARENT,
        );

        let bloom_b = Pos2::new(
            rect.left() + rect.width() * (0.94 + 0.02 * (t * 0.045).sin() * drift),
            rect.top() + rect.height() * (0.92 + 0.02 * (t * 0.06).cos() * drift),
        );
        radial_scaled(
            painter,
            bloom_b,
            Vec2::new(rect.width() * 0.5, rect.height() * 0.6),
            ca(theme.iris, 20),
            Color32::TRANSPARENT,
        );

        let bloom_c = Pos2::new(
            rect.left() + rect.width() * 0.55,
            rect.top() + rect.height() * (0.95 + 0.01 * (t * 0.04).sin() * drift),
        );
        radial_scaled(
            painter,
            bloom_c,
            Vec2::new(rect.width() * 0.45, rect.height() * 0.3),
            ca(theme.solar, 8),
            Color32::TRANSPARENT,
        );

        hgrad(
            painter,
            Rect::from_min_size(rect.min, Vec2::new(rect.width() * 0.35, rect.height())),
            ca(theme::c(0x6FA8FF), 5),
            Color32::TRANSPARENT,
        );

        let v = 110.0;
        vgrad(
            painter,
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), v)),
            ca(Color32::BLACK, 26),
            Color32::TRANSPARENT,
        );
        vgrad(
            painter,
            Rect::from_min_size(
                Pos2::new(rect.left(), rect.bottom() - v * 1.6),
                Vec2::new(rect.width(), v * 1.6),
            ),
            Color32::TRANSPARENT,
            ca(Color32::BLACK, 42),
        );
        hgrad(
            painter,
            Rect::from_min_size(rect.min, Vec2::new(v * 1.4, rect.height())),
            ca(Color32::BLACK, 22),
            Color32::TRANSPARENT,
        );
        hgrad(
            painter,
            Rect::from_min_size(
                Pos2::new(rect.right() - v, rect.top()),
                Vec2::new(v, rect.height()),
            ),
            Color32::TRANSPARENT,
            ca(Color32::BLACK, 22),
        );

        if self.enabled {
            let b = self.boost;
            for mote in &mut self.motes {
                if self.motion {
                    mote.y -= mote.speed * dt * 0.35 * b;
                    if mote.y < -0.05 {
                        mote.y = 1.05;
                    }
                }
                let x = rect.left()
                    + mote.x * rect.width()
                    + (t * 0.18 * b + mote.phase).sin() * mote.amp * (0.7 + 0.3 * b);
                let y = rect.top() + mote.y * rect.height();
                let twinkle = 0.55 + 0.45 * (t * 0.9 * b + mote.phase * 2.3).sin();
                let color = if mote.warm { theme.solar } else { theme.accent };
                let alpha = (mote.alpha * twinkle * b.min(2.2)) as u8;
                let size_mul = 1.0 + (b - 1.0) * 0.35;
                painter.circle_filled(
                    Pos2::new(x, y),
                    mote.size * 3.2 * size_mul,
                    ca(color, (alpha as f32 * 0.12) as u8),
                );
                painter.circle_filled(
                    Pos2::new(x, y),
                    mote.size * size_mul,
                    ca(theme::mix(color, white(255), 0.35), alpha),
                );
            }
            if b > 1.4 {
                for i in 0..((b * 12.0) as usize).min(40) {
                    let phase = t * 0.7 + i as f32 * 1.618;
                    let px = rect.left() + ((phase * 0.31).sin() * 0.5 + 0.5) * rect.width();
                    let py = rect.top() + ((phase * 0.23).cos() * 0.5 + 0.5) * rect.height();
                    let spark_a = ((0.4 + 0.6 * (phase * 2.1).sin().abs()) * 40.0 * (b - 1.0)) as u8;
                    painter.circle_filled(
                        Pos2::new(px, py),
                        1.1 + (b - 1.0),
                        ca(theme.accent, spark_a),
                    );
                }
            }
        }

        if let Some(noise) = &self.noise {
            let mut mesh = Mesh::default();
            let uv = Rect::from_min_max(
                Pos2::ZERO,
                Pos2::new(rect.width() / 128.0, rect.height() / 128.0),
            );
            mesh.texture_id = noise.id();
            mesh.add_rect_with_uv(rect, uv, Color32::WHITE);
            painter.add(Shape::mesh(mesh));
        }
    }
}

pub fn scrim(painter: &Painter, rect: Rect, alpha: u8, focus: Pos2) {
    painter.rect_filled(rect, 0.0, ca(theme::c(0x02040A), alpha));
    radial_scaled(
        painter,
        focus,
        Vec2::new(rect.width() * 0.55, rect.height() * 0.6),
        Color32::TRANSPARENT,
        ca(Color32::BLACK, (alpha as f32 * 0.55) as u8),
    );
}

pub fn fade_vline(painter: &Painter, x: f32, top: f32, bottom: f32, color: Color32) {
    let mid = (top + bottom) * 0.5;
    vgrad(
        painter,
        Rect::from_min_max(Pos2::new(x, top), Pos2::new(x + 1.0, mid)),
        Color32::TRANSPARENT,
        color,
    );
    vgrad(
        painter,
        Rect::from_min_max(Pos2::new(x, mid), Pos2::new(x + 1.0, bottom)),
        color,
        Color32::TRANSPARENT,
    );
}
