use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

use super::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Unreadable,
    NotSaved,
    NotRestarted,
}

pub fn banner(problem: Problem) -> Div {
    let (message, color) = match problem {
        Problem::Unreadable => ("Couldn't read some Dock settings.", theme::ERROR),
        Problem::NotSaved => ("Couldn't save that setting.", theme::ERROR),
        Problem::NotRestarted => (
            "The Dock didn't restart. Click again to retry.",
            theme::WARNING,
        ),
    };

    let icon = div()
        .flex_none()
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(color))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .child("!");

    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(16.))
        .py(px(10.))
        .border_1()
        .border_color(rgb(color))
        .rounded(px(10.))
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(rgb(color))
        .child(icon)
        .child(message)
}
