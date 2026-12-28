use super::card::card;
use super::row::row;
use super::segmented::{segment, track};
use super::theme;
use crate::dock::auto_hide::{self, AutoHideSettings};
use gpui::{Context, Window, div, prelude::*, px, rgb};

pub struct SettingsView {
    auto_hide: AutoHideSettings,
}

impl SettingsView {
    pub fn new() -> Self {
        let enabled = auto_hide::is_enabled().unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide setting: {e:?}");
            false
        });
        let speed = auto_hide::speed().unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide speed: {e:?}");
            None
        });
        let delay = auto_hide::delay().unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide delay: {e:?}");
            None
        });

        Self {
            auto_hide: AutoHideSettings {
                enabled,
                speed,
                delay,
            },
        }
    }

    pub fn choose_auto_hide(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.auto_hide.enabled == enabled {
            return;
        }
        match auto_hide::set_enabled(enabled) {
            Ok(()) => self.auto_hide.enabled = enabled,
            Err(e) => eprintln!("Failed to change the Dock: {e:?}"),
        }
        cx.notify();
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let control = track()
            .child(
                segment("show", "Show", !self.auto_hide.enabled)
                    .on_click(cx.listener(|this, _, _, cx| this.choose_auto_hide(false, cx))),
            )
            .child(
                segment("autohide", "Auto-hide", self.auto_hide.enabled)
                    .on_click(cx.listener(|this, _, _, cx| this.choose_auto_hide(true, cx))),
            );
        let card = card().child(row(
            "Dock",
            "Keep it on screen or hide it until needed.",
            control,
        ));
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
