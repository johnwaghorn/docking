use gpui::{Context, Div, prelude::*};

use crate::ui::SettingsView;
use crate::ui::segmented::{segment, track};

pub fn enabled(enabled: bool, cx: &mut Context<SettingsView>) -> Div {
    track()
        .child(segment("auto-hide-off", "Show", !enabled).on_click(
            cx.listener(|this, _, window, cx| this.set_auto_hide_enabled(false, window, cx)),
        ))
        .child(segment("auto-hide-on", "Auto-hide", enabled).on_click(
            cx.listener(|this, _, window, cx| this.set_auto_hide_enabled(true, window, cx)),
        ))
}
