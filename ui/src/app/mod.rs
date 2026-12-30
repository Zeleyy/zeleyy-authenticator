use gpui_kit::*;

pub mod routes;

use crate::app::routes::{AppRouter, Route, Router};
use crate::shared::AppTheme;
use crate::widgets::titlebar::titlebar;

pub struct MainWindow {
    _router_subscription: Subscription,
}

impl MainWindow {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let router = cx.new(|_| Router::new(Route::Home));
        cx.set_global(AppRouter(router.clone()));

        let _router_subscription = cx.observe(&router, |_, _, cx| cx.notify());

        Self {
            _router_subscription,
        }
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<AppTheme>().clone();

        let router = cx.global::<AppRouter>().0.clone();
        let current_page = router.update(cx, |r, cx| r.resolve_view(window, cx));

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_primary)
            .text_color(theme.text_primary)
            .child(titlebar(window, &theme, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .max_w(px(1200.))
                    .mx_auto()
                    .p_2()
                    .child(current_page),
            )
    }
}
