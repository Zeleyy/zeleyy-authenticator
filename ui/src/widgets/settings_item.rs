use gpui_kit::{
    AnyElement, IntoElement, ParentElement, RenderOnce, SharedString, Styled, base::StyledExt, div,
    prelude::FluentBuilder,
};

use crate::shared::AppTheme;

#[derive(IntoElement)]
pub struct SettingsItem {
    label: Option<SharedString>,
    description: Option<AnyElement>,
    control: Option<AnyElement>,
}

impl SettingsItem {
    pub fn new() -> Self {
        Self {
            label: None,
            description: None,
            control: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl RenderOnce for SettingsItem {
    fn render(self, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        let theme = cx.global::<AppTheme>();

        div()
            .flex()
            .justify_between()
            .items_center()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .when_some(self.label, |this, label| {
                        this.child(div().text_base().font_medium().child(label))
                    })
                    .when_some(self.description, |this, description| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(theme.text_secondary)
                                .child(description),
                        )
                    }),
            )
            .when_some(self.control, |this, control| this.child(control))
    }
}
