use std::sync::Arc;

use egui::{
    Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Visuals,
};
use serde::{Deserialize, Serialize};

pub const fn c(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

pub fn ca(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub fn mix(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        l(from.r(), to.r()),
        l(from.g(), to.g()),
        l(from.b(), to.b()),
        l(from.a(), to.a()),
    )
}

pub fn white(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, alpha)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Accent {
    Aurora,
    Iris,
    Solar,
    Frost,
    Rose,
    Crimson,
    Amber,
    Lime,
    Teal,
    Indigo,
}

impl Accent {
    pub const ALL: [Accent; 10] = [
        Accent::Aurora,
        Accent::Iris,
        Accent::Solar,
        Accent::Frost,
        Accent::Rose,
        Accent::Crimson,
        Accent::Amber,
        Accent::Lime,
        Accent::Teal,
        Accent::Indigo,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Accent::Aurora => "Aurora",
            Accent::Iris => "Iris",
            Accent::Solar => "Solar",
            Accent::Frost => "Frost",
            Accent::Rose => "Rose",
            Accent::Crimson => "Crimson",
            Accent::Amber => "Amber",
            Accent::Lime => "Lime",
            Accent::Teal => "Teal",
            Accent::Indigo => "Indigo",
        }
    }

    pub const fn colors(self) -> (Color32, Color32) {
        match self {
            Accent::Aurora => (c(0x7BF0D6), c(0x2FAE98)),
            Accent::Iris => (c(0xB5A1FF), c(0x7A5EE6)),
            Accent::Solar => (c(0xFFCE96), c(0xDB9548)),
            Accent::Frost => (c(0xA9DDFF), c(0x4E9FCE)),
            Accent::Rose => (c(0xFFA8CF), c(0xD9578F)),
            Accent::Crimson => (c(0xFF9090), c(0xD6444F)),
            Accent::Amber => (c(0xFFD76E), c(0xDFA22A)),
            Accent::Lime => (c(0xC9F58E), c(0x88C940)),
            Accent::Teal => (c(0x7FF0E6), c(0x1FA9A0)),
            Accent::Indigo => (c(0xA3AFFF), c(0x4C5DDB)),
        }
    }
}

#[derive(Clone)]
pub struct Theme {

    pub accent: Color32,

    pub accent_deep: Color32,

    pub iris: Color32,
    pub solar: Color32,

    pub void: Color32,
    pub base: Color32,
    pub panel: Color32,
    pub panel_hi: Color32,
    pub raised: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub hairline: Color32,
    pub hairline_hi: Color32,
    pub line_hl: Color32,
    pub gutter_text: Color32,
    pub gutter_active: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,

    pub ui_size: f32,
    pub mono_size: f32,
    pub line_height: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self::new(Accent::Aurora, 13.5)
    }
}

impl Theme {
    pub fn new(accent_kind: Accent, mono_size: f32) -> Self {
        let (accent, deep) = accent_kind.colors();
        Self {
            accent,
            accent_deep: deep,
            iris: c(0xB4A6FF),
            solar: c(0xFFC98C),
            void: c(0x04060A),
            base: c(0x060910),
            panel: c(0x090D14),
            panel_hi: c(0x0C1119),
            raised: c(0x111722),
            text: c(0xE9EEF7),
            text_dim: c(0xA6B0C2),
            text_muted: c(0x6D7889),
            text_faint: c(0x495365),
            hairline: ca(c(0xFFFFFF), 16),
            hairline_hi: ca(c(0xFFFFFF), 30),
            line_hl: ca(c(0xFFFFFF), 8),
            gutter_text: c(0x39445A),
            gutter_active: mix(accent, c(0xFFFFFF), 0.25),
            success: c(0x74E6B4),
            warning: c(0xFFCE8A),
            error: c(0xFF8E9E),
            ui_size: 13.0,
            mono_size,
            line_height: (mono_size * 1.62).round(),
        }
    }

    #[inline]
    pub fn ui(&self, size: f32) -> FontId {
        FontId::new(size, family(name::UI))
    }

    #[inline]
    pub fn medium(&self, size: f32) -> FontId {
        FontId::new(size, family(name::UI_MED))
    }

    #[inline]
    pub fn semibold(&self, size: f32) -> FontId {
        FontId::new(size, family(name::UI_SEMI))
    }

    #[inline]
    pub fn display(&self, size: f32) -> FontId {
        FontId::new(size, family(name::DISPLAY))
    }

    #[inline]
    pub fn mono(&self, size: f32) -> FontId {
        FontId::new(size, family(name::MONO))
    }

    #[inline]
    pub fn mono_med(&self, size: f32) -> FontId {
        FontId::new(size, family(name::MONO_MED))
    }

    #[inline]
    pub fn mono_bold(&self, size: f32) -> FontId {
        FontId::new(size, family(name::MONO_BOLD))
    }

    #[inline]
    pub fn mono_italic(&self, size: f32) -> FontId {
        FontId::new(size, family(name::MONO_ITALIC))
    }

    pub fn syntax(&self, kind: crate::highlight::Kind) -> Color32 {
        use crate::highlight::Kind as K;
        match kind {
            K::Keyword => c(0xC8A9FF),
            K::Control => c(0xD9B8FF),
            K::Type => c(0x8EEDD3),
            K::Function => c(0x86D5FF),
            K::Macro => c(0xF1A8CB),
            K::String => c(0xE5D0A0),
            K::Number => c(0xF3AC80),
            K::Comment => c(0x5A6880),
            K::Doc => c(0x6C7E96),
            K::Constant => c(0xFFD5A0),
            K::Punct => c(0x7F8CA1),
            K::Operator => c(0xB6C2D5),
            K::Variable => c(0xD8E1EE),
            K::Property => c(0xBBD8FF),
            K::Tag => c(0xFF9FA6),
            K::Heading => c(0xEFF4FF),
            K::Link => c(0x8AD8FF),
            K::Plain => self.text,
        }
    }
}

