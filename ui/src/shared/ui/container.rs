use gpui_kit::{Div, Styled, div, px};

pub fn container() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .max_w(px(1200.))
        .mx_auto()
        .p_2()
}
