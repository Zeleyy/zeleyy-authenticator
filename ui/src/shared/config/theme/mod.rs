use ::palette::Oklch;
use gpui_kit::{App, component::Theme};

pub use self::palette::{AppTheme, ColorScheme, DEFAULT_CUSTOM_COLOR, ThemeMode};

pub mod palette;

pub(super) fn apply_theme(mode: ThemeMode, brand: Oklch, cx: &mut App) {
    let app_theme = AppTheme::generate(mode, brand);

    let kit_theme = Theme::global_mut(cx);

    kit_theme.background = app_theme.bg_primary;
    kit_theme.foreground = app_theme.text_primary;
    kit_theme.secondary = app_theme.bg_surface;
    kit_theme.secondary_foreground = app_theme.text_primary;
    kit_theme.primary = app_theme.primary;
    kit_theme.primary_foreground = app_theme.text_on_primary;
    kit_theme.border = app_theme.border_strong;
    kit_theme.muted = app_theme.bg_secondary;
    kit_theme.muted_foreground = app_theme.text_muted;
    kit_theme.danger = app_theme.danger;
    kit_theme.danger_foreground = app_theme.text_on_danger;

    kit_theme.caret = app_theme.primary;
    kit_theme.selection = app_theme.primary.opacity(0.7);

    kit_theme.popover = app_theme.bg_secondary;

    kit_theme.accent = app_theme.bg_primary;
    kit_theme.accent_foreground = app_theme.text_primary;

    cx.set_global(app_theme);
}
