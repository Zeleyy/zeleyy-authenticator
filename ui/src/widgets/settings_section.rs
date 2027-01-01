use gpui_kit::{
    AnyElement, BoxShadow, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, base::StyledExt, div, prelude::FluentBuilder, px, svg,
};

use crate::shared::AppTheme;

#[derive(IntoElement)]
pub struct SettingsSection {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<&'static str>,
    children: Vec<AnyElement>,
    actions: Option<AnyElement>,
}

impl SettingsSection {
    pub fn new(id: impl Into<ElementId>, title: SharedString) -> Self {
        Self {
            id: id.into(),
            title,
            description: None,
            icon: None,
            children: Vec::new(),
            actions: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, path: &'static str) -> Self {
        self.icon = Some(path);
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(
        self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::App,
    ) -> impl gpui_kit::prelude::IntoElement {
        let theme = cx.global::<AppTheme>();

        let len = self.children.len();
        let border_color = theme.border_subtle;

        let items = self.children.into_iter().enumerate().map(|(i, child)| {
            div()
                .when(i + 1 < len, |this| {
                    this.border_b_1().border_color(border_color).pb_2()
                })
                .child(child)
        });

        div()
            .id(self.id)
            .flex()
            .flex_col()
            .bg(theme.bg_secondary)
            .border_1()
            .border_color(theme.border_subtle)
            .rounded_xl()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .p_2()
                    .border_b_1()
                    .border_color(theme.border_subtle)
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .items_center()
                            .when_some(self.icon, |this, icon| {
                                this.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .flex_shrink_0()
                                        .p_2()
                                        .border_1()
                                        .border_color(theme.primary)
                                        .rounded_lg()
                                        .shadow(vec![
                                            BoxShadow::new(
                                                px(0.),
                                                px(0.),
                                                theme.primary_subtle_border,
                                            )
                                            .blur_radius(px(16.))
                                            .spread_radius(px(4.)),
                                        ])
                                        .child(
                                            svg()
                                                .path(icon)
                                                .size(px(20.))
                                                .text_color(theme.primary),
                                        ),
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(div().text_xl().font_semibold().child(self.title))
                                    .when_some(self.description, |this, description| {
                                        this.child(
                                            div()
                                                .text_sm()
                                                .text_color(theme.text_secondary)
                                                .child(description),
                                        )
                                    }),
                            ),
                    )
                    .when_some(self.actions, |this, actions| this.child(actions)),
            )
            .child(div().flex().flex_col().gap_2().p_2().children(items))
    }
}
