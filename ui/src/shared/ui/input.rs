use gpui_kit::{
    App, Entity, Focusable, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    component::input::{Input as KitInput, InputState},
    div,
    prelude::FluentBuilder,
    rems,
};

use crate::shared::AppTheme;

#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    placeholder: Option<SharedString>,
    disabled: bool,
    error: Option<SharedString>,
    is_password: bool,
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            placeholder: None,
            disabled: false,
            error: None,
            is_password: false,
        }
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn password(mut self) -> Self {
        self.is_password = true;
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<AppTheme>();
        let has_error = self.error.is_some();

        let is_focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let border_color = if has_error {
            theme.danger
        } else if is_focused {
            theme.primary
        } else {
            theme.bg_surface
        };

        div()
            .flex()
            .flex_col()
            .gap(rems(0.25))
            .w_full()
            .child(
                KitInput::new(&self.state)
                    .appearance(false)
                    .w_full()
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(border_color)
                    .rounded(rems(0.5))
                    .px(rems(0.75))
                    .py(rems(0.75))
                    .text_size(rems(1.0))
                    .text_color(theme.text_primary)
                    .disabled(self.disabled)
                    .when(self.disabled, |this| this.opacity(0.6)),
            )
            .when_some(self.error, |this, err_text| {
                this.child(div().text_xs().text_color(theme.danger).child(err_text))
            })
    }
}
