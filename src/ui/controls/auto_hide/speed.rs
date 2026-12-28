use gpui::{Context, Div, prelude::*};

use crate::ui::SettingsView;
use crate::ui::segmented::{segment, track};

pub fn speed(speed: Option<f32>, cx: &mut Context<SettingsView>) -> Div {
    track()
        .child(
            segment("speed-default", "Default", speed.is_none())
                .on_click(cx.listener(|this, _, _, cx| this.set_auto_hide_speed(None, cx))),
        )
        .child(
            segment("speed-fast", "Fast", speed.is_some())
                .on_click(cx.listener(|this, _, _, cx| this.set_auto_hide_speed(Some(0.15), cx))),
        )
}
