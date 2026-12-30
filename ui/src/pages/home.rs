use gpui_kit::{
    AppContext, Context, Entity, ParentElement, Render, Styled, Window, base::input::InputState,
    div,
};

use crate::{
    app::routes::{Route, navigate},
    shared::{
        I18n,
        ui::{Button, Input},
    },
};

pub struct HomePage {
    search_input: Entity<InputState>,
}

impl HomePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let t = cx.global::<I18n>().clone();

        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(t.home.search.placeholder.clone()));

        Self { search_input }
    }
}

impl Render for HomePage {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        div().flex().flex_col().flex_1().child(
            div()
                .flex()
                .gap_1()
                .items_center()
                .child(
                    Button::new("sidebar-button")
                        .ghost()
                        .icon("icons/menu.svg")
                        .on_click(|_, _, cx| {
                            navigate(Route::Settings, cx);
                        }),
                )
                .child(Input::new(&self.search_input)),
        )
    }
}
