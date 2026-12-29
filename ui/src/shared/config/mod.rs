use gpui_kit::{App, AppContext, Global, Task};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, time::Duration};

pub mod i18n;
pub mod paths;
pub mod theme;

pub use i18n::{I18n, Locale};
pub use paths::{APP_ID, AppPaths};
pub use theme::{AppTheme, ColorScheme, DEFAULT_CUSTOM_COLOR, ThemeMode};

const SAVE_DELAY: Duration = Duration::from_millis(1000);

struct PendingSave {
    _task: Task<()>,
}

impl Global for PendingSave {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: ThemeMode,
    pub color_scheme: ColorScheme,
    pub custom_color: String,
    pub language: Locale,
    pub page_animation: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            color_scheme: ColorScheme::Green,
            custom_color: String::from(DEFAULT_CUSTOM_COLOR),
            language: Locale::Ru,
            page_animation: true,
        }
    }
}

impl Global for AppConfig {}

impl AppConfig {
    pub fn update(cx: &mut App, f: impl FnOnce(&mut Self)) {
        let mut config = cx.global::<Self>().clone();
        f(&mut config);
        config.apply(cx);
        config.save(cx);
        cx.set_global(config);
    }

    fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|content| serde_json::from_str(&content).ok())
            .unwrap_or_default()
    }

    fn save(&self, cx: &mut App) {
        let path = cx.global::<AppPaths>().config_file();
        let config = self.clone();
        let executor = cx.background_executor().clone();

        let task = cx.background_spawn(async move {
            executor.timer(SAVE_DELAY).await;
            config.write(&path);
        });

        cx.set_global(PendingSave { _task: task });
    }

    fn write(&self, path: &Path) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    fn apply(&self, cx: &mut App) {
        let brand = self.color_scheme.to_oklch(&self.custom_color);
        theme::apply_theme(self.theme, brand, cx);
        i18n::apply_locale(self.language, cx);
        cx.refresh_windows();
    }
}

pub fn init(cx: &mut App) {
    let paths = AppPaths::init();
    let config = AppConfig::load(&paths.config_file());

    cx.set_global(paths);
    config.apply(cx);
    cx.set_global(config);

    cx.on_app_quit(|cx| {
        if cx.has_global::<PendingSave>() {
            let path = cx.global::<AppPaths>().config_file();
            cx.global::<AppConfig>().write(&path);
        }
        async {}
    })
    .detach();
}
