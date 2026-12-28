use gpui::{Context, Div, prelude::*};

use crate::ui::SettingsView;
use crate::ui::segmented::{segment, track};

pub fn enabled(enabled: bool, cx: &mut Context<SettingsView>) -> Div {
    track()
        .child(
            segment("show", "Show", !enabled)
                .on_click(cx.listener(|this, _, _, cx| this.set_auto_hide_enabled(false, cx))),
        )
        .child(
            segment("autohide", "Auto-hide", enabled)
                .on_click(cx.listener(|this, _, _, cx| this.set_auto_hide_enabled(true, cx))),
        )
}
