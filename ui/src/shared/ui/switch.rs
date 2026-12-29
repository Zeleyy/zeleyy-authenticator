use gpui_kit::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use crate::shared::AppTheme;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    on_change: Option<Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<AppTheme>();
        let checked = self.checked;

        let track_bg = if checked {
            theme.primary
        } else {
            theme.bg_surface
        };

        let thumb_left = if checked { px(26.0) } else { px(2.0) };

        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .w(px(48.0))
            .h(px(24.0))
            .rounded(px(24.0))
            .bg(track_bg)
            .when(self.disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!self.disabled, |this| {
                this.cursor_pointer()
                    .when_some(self.on_change, |this, handler| {
                        this.on_click(move |_ev, window, cx| {
                            handler(&!checked, window, cx);
                        })
                    })
            })
            .child(
                div()
                    .absolute()
                    .top(px(2.0))
                    .left(thumb_left)
                    .size(px(20.0))
                    .rounded_full()
                    .bg(theme.text_on_primary),
            )
    }
}
