use gpui_kit::{Div, InteractiveElement, Stateful, Styled, div, px};

pub fn container() -> Stateful<Div> {
    div()
        .id("main-container")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .max_w(px(1000.))
        .mx_auto()
        .p_2()
}
