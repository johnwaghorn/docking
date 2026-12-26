use super::segmented::{segment, track};
use super::theme;
use crate::dock;
use gpui::{Context, FontWeight, Window, div, prelude::*, px, rgb};

pub struct SettingsView {
    autohide: bool,
}

impl SettingsView {
    pub fn new() -> Self {
        let autohide = dock::is_autohide_on().unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock setting: {e:?}");
            false
        });
        Self { autohide }
    }

    pub fn choose(&mut self, autohide: bool, cx: &mut Context<Self>) {
        if self.autohide == autohide {
            return;
        }
        match dock::set_autohide(autohide) {
            Ok(()) => self.autohide = autohide,
            Err(e) => eprintln!("Failed to change the Dock: {e:?}"),
        }
        cx.notify();
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let control = track()
            .child(
                segment("show", "Show", !self.autohide)
                    .on_click(cx.listener(|this, _, _, cx| this.choose(false, cx))),
            )
            .child(
                segment("autohide", "Auto-hide", self.autohide)
                    .on_click(cx.listener(|this, _, _, cx| this.choose(true, cx))),
            );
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
                    .child("Dock"),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child("Keep it on screen or hide it until needed."),
            );
        let card = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .px(px(16.))
            .py(px(14.))
            .bg(rgb(theme::CARD))
            .border_1()
            .border_color(rgb(theme::BORDER))
            .rounded(px(10.))
            .child(label)
            .child(control);
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(20.))
            .bg(rgb(theme::WINDOW))
            .text_color(rgb(theme::TEXT))
            .child(card)
    }
}
