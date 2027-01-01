use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, Styled, Subscription, Window,
    base::{NavMotion, NavStack, NavStackState},
    div,
};

pub mod routes;

use crate::app::routes::Navigator;
use crate::pages::home::HomePage;
use crate::shared::AppTheme;
use crate::widgets::titlebar::titlebar;

pub struct MainWindow {
    stack: Entity<NavStackState>,
    _stack_subscription: Subscription,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let stack = cx.new(|_| NavStackState::new());
        let home = cx.new(|cx| HomePage::new(window, cx));
        stack.update(cx, |stack, cx| stack.push(home, NavMotion::Immediate, cx));
        cx.set_global(Navigator(stack.clone()));

        let _stack_subscription = cx.observe(&stack, |_, _, cx| cx.notify());

        Self {
            stack,
            _stack_subscription,
        }
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<AppTheme>().clone();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_primary)
            .text_color(theme.text_primary)
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.blur(cx);
            })
            .child(titlebar(window, &theme, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(NavStack::new(&self.stack).size_full()),
            )
    }
}