pub mod name {
    pub const UI: &str = "ui";
    pub const UI_MED: &str = "ui-med";
    pub const UI_SEMI: &str = "ui-semi";
    pub const DISPLAY: &str = "display";
    pub const MONO: &str = "mono";
    pub const MONO_MED: &str = "mono-med";
    pub const MONO_BOLD: &str = "mono-bold";
    pub const MONO_ITALIC: &str = "mono-italic";
}

fn family(name: &str) -> FontFamily {
    FontFamily::Name(Arc::from(name))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    macro_rules! font {
        ($key:literal, $bytes:expr) => {
            fonts
                .font_data
                .insert($key.to_owned(), Arc::new(FontData::from_static($bytes)));
        };
    }

    font!("inter", include_bytes!("../assets/fonts/Inter-Regular.ttf"));
    font!("inter-med", include_bytes!("../assets/fonts/Inter-Medium.ttf"));
    font!("inter-semi", include_bytes!("../assets/fonts/Inter-SemiBold.ttf"));
    font!(
        "inter-display",
        include_bytes!("../assets/fonts/InterDisplay-SemiBold.ttf")
    );
    font!("mono", include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"));
    font!(
        "mono-med",
        include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf")
    );
    font!(
        "mono-bold",
        include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf")
    );
    font!(
        "mono-italic",
        include_bytes!("../assets/fonts/JetBrainsMono-Italic.ttf")
    );

    font!(
        "arabic",
        include_bytes!("../assets/fonts/NotoSansArabic-Variable.ttf")
    );

    let fallbacks: Vec<String> = ["arabic", "NotoEmoji-Regular", "emoji-icon-font", "Hack"]
        .iter()
        .filter(|n| fonts.font_data.contains_key(**n))
        .map(|n| (*n).to_owned())
        .collect();

    let with_fallback = |primary: &str| {
        let mut list = vec![primary.to_owned()];
        list.extend(fallbacks.iter().cloned());
        list
    };

    fonts.families.insert(family(name::UI), with_fallback("inter"));
    fonts
        .families
        .insert(family(name::UI_MED), with_fallback("inter-med"));
    fonts
        .families
        .insert(family(name::UI_SEMI), with_fallback("inter-semi"));
    fonts
        .families
        .insert(family(name::DISPLAY), with_fallback("inter-display"));
    fonts.families.insert(family(name::MONO), with_fallback("mono"));
    fonts
        .families
        .insert(family(name::MONO_MED), with_fallback("mono-med"));
    fonts
        .families
        .insert(family(name::MONO_BOLD), with_fallback("mono-bold"));
    fonts
        .families
        .insert(family(name::MONO_ITALIC), with_fallback("mono-italic"));

    fonts.families.insert(
        FontFamily::Proportional,
        with_fallback("inter"),
    );
    fonts
        .families
        .insert(FontFamily::Monospace, with_fallback("mono"));

    ctx.set_fonts(fonts);
}

pub fn install_style(ctx: &egui::Context, theme: &Theme) {
    let mut style = (*ctx.style()).clone();

    style.text_styles = [
        (TextStyle::Heading, theme.display(19.0)),
        (TextStyle::Body, theme.ui(theme.ui_size)),
        (TextStyle::Button, theme.medium(theme.ui_size - 0.5)),
        (TextStyle::Monospace, theme.mono(theme.mono_size - 1.0)),
        (TextStyle::Small, theme.ui(11.0)),
    ]
    .into();

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.interact_size = egui::vec2(32.0, 28.0);
    style.spacing.scroll.bar_width = 8.0;
    style.animation_time = 0.16;

    let mut visuals = Visuals::dark();
    visuals.window_fill = theme.panel;
    visuals.panel_fill = theme.base;
    visuals.extreme_bg_color = theme.void;
    visuals.faint_bg_color = theme.panel_hi;
    visuals.override_text_color = Some(theme.text);
    visuals.text_cursor.stroke = Stroke::new(1.5, theme.accent);
    visuals.selection.bg_fill = ca(theme.accent, 46);
    visuals.selection.stroke = Stroke::new(1.0, ca(theme.accent, 120));
    visuals.hyperlink_color = theme.accent;
    visuals.window_stroke = Stroke::new(1.0, theme.hairline);
    visuals.window_corner_radius = 14.into();
    visuals.menu_corner_radius = 10.into();
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, theme.hairline);
    visuals.widgets.inactive.bg_fill = theme.panel_hi;
    visuals.widgets.inactive.weak_bg_fill = theme.panel_hi;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, theme.text_dim);
    visuals.widgets.hovered.bg_fill = theme.raised;
    visuals.widgets.hovered.weak_bg_fill = theme.raised;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, theme.hairline_hi);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, theme.text);
    visuals.widgets.active.bg_fill = ca(theme.accent, 28);
    visuals.widgets.active.weak_bg_fill = ca(theme.accent, 28);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ca(theme.accent, 110));
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, theme.text);
    visuals.widgets.open.bg_fill = theme.raised;
    visuals.widgets.open.weak_bg_fill = theme.raised;

    style.visuals = visuals;
    ctx.set_style(style);
}
