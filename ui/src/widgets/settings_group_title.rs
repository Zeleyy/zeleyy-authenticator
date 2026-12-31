use gpui_kit::{Div, ParentElement, SharedString, Styled, base::StyledExt, div};

use crate::shared::AppTheme;

pub fn settings_group_title(theme: &AppTheme, title: SharedString) -> Div {
    div().flex().flex_col().gap_2().child(
        div()
            .text_color(theme.text_secondary)
            .text_lg()
            .font_medium()
            .child(title),
    )
}
