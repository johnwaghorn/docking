use gpui::{Div, div, prelude::*, px, rgb};

use super::theme;

pub fn card() -> Div {
    div()
        .bg(rgb(theme::CARD))
        .border_1()
        .border_color(rgb(theme::BORDER))
        .rounded(px(10.))
}
