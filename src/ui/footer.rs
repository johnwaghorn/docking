use gpui::{Div, div, prelude::*, px, rgb};

use super::theme;

const VERSION: &str = concat!("Docking v", env!("CARGO_PKG_VERSION"));
const REPO_URL: &str = "https://github.com/johnwaghorn/docking";

pub fn footer() -> Div {
    let link = div()
        .id("github")
        .cursor_pointer()
        .text_color(rgb(theme::LINK))
        .hover(|el| el.text_color(rgb(theme::LINK_HOVER)))
        .on_click(|_, _, cx| cx.open_url(REPO_URL))
        .child("GitHub");

    div()
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(12.))
        .text_color(rgb(theme::TEXT_SECONDARY))
        .child(VERSION)
        .child(link)
}
