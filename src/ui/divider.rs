use gpui::{Div, div, prelude::*, px, rgb};

use super::theme;

pub fn divider() -> Div {
    div().h(px(1.)).mx(px(16.)).bg(rgb(theme::BORDER))
}
