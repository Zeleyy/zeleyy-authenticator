#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::{
    App, AppContext, Bounds, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, point, px, size,
};
use ui::app::MainWindow;
use ui::shared::AppAssets;
use ui::theme::{BrandScheme, ThemeMode, apply_theme};

fn main() {
    gpui_kit::application()
        .with_assets(AppAssets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            apply_theme(ThemeMode::Dark, BrandScheme::Orange, cx);

            let bounds = Bounds::centered(None, size(px(900.0), px(600.0)), cx);

            gpui_kit::open_window(
                WindowOptions {
                    app_id: Some("com.zeleyy.authenticator".into()),
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(300.0), px(400.0))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Zeleyy Authenticator".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(point(px(9.0), px(9.0))),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| MainWindow::new(window, cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
