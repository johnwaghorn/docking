use super::card::card;
use super::controls;
use super::divider::divider;
use super::footer::footer;
use super::row::row;
use super::theme;
use crate::dock::{
    self,
    auto_hide::{self, AutoHideSettings},
};
use gpui::{Context, Window, div, prelude::*, px, rgb};

pub struct SettingsView {
    auto_hide: AutoHideSettings,
}

impl SettingsView {
    pub fn new() -> Self {
        let auto_hide_enabled = auto_hide::is_enabled().unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide setting: {e}");
            false
        });
        let auto_hide_speed = auto_hide::speed().unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide speed: {e}");
            None
        });
        let auto_hide_delay = auto_hide::delay().unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide delay: {e}");
            None
        });

        Self {
            auto_hide: AutoHideSettings {
                enabled: auto_hide_enabled,
                speed: auto_hide_speed,
                delay: auto_hide_delay,
            },
        }
    }

    pub fn set_auto_hide_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.auto_hide.enabled == enabled {
            return;
        }
        match auto_hide::set_enabled(enabled) {
            Ok(()) => {
                self.auto_hide.enabled = enabled;
                restart_dock();
            }
            Err(e) => eprintln!("Failed to change Dock auto-hide setting: {e}"),
        }
        cx.notify();
    }

    pub fn set_auto_hide_speed(&mut self, speed: Option<f32>, cx: &mut Context<Self>) {
        if !self.auto_hide.enabled || self.auto_hide.speed == speed {
            return;
        }
        match auto_hide::set_speed(speed) {
            Ok(()) => {
                self.auto_hide.speed = speed;
                restart_dock();
            }
            Err(e) => eprintln!("Failed to change Dock auto-hide speed: {e}"),
        }
        cx.notify();
    }

    pub fn set_auto_hide_delay(&mut self, delay: Option<f32>, cx: &mut Context<Self>) {
        if !self.auto_hide.enabled || self.auto_hide.delay == delay {
            return;
        }
        match auto_hide::set_delay(delay) {
            Ok(()) => {
                self.auto_hide.delay = delay;
                restart_dock();
            }
            Err(e) => eprintln!("Failed to change Dock auto-hide delay: {e}"),
        }
        cx.notify();
    }
}

fn restart_dock() {
    if let Err(e) = dock::restart_dock() {
        eprintln!("Saved the setting, but couldn't restart the Dock: {e}");
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(20.))
            .bg(rgb(theme::WINDOW))
            .text_color(rgb(theme::TEXT))
            .child(card().child(row(
                "Dock",
                "Keep it on screen or hide it until needed.",
                controls::auto_hide::enabled(self.auto_hide.enabled, cx),
            )))
            .child(
                card()
                    .when(!self.auto_hide.enabled, |el| el.opacity(0.45))
                    .child(row(
                        "Speed",
                        "How quickly it slides in and out.",
                        controls::auto_hide::speed(self.auto_hide.speed, cx),
                    ))
                    .child(divider())
                    .child(row(
                        "Delay",
                        "How long it waits before appearing.",
                        controls::auto_hide::delay(self.auto_hide.delay, cx),
                    )),
            )
            .child(footer())
    }
}
