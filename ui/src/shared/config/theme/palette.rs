use gpui_kit::{Hsla, Rgba, hsla};
use palette::{FromColor, Oklch, Srgba};
use serde::{Deserialize, Serialize};

pub const DEFAULT_CUSTOM_COLOR: &str = "#ec4899";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorScheme {
    Green,
    Orange,
    Purple,
    Blue,
    Custom,
}

impl ColorScheme {
    /// `custom_color` используется только для `Custom`.
    /// Если hex некорректный, берётся зелёный.
    pub fn to_oklch(self, custom_color: &str) -> Oklch {
        let green = Oklch::new(0.86, 0.23, 150.4);
        match self {
            Self::Green => green,
            Self::Orange => Oklch::new(0.68, 0.22, 38.8),
            Self::Purple => Oklch::new(0.74, 0.23, 305.0),
            Self::Blue => Oklch::new(0.75, 0.20, 250.0),
            Self::Custom => hex_to_oklch(custom_color).unwrap_or(green),
        }
    }
}

pub fn hex_to_oklch(hex: &str) -> Option<Oklch> {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()? as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()? as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()? as f32 / 255.0;

    Some(Oklch::from_color(Srgba::new(r, g, b, 1.0)))
}

fn oklch_to_hsla(color: Oklch, alpha: f32) -> Hsla {
    let srgba: Srgba = Srgba::from_color(color);
    Rgba {
        r: srgba.red.clamp(0.0, 1.0),
        g: srgba.green.clamp(0.0, 1.0),
        b: srgba.blue.clamp(0.0, 1.0),
        a: alpha,
    }
    .into()
}

fn color_mix_transparent(color: Oklch, alpha: f32) -> Hsla {
    oklch_to_hsla(color, alpha)
}

fn contrast_text(bg: Oklch) -> Hsla {
    let l = if bg.l > 0.62 { 0.0 } else { 1.0 };
    oklch_to_hsla(Oklch::new(l, 0.0, bg.hue), 1.0)
}

#[derive(Clone)]
pub struct AppTheme {
    // Фоны
    pub bg_primary: Hsla,
    pub bg_secondary: Hsla,
    pub bg_secondary_hover: Hsla,
    pub bg_surface: Hsla,
    pub bg_surface_hover: Hsla,
    pub backdrop: Hsla,

    // Текст
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,

    // Акценты и бренд
    pub primary: Hsla,
    pub primary_hover: Hsla,
    pub primary_active: Hsla,
    pub text_on_primary: Hsla,
    pub primary_subtle_bg: Hsla,
    pub primary_subtle_border: Hsla,

    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub text_on_accent: Hsla,

    // Статусы
    pub success: Hsla,
    pub error: Hsla,
    pub danger: Hsla,
    pub danger_hover: Hsla,
    pub text_on_danger: Hsla,

    // Границы и скроллбары
    pub border_subtle: Hsla,
    pub border_strong: Hsla,
    pub scrollbar_thumb: Hsla,
    pub scrollbar_thumb_hover: Hsla,
}

impl gpui_kit::Global for AppTheme {}

impl AppTheme {
    pub fn generate(mode: ThemeMode, brand: Oklch) -> Self {
        let hue = brand.hue;
        let neutral_chroma = 0.006;

        let (brand_l_min, brand_l_max, status_l, status_c) = match mode {
            ThemeMode::Dark => (0.60, 0.80, 0.72, 0.16),
            ThemeMode::Light => (0.50, 0.70, 0.55, 0.18),
        };

        let neutral = |l: f32| oklch_to_hsla(Oklch::new(l, neutral_chroma, hue), 1.0);
        let n50 = neutral(0.985);
        let n100 = neutral(0.955);
        let n200 = neutral(0.895);
        let n300 = neutral(0.760);
        let n400 = neutral(0.560);
        let n500 = neutral(0.420);
        let n600 = neutral(0.300);
        let n700 = neutral(0.230);
        let n800 = neutral(0.165);
        let n900 = neutral(0.120);

        let primary_oklch = Oklch::new(brand.l.clamp(brand_l_min, brand_l_max), brand.chroma, hue);
        let primary_hover_oklch = Oklch::new(primary_oklch.l - 0.076, primary_oklch.chroma, hue);
        let primary_active_oklch = Oklch::new(primary_oklch.l + 0.024, primary_oklch.chroma, hue);

        let accent_oklch = Oklch::new(primary_oklch.l, primary_oklch.chroma, hue + 150.0);
        let accent_hover_oklch = Oklch::new(
            accent_oklch.l - 0.076,
            accent_oklch.chroma,
            accent_oklch.hue,
        );

        let success_oklch = Oklch::new(status_l, status_c, 148.0);
        let error_oklch = Oklch::new(status_l, status_c, 25.0);

        let danger_oklch = match mode {
            ThemeMode::Dark => Oklch::new(0.58, 0.21, 25.0),
            ThemeMode::Light => Oklch::new(0.54, 0.21, 25.0),
        };
        let danger_hover_oklch = Oklch::new(danger_oklch.l - 0.06, danger_oklch.chroma, 25.0);

        let (
            bg_primary,
            bg_secondary,
            bg_surface,
            bg_surface_hover,
            backdrop,
            text_primary,
            text_secondary,
            border_subtle,
            border_strong,
            scrollbar_thumb,
            scrollbar_thumb_hover,
        ) = match mode {
            ThemeMode::Dark => (
                n900,
                n800,
                n700,
                n600,
                hsla(0.0, 0.0, 0.0, 0.5),
                n50,
                n300,
                hsla(0.0, 0.0, 1.0, 0.08),
                n500,
                hsla(0.0, 0.0, 1.0, 0.15),
                hsla(0.0, 0.0, 1.0, 0.30),
            ),
            ThemeMode::Light => (
                n50,
                n100,
                n200,
                n300,
                hsla(0.0, 0.0, 0.0, 0.35),
                n900,
                n500,
                hsla(0.0, 0.0, 0.0, 0.08),
                n300,
                hsla(0.0, 0.0, 0.0, 0.15),
                hsla(0.0, 0.0, 0.0, 0.30),
            ),
        };

        let bg_secondary_hover = match mode {
            ThemeMode::Dark => n700,
            ThemeMode::Light => n200,
        };

        Self {
            bg_primary,
            bg_secondary,
            bg_secondary_hover,
            bg_surface,
            bg_surface_hover,
            backdrop,
            text_primary,
            text_secondary,
            text_muted: n400,
            primary: oklch_to_hsla(primary_oklch, 1.0),
            primary_hover: oklch_to_hsla(primary_hover_oklch, 1.0),
            primary_active: oklch_to_hsla(primary_active_oklch, 1.0),
            text_on_primary: contrast_text(primary_oklch),
            primary_subtle_bg: color_mix_transparent(primary_oklch, 0.15),
            primary_subtle_border: color_mix_transparent(primary_oklch, 0.30),
            accent: oklch_to_hsla(accent_oklch, 1.0),
            accent_hover: oklch_to_hsla(accent_hover_oklch, 1.0),
            text_on_accent: contrast_text(accent_oklch),
            success: oklch_to_hsla(success_oklch, 1.0),
            error: oklch_to_hsla(error_oklch, 1.0),
            danger: oklch_to_hsla(danger_oklch, 1.0),
            danger_hover: oklch_to_hsla(danger_hover_oklch, 1.0),
            text_on_danger: contrast_text(danger_oklch),
            border_subtle,
            border_strong,
            scrollbar_thumb,
            scrollbar_thumb_hover,
        }
    }
}
