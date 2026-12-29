use gpui_kit::{
    App, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window,
    component::{ElementExt, Icon, IconName, Selectable, StyledExt, popover::Popover},
    div,
    prelude::FluentBuilder,
    px, rems,
};
use std::rc::Rc;

use crate::shared::{AppTheme, ui::Button};

type OnChange<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Select<T: Clone + PartialEq + 'static> {
    id: SharedString,
    options: Vec<(T, SharedString)>,
    selected: Option<T>,
    placeholder: SharedString,
    disabled: bool,
    error: Option<SharedString>,
    popover_style: StyleRefinement,
    on_change: Option<OnChange<T>>,
}

impl<T: Clone + PartialEq + 'static> Select<T> {
    pub fn new(id: impl Into<SharedString>, options: Vec<(T, SharedString)>) -> Self {
        Self {
            id: id.into(),
            options,
            selected: None,
            placeholder: SharedString::default(),
            disabled: false,
            error: None,
            popover_style: StyleRefinement::default(),
            on_change: None,
        }
    }

    pub fn selected(mut self, value: Option<T>) -> Self {
        self.selected = value;
        self
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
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

    /// Стили popover поверх стандартных: `.popover_style(|s| s.p_2())`
    pub fn popover_style(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.popover_style = f(self.popover_style);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Select<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let width = window.use_keyed_state(self.id.clone(), cx, |_, _| px(0.));
        let trigger_width: Pixels = *width.read(cx);

        let theme = cx.global::<AppTheme>();
        let (bg, text, primary, danger) = (
            theme.bg_secondary,
            theme.text_primary,
            theme.primary,
            theme.danger,
        );

        let label = self
            .options
            .iter()
            .find(|(value, _)| self.selected.as_ref() == Some(value))
            .map(|(_, label)| label.clone())
            .unwrap_or(self.placeholder);

        let trigger = Button::new(self.id.clone())
            .secondary()
            .disabled(self.disabled)
            .full_width()
            .child(
                div()
                    .flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(label)
                    .child(Icon::new(IconName::ChevronDown)),
            );

        let options = self.options;
        let selected = self.selected;
        let on_change = self.on_change;
        let popover_style = self.popover_style;

        let popover = Popover::new(self.id)
            .trigger(trigger)
            .appearance(false)
            .w(trigger_width)
            .p(rems(0.25))
            .bg(bg)
            .text_color(text)
            .border_1()
            .border_color(primary)
            .rounded(rems(0.5))
            .shadow_md()
            .refine_style(&popover_style)
            .content(move |_, _, cx| {
                let popover = cx.entity();

                div()
                    .id("options")
                    .flex()
                    .flex_col()
                    .max_h(rems(16.))
                    .overflow_y_scroll()
                    .children(options.iter().enumerate().map(|(ix, (value, label))| {
                        let value = value.clone();
                        let popover = popover.clone();
                        let on_change = on_change.clone();

                        Button::new(ix)
                            .ghost()
                            .full_width()
                            .selected(selected.as_ref() == Some(&value))
                            .child(div().w_full().child(label.clone()))
                            .on_click(move |_, window, cx| {
                                if let Some(on_change) = &on_change {
                                    on_change(&value, window, cx);
                                }
                                popover.update(cx, |state, cx| state.dismiss(window, cx));
                            })
                    }))
            });

        div()
            .flex()
            .flex_col()
            .gap(rems(0.25))
            .w_full()
            .child(
                div()
                    .w_full()
                    .on_prepaint(move |bounds, _, cx| {
                        width.update(cx, |width, cx| {
                            if *width != bounds.size.width {
                                *width = bounds.size.width;
                                cx.notify();
                            }
                        })
                    })
                    .child(popover),
            )
            .when_some(self.error, |this, error| {
                this.child(div().text_xs().text_color(danger).child(error))
            })
    }
}
