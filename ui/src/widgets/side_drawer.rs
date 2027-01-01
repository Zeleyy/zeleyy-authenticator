use gpui_kit::{
    App, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce,
    Styled, Window,
    base::{
        StyledExt,
        animation::ease_in_out_cubic,
        motion::{Presence, Transition},
    },
    div, px, rems, svg,
};
use std::time::Duration;

use crate::{
    app::routes::navigate,
    pages::settings::SettingsPage,
    shared::{AppTheme, I18n, ui::Button},
};

#[derive(IntoElement)]
pub struct SideDrawer {
    id: ElementId,
    is_open: bool,
    on_close: Box<dyn Fn(&mut Window, &mut App) + 'static>,
}

impl SideDrawer {
    pub fn new(id: impl Into<ElementId>, is_open: bool) -> Self {
        Self {
            id: id.into(),
            is_open,
            on_close: Box::new(|_, _| {}),
        }
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Box::new(f);
        self
    }
}

impl RenderOnce for SideDrawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = self.is_open;
        // progress: 0.0 — скрыт, 1.0 — открыт; работает в обе стороны
        let presence = Presence::new(self.id.clone(), is_open)
            .transition(Transition::new(Duration::from_millis(300)).ease(ease_in_out_cubic))
            .sample(window, cx);

        if !presence.should_render() {
            return div().into_any_element();
        }

        let theme = cx.global::<AppTheme>();
        let t = cx.global::<I18n>();
        let drawer_width = px(280.0);
        let on_close = std::rc::Rc::new(self.on_close);
        let close_before_navigate = on_close.clone();

        div()
            .id(self.id)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .bg(theme.backdrop.opacity(presence.progress))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                if is_open {
                    on_close(window, cx);
                }
            })
            .child(
                div()
                    .id("side-drawer-panel")
                    .h_full()
                    .w(drawer_width)
                    .max_w(rems(20.0))
                    .ml(-drawer_width * (1.0 - presence.progress))
                    .bg(theme.bg_secondary)
                    .rounded_r_xl()
                    .p(rems(1.0))
                    .flex()
                    .flex_col()
                    .gap(rems(1.0))
                    .shadow_xl()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .text_xl()
                            .font_semibold()
                            .text_color(theme.primary)
                            .child(t.common.app_name.clone()),
                    )
                    .child(
                        Button::new("nav-settings")
                            .ghost()
                            .full_width()
                            .child(
                                div()
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_start()
                                    .gap_2()
                                    .child(
                                        svg()
                                            .size(px(16.))
                                            .path("icons/settings.svg")
                                            .text_color(theme.primary),
                                    )
                                    .child(t.settings.title.clone()),
                            )
                            .on_click(move |_, window, cx| {
                                close_before_navigate(window, cx);
                                navigate(SettingsPage::new, window, cx);
                            }),
                    ),
            )
            .into_any_element()
    }
}
