use crate::layout::Theme;
use gpui::{prelude::*, *};

pub fn card(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
}
