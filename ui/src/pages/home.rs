use gpui_kit::{
    AppContext, Context, Entity, ParentElement, Render, Styled, Subscription, Window,
    base::input::InputState, div,
};

use crate::{
    shared::{
        AppTheme, I18n,
        ui::{Button, ButtonSize, Input},
    },
    widgets::side_drawer::SideDrawer,
};

pub struct HomePage {
    search_input: Entity<InputState>,
    is_drawer_open: bool,
    _i18n_subscription: Subscription,
}

impl HomePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let t = cx.global::<I18n>().clone();

        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(t.home.search.placeholder.clone()));

        let _i18n_subscription = cx.observe_global_in::<I18n>(window, |this, window, cx| {
            let text = cx.global::<I18n>().home.search.placeholder.clone();
            this.search_input
                .update(cx, |input, cx| input.set_placeholder(text, window, cx));
        });

        Self {
            search_input,
            is_drawer_open: false,
            _i18n_subscription,
        }
    }
}

impl Render for HomePage {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let theme = cx.global::<AppTheme>();
        let view = cx.entity().downgrade();

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .bg(theme.bg_primary)
                    .rounded_b_md()
                    .p_2()
                    .child(
                        Input::new(&self.search_input).prefix(
                            Button::new("sidebar-button")
                                .ghost()
                                .size(ButtonSize::Sm)
                                .square()
                                .stop_propagation()
                                .icon("icons/menu.svg")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.is_drawer_open = true;
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(
                div().absolute().bottom_2().right_2().child(
                    Button::new("home-fab")
                        .icon("icons/plus.svg")
                        .size(ButtonSize::Xl)
                        .square(),
                ),
            )
            .child(
                SideDrawer::new("home-side-drawer", self.is_drawer_open).on_close(move |_, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.is_drawer_open = false;
                        cx.notify();
                    });
                }),
            )
    }
}
