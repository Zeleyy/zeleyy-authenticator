use gpui_kit::{
    App, AppContext, Context, Entity, Global, Render, Window,
    base::{NavMotion, NavStackState},
};

pub struct Navigator(pub Entity<NavStackState>);

impl Global for Navigator {}

pub fn navigate<P: Render>(
    new_page: fn(&mut Window, &mut Context<P>) -> P,
    window: &mut Window,
    cx: &mut App,
) {
    let stack = cx.global::<Navigator>().0.clone();
    let page = cx.new(|cx| new_page(window, cx));
    stack.update(cx, |stack, cx| stack.push(page, NavMotion::Immediate, cx));
}

pub fn go_back(cx: &mut App) {
    let stack = cx.global::<Navigator>().0.clone();
    stack.update(cx, |stack, cx| {
        stack.pop(NavMotion::Immediate, cx);
    });
}
