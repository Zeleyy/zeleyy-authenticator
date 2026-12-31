use gpui_kit::{
    Animation, AnimationExt, App, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Styled, Window,
    base::{StyledExt, animation::ease_in_out_cubic},
    div, px, rems,
};
use std::time::Duration;

use crate::{
    app::routes::{Route, navigate},
    shared::{AppTheme, I18n, ui::Button},
};

#[derive(Default, Clone, Copy)]
struct DrawerAnimState {
    was_open: bool,
    is_closing: bool,
    generation: u64,
}

#[derive(IntoElement)]
pub struct SideDrawer {
    id: ElementId,
    is_open: bool,
    on_close: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>>,
    on_navigate: Option<Box<dyn Fn(Route, &mut Window, &mut App) + 'static>>,
}

impl SideDrawer {
    pub fn new(id: impl Into<ElementId>, is_open: bool) -> Self {
        Self {
            id: id.into(),
            is_open,
            on_close: None,
            on_navigate: None,
        }
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Box::new(f));
        self
    }

    pub fn on_navigate(mut self, f: impl Fn(Route, &mut Window, &mut App) + 'static) -> Self {
        self.on_navigate = Some(Box::new(f));
        self
    }
}

impl RenderOnce for SideDrawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let anim_state =
            window.use_keyed_state((self.id.clone(), "side-drawer-anim"), cx, |_, _| {
                DrawerAnimState::default()
            });

        let prev = *anim_state.read(cx);

        if self.is_open && !prev.was_open {
            anim_state.update(cx, |s, _| {
                s.was_open = true;
                s.is_closing = false;
                s.generation += 1;
            });
        } else if !self.is_open && prev.was_open {
            let next_gen = prev.generation + 1;
            anim_state.update(cx, |s, _| {
                s.was_open = false;
                s.is_closing = true;
                s.generation = next_gen;
            });

            // По завершении 300ms окончательно скрываем компонент
            let anim_state_clone = anim_state.clone();
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                let _ = anim_state_clone.update(cx, |s, cx| {
                    if s.generation == next_gen && s.is_closing {
                        s.is_closing = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        }

        let current = *anim_state.read(cx);
        let is_closing = current.is_closing;

        if !self.is_open && !is_closing {
            return div().into_any_element();
        }

        let theme = cx.global::<AppTheme>();
        let t = cx.global::<I18n>();
        let drawer_width = px(280.0);
        let on_close = self.on_close;
        let backdrop = theme.backdrop;

        let slide_anim_id = if is_closing {
            "drawer-slide-out"
        } else {
            "drawer-slide-in"
        };
        let fade_anim_id = if is_closing {
            "drawer-overlay-fade-out"
        } else {
            "drawer-overlay-fade-in"
        };

        div()
            .id(self.id)
            .absolute()
            .inset_0()
            .flex()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                if !is_closing {
                    if let Some(on_close) = &on_close {
                        on_close(window, cx);
                    }
                }
            })
            .child(
                div()
                    .id("side-drawer-panel")
                    .h_full()
                    .w(drawer_width)
                    .max_w(rems(20.0))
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
                        div()
                            .flex()
                            .flex_col()
                            .gap(rems(0.5))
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
                                            .child(t.settings.title.clone()),
                                    )
                                    .on_click(|_, _, cx| {
                                        navigate(Route::Settings, cx);
                                    }),
                            )
                            .child(
                                Button::new("nav-about")
                                    .ghost()
                                    .full_width()
                                    .child(
                                        div()
                                            .flex()
                                            .w_full()
                                            .items_center()
                                            .justify_start()
                                            .child(t.about.title.clone()),
                                    )
                                    .on_click(|_, _, cx| {
                                        navigate(Route::Settings, cx);
                                    }),
                            ),
                    )
                    .with_animation(
                        slide_anim_id,
                        Animation::new(Duration::from_millis(300)).with_easing(ease_in_out_cubic),
                        move |el, delta| {
                            let progress = if is_closing { 1.0 - delta } else { delta };
                            let offset = -drawer_width * (1.0 - progress);
                            el.ml(offset)
                        },
                    ),
            )
            .with_animation(
                fade_anim_id,
                Animation::new(Duration::from_millis(300)).with_easing(ease_in_out_cubic),
                move |el, delta| {
                    let progress = if is_closing { 1.0 - delta } else { delta };
                    el.bg(backdrop.opacity(progress))
                },
            )
            .into_any_element()
    }
}
