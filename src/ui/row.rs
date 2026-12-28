use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

use super::theme;

pub fn row(title: &'static str, helper_text: &'static str, control: Div) -> Div {
    let label = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(3.))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(helper_text),
        );

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .px(px(16.))
        .py(px(14.))
        .child(label)
        .child(control)
}
