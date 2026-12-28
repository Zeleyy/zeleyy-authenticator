use gpui_kit::{
    App, ClickEvent, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, WindowControlArea, base::StyledExt, div,
    prelude::FluentBuilder, px, relative, svg,
};

use crate::theme::AppTheme;

pub fn titlebar(window: &Window, theme: &AppTheme) -> impl IntoElement {
    let is_maximized = window.is_maximized();

    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(34.0))
        .w_full()
        .bg(theme.bg_secondary)
        .border_b_1()
        .border_color(theme.border_strong)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .flex_1()
                .h_full()
                .px_3()
                .window_control_area(WindowControlArea::Drag)
                .child(
                    svg()
                        .size(px(16.0))
                        .text_color(theme.primary)
                        .path("icons/icon.svg"),
                )
                .child(
                    div()
                        .text_xs()
                        .line_height(relative(1.0))
                        .font_semibold()
                        .text_color(theme.text_primary)
                        .child("Zeleyy Authenticator"),
                ),
        )
        .when(!cfg!(target_os = "macos"), |this| {
            this.child(
                div()
                    .flex()
                    .items_center()
                    .h_full()
                    .child(window_btn(
                        "win-min",
                        "icons/window-minimize.svg",
                        WindowControlArea::Min,
                        theme.bg_surface,
                        theme.text_primary,
                        false,
                        15.0,
                        |_, window, _| window.minimize_window(),
                    ))
                    .child(window_btn(
                        "win-max",
                        if is_maximized {
                            "icons/window-restore.svg"
                        } else {
                            "icons/window-maximize.svg"
                        },
                        WindowControlArea::Max,
                        theme.bg_surface,
                        theme.text_primary,
                        false,
                        15.0,
                        |_, window, _| window.zoom_window(),
                    ))
                    .child(window_btn(
                        "win-close",
                        "icons/window-close.svg",
                        WindowControlArea::Close,
                        theme.danger,
                        theme.text_primary,
                        true,
                        15.0,
                        |_, window, _| window.remove_window(),
                    )),
            )
        })
}

pub fn window_btn(
    id: &'static str,
    icon_path: &'static str,
    area: WindowControlArea,
    hover_bg: Hsla,
    text_color: Hsla,
    is_close: bool,
    size: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let icon_color = if is_close {
        gpui_kit::white()
    } else {
        text_color
    };

    div()
        .id(id)
        .group(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(46.0))
        .h_full()
        .window_control_area(area)
        .hover(move |style| style.bg(hover_bg))
        .on_click(on_click)
        .child(
            svg()
                .size(px(size))
                .text_color(text_color)
                .group_hover(id, move |style| style.text_color(icon_color))
                .path(icon_path),
        )
}
