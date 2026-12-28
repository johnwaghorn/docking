use gpui::{Context, Div, prelude::*};

use crate::ui::SettingsView;
use crate::ui::segmented::{segment, track};

pub fn delay(delay: Option<f32>, cx: &mut Context<SettingsView>) -> Div {
    track()
        .child(
            segment("delay-default", "Default", delay.is_none())
                .on_click(cx.listener(|this, _, _, cx| this.set_auto_hide_delay(None, cx))),
        )
        .child(
            segment("delay-short", "Short", delay.is_some())
                .on_click(cx.listener(|this, _, _, cx| this.set_auto_hide_delay(Some(0.0), cx))),
        )
}
