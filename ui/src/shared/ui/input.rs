use gpui_kit::{
    AnyElement, App, Entity, Focusable, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window,
    component::input::{Input as KitInput, InputState},
    div,
    prelude::FluentBuilder,
    rems,
};

use crate::shared::AppTheme;

#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    disabled: bool,
    error: Option<SharedString>,
    is_password: bool,
    prefix: Option<AnyElement>,
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            error: None,
            is_password: false,
            prefix: None,
        }
    }

    pub fn prefix(mut self, element: impl IntoElement) -> Self {
        self.prefix = Some(element.into_any_element());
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
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .child(
                KitInput::new(&self.state)
                    .appearance(false)
                    .w_full()
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(border_color)
                    .rounded(rems(0.5))
                    .px(rems(0.5))
                    .py(rems(0.5))
                    .text_size(rems(1.0))
                    .text_color(theme.text_primary)
                    .disabled(self.disabled)
                    .when_some(self.prefix, |this, prefix| this.prefix(prefix))
                    .when(self.disabled, |this| this.opacity(0.6)),
            )
            .when_some(self.error, |this, err_text| {
                this.child(div().text_xs().text_color(theme.danger).child(err_text))
            })
    }
}
