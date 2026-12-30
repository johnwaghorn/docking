use gpui::{Div, FontWeight, Stateful, div, prelude::*, px, rgb};

use super::theme;

pub fn segment(id: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(|| id.into())
        .flex_1()
        .h(px(36.))
        .rounded(px(7.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::TEXT_SECONDARY))
        .when(selected, |el| {
            el.bg(rgb(theme::SEGMENT_SELECTED))
                .text_color(rgb(theme::TEXT_SELECTED))
        })
        .child(label)
}

pub fn track() -> Div {
    div()
        .flex()
        .gap(px(4.))
        .p(px(4.))
        .flex_none()
        .w(px(184.))
        .bg(rgb(theme::TRACK))
        .rounded(px(10.))
}
