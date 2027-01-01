use gpui::{Context, Div, prelude::*};

use crate::ui::SettingsView;
use crate::ui::segmented::{segment, track};

const FAST: Option<f32> = Some(0.15);
const INSTANT: Option<f32> = Some(0.0);

pub fn speed(speed: Option<f32>, cx: &mut Context<SettingsView>) -> Div {
    track()
        .child(
            segment("speed-default", "Default", speed.is_none()).on_click(
                cx.listener(|this, _, window, cx| this.set_auto_hide_speed(None, window, cx)),
            ),
        )
        .child(segment("speed-fast", "Fast", speed == FAST).on_click(
            cx.listener(|this, _, window, cx| this.set_auto_hide_speed(FAST, window, cx)),
        ))
        .child(
            segment("speed-instant", "Instant", speed == INSTANT).on_click(
                cx.listener(|this, _, window, cx| this.set_auto_hide_speed(INSTANT, window, cx)),
            ),
        )
}
