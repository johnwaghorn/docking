use gpui::{Context, Div, prelude::*};

use crate::ui::SettingsView;
use crate::ui::segmented::{segment, track};

const SHORT: Option<f32> = Some(0.1);
const INSTANT: Option<f32> = Some(0.0);

pub fn delay(delay: Option<f32>, cx: &mut Context<SettingsView>) -> Div {
    track()
        .child(
            segment("delay-default", "Default", delay.is_none()).on_click(
                cx.listener(|this, _, window, cx| this.set_auto_hide_delay(None, window, cx)),
            ),
        )
        .child(segment("delay-short", "Short", delay == SHORT).on_click(
            cx.listener(|this, _, window, cx| this.set_auto_hide_delay(SHORT, window, cx)),
        ))
        .child(
            segment("delay-instant", "Instant", delay == INSTANT).on_click(
                cx.listener(|this, _, window, cx| this.set_auto_hide_delay(INSTANT, window, cx)),
            ),
        )
}
