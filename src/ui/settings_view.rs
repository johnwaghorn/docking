use super::banner::{Problem, banner};
use super::card::card;
use super::controls;
use super::divider::divider;
use super::footer::footer;
use super::row::row;
use super::theme;
use super::window_size::window_size;
use crate::dock::{
    self, Position, PreferenceError,
    auto_hide::{self, AutoHideSettings},
};
use gpui::{Context, Window, div, prelude::*, px, rgb};

pub struct SettingsView {
    position: Position,
    auto_hide: AutoHideSettings,
    read_problem: Option<Problem>,
    change_problem: Option<Problem>,
    needs_restart: bool,
}

impl SettingsView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.refresh(window);
                cx.notify();
            }
        })
        .detach();
        let mut view = Self {
            position: Position::default(),
            auto_hide: AutoHideSettings::default(),
            read_problem: None,
            change_problem: None,
            needs_restart: false,
        };
        view.refresh(window);
        view
    }

    fn refresh(&mut self, window: &mut Window) {
        if let Err(e) = dock::load_latest() {
            eprintln!("Couldn't refresh the Dock settings: {e}");
            self.read_problem = Some(Problem::Unreadable);
            self.fit_window(window);
            return;
        }
        let (auto_hide, read_problem) = read_auto_hide_settings(&self.auto_hide);
        self.auto_hide = auto_hide;
        self.read_problem = read_problem;
        match dock::position() {
            Ok(position) => self.position = position,
            Err(e) => {
                eprintln!("Couldn't read Dock position: {e}");
                self.read_problem = Some(Problem::Unreadable);
            }
        }
        self.fit_window(window);
    }

    pub fn set_position(
        &mut self,
        position: Position,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.position == position {
            self.retry_failed_restart(window, cx);
            return;
        }
        let saved = dock::set_position(position);
        if saved.is_ok() {
            self.position = position;
        }
        self.restart_if_saved(saved, window, cx);
    }

    pub fn set_auto_hide_enabled(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.auto_hide.enabled == enabled {
            self.retry_failed_restart(window, cx);
            return;
        }
        let saved = auto_hide::set_enabled(enabled);
        if saved.is_ok() {
            self.auto_hide.enabled = enabled;
        }
        self.restart_if_saved(saved, window, cx);
    }

    pub fn set_auto_hide_speed(
        &mut self,
        speed: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.auto_hide.enabled {
            return;
        }
        if self.auto_hide.speed == speed {
            self.retry_failed_restart(window, cx);
            return;
        }
        let saved = auto_hide::set_speed(speed);
        if saved.is_ok() {
            self.auto_hide.speed = speed;
        }
        self.restart_if_saved(saved, window, cx);
    }

    pub fn set_auto_hide_delay(
        &mut self,
        delay: Option<f32>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.auto_hide.enabled {
            return;
        }
        if self.auto_hide.delay == delay {
            self.retry_failed_restart(window, cx);
            return;
        }
        let saved = auto_hide::set_delay(delay);
        if saved.is_ok() {
            self.auto_hide.delay = delay;
        }
        self.restart_if_saved(saved, window, cx);
    }

    fn restart_if_saved(
        &mut self,
        saved: Result<(), PreferenceError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = saved {
            eprintln!("Couldn't save the setting: {e}");
            self.change_problem = Some(Problem::NotSaved);
        } else {
            self.restart_dock();
        }
        self.fit_window(window);
        cx.notify();
    }

    fn retry_failed_restart(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.needs_restart {
            self.restart_dock();
            self.fit_window(window);
            cx.notify();
        }
    }

    fn restart_dock(&mut self) {
        if let Err(e) = dock::restart_dock() {
            eprintln!("Saved the setting, but couldn't restart the Dock: {e}");
            self.needs_restart = true;
            self.change_problem = Some(Problem::NotRestarted);
        } else {
            self.needs_restart = false;
            self.change_problem = None;
        }
    }

    fn problem(&self) -> Option<Problem> {
        self.change_problem.or(self.read_problem)
    }

    fn fit_window(&self, window: &mut Window) {
        let size = window_size(self.problem());
        if window.viewport_size() != size {
            window.resize(size);
        }
    }
}

fn read_auto_hide_settings(previous: &AutoHideSettings) -> (AutoHideSettings, Option<Problem>) {
    let auto_hide_enabled = auto_hide::is_enabled();
    let auto_hide_speed = auto_hide::speed();
    let auto_hide_delay = auto_hide::delay();
    let any_reads_failed =
        auto_hide_enabled.is_err() || auto_hide_speed.is_err() || auto_hide_delay.is_err();

    let settings = AutoHideSettings {
        enabled: auto_hide_enabled.unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide setting: {e}");
            previous.enabled
        }),
        speed: auto_hide_speed.unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide speed: {e}");
            previous.speed
        }),
        delay: auto_hide_delay.unwrap_or_else(|e| {
            eprintln!("Couldn't read Dock auto-hide delay: {e}");
            previous.delay
        }),
    };
    (settings, any_reads_failed.then_some(Problem::Unreadable))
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
            .children(self.problem().map(banner))
            .child(
                card()
                    .child(row(
                        "Visibility",
                        "Keep it on screen or hide it until needed.",
                        controls::auto_hide::enabled(self.auto_hide.enabled, cx),
                    ))
                    .child(divider())
                    .child(row(
                        "Position",
                        "Which edge of the screen it sits on.",
                        controls::position(self.position, cx),
                    )),
            )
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
