use super::banner::{Problem, banner};
use super::card::card;
use super::controls;
use super::divider::divider;
use super::footer::footer;
use super::row::row;
use super::theme;
use super::window_size::window_size;
use crate::dock::{
    self, CommandError,
    auto_hide::{self, AutoHideSettings},
};
use gpui::{Context, Window, div, prelude::*, px, rgb};

pub struct SettingsView {
    auto_hide: AutoHideSettings,
    problem: Option<Problem>,
}

impl SettingsView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.auto_hide = read_settings();
                cx.notify();
            }
        })
        .detach();

        Self {
            auto_hide: read_settings(),
            problem: None,
        }
    }

    pub fn set_auto_hide_enabled(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.auto_hide.enabled == enabled {
            return;
        }
        let saved = auto_hide::set_enabled(enabled);
        if saved.is_ok() {
            self.auto_hide.enabled = enabled;
        }
        self.finish(saved, window, cx);
    }

    pub fn set_auto_hide_speed(
        &mut self,
        speed: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.auto_hide.enabled || self.auto_hide.speed == speed {
            return;
        }
        let saved = auto_hide::set_speed(speed);
        if saved.is_ok() {
            self.auto_hide.speed = speed;
        }
        self.finish(saved, window, cx);
    }

    pub fn set_auto_hide_delay(
        &mut self,
        delay: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.auto_hide.enabled || self.auto_hide.delay == delay {
            return;
        }
        let saved = auto_hide::set_delay(delay);
        if saved.is_ok() {
            self.auto_hide.delay = delay;
        }
        self.finish(saved, window, cx);
    }

    fn finish(
        &mut self,
        saved: Result<(), CommandError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let problem = if let Err(e) = saved {
            eprintln!("Couldn't save the setting: {e}");
            Some(Problem::NotSaved)
        } else if let Err(e) = dock::restart_dock() {
            eprintln!("Saved the setting, but couldn't restart the Dock: {e}");
            Some(Problem::NotRestarted)
        } else {
            None
        };

        if self.problem != problem {
            self.problem = problem;
            window.resize(window_size(problem));
        }
        cx.notify();
    }
}

fn read_settings() -> AutoHideSettings {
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

    AutoHideSettings {
        enabled: auto_hide_enabled,
        speed: auto_hide_speed,
        delay: auto_hide_delay,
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
            .children(self.problem.map(banner))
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
