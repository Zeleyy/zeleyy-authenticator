use gpui_kit::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, WindowControlArea, base::StyledExt, div, prelude::FluentBuilder, px, relative,
    svg,
};

use crate::{
    APP_DISPLAY_NAME,
    shared::{AppConfig, AppTheme, ThemeMode},
};

pub fn titlebar(window: &Window, theme: &AppTheme, cx: &App) -> impl IntoElement {
    let mode = cx.global::<AppConfig>().theme;

    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(34.0))
        .w_full()
        .overflow_hidden()
        .bg(theme.bg_secondary)
        .border_b_1()
        .border_color(theme.border_strong)
        .child(drag_area(theme))
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .h_full()
                .child(theme_toggle(mode, theme))
                .when(!cfg!(target_os = "macos"), |this| {
                    this.child(window_btn(
                        "win-min",
                        "icons/window-minimize.svg",
                        15.0,
                        Some(WindowControlArea::Min),
                        theme,
                        |_, window, _| window.minimize_window(),
                    ))
                    .child(window_btn(
                        "win-max",
                        if window.is_maximized() {
                            "icons/window-restore.svg"
                        } else {
                            "icons/window-maximize.svg"
                        },
                        15.0,
                        Some(WindowControlArea::Max),
                        theme,
                        |_, window, _| window.zoom_window(),
                    ))
                    .child(window_btn(
                        "win-close",
                        "icons/window-close.svg",
                        15.0,
                        Some(WindowControlArea::Close),
                        theme,
                        |_, window, _| window.remove_window(),
                    ))
                }),
        )
}

fn drag_area(theme: &AppTheme) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .h_full()
        .px_3()
        .window_control_area(WindowControlArea::Drag)
        .child(
            svg()
                .size(px(16.0))
                .flex_shrink_0()
                .text_color(theme.primary)
                .path("icons/icon.svg"),
        )
        .child(
            div()
                .text_xs()
                .line_height(relative(1.0))
                .font_semibold()
                .whitespace_nowrap()
                .text_color(theme.text_primary)
                .child(APP_DISPLAY_NAME),
        )
}

fn theme_toggle(mode: ThemeMode, theme: &AppTheme) -> impl IntoElement {
    let icon = match mode {
        ThemeMode::Dark => "icons/theme-sun.svg",
        ThemeMode::Light => "icons/theme-moon.svg",
    };

    window_btn("theme-toggle", icon, 16.0, None, theme, |_, _, cx| {
        AppConfig::update(cx, |c| c.theme = c.theme.toggle())
    })
}

fn window_btn(
    id: &'static str,
    icon_path: &'static str,
    size: f32,
    area: Option<WindowControlArea>,
    theme: &AppTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text_color = theme.text_primary;
    let (hover_bg, hover_color) = if matches!(area, Some(WindowControlArea::Close)) {
        (theme.danger, gpui_kit::white())
    } else {
        (theme.bg_surface, text_color)
    };

    div()
        .id(id)
        .group(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(46.0))
        .h_full()
        .when_some(area, |this, area| this.window_control_area(area))
        .hover(move |style| style.bg(hover_bg))
        .on_click(on_click)
        .child(
            svg()
                .size(px(size))
                .text_color(text_color)
                .group_hover(id, move |style| style.text_color(hover_color))
                .path(icon_path),
        )
}
