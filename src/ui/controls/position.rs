use gpui::{Context, Div, prelude::*};

use crate::dock::Position;
use crate::ui::SettingsView;
use crate::ui::segmented::{segment, track};

pub fn position(position: Position, cx: &mut Context<SettingsView>) -> Div {
    track()
        .child(
            segment("position-left", "Left", position == Position::Left).on_click(
                cx.listener(|this, _, window, cx| this.set_position(Position::Left, window, cx)),
            ),
        )
        .child(
            segment("position-bottom", "Bottom", position == Position::Bottom).on_click(
                cx.listener(|this, _, window, cx| this.set_position(Position::Bottom, window, cx)),
            ),
        )
        .child(
            segment("position-right", "Right", position == Position::Right).on_click(
                cx.listener(|this, _, window, cx| this.set_position(Position::Right, window, cx)),
            ),
        )
}
