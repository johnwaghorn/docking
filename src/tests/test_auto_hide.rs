use super::mock_dock::{SavedSettings, changes_made, fail_once, start_with};
use super::settings_window::{click, leave_and_return, open_settings};
use gpui::TestAppContext;

const TURN_ON_AUTO_HIDE: &str = "set autohide to true";
const SAVE_FAST_SPEED: &str = "set autohide-time-modifier to 0.15";
const SAVE_INSTANT_SPEED: &str = "set autohide-time-modifier to 0";
const DELETE_SPEED: &str = "delete autohide-time-modifier";
const SAVE_SHORT_DELAY: &str = "set autohide-delay to 0.1";
const SAVE_INSTANT_DELAY: &str = "set autohide-delay to 0";
const RESTART_DOCK: &str = "restart the Dock";

const POSITION_BOTTOM: &str = "bottom";
const AUTO_HIDE_OFF: bool = false;
const AUTO_HIDE_ON: bool = true;
const SPEED_NOT_FAST: Option<f32> = Some(1.0);
const DELAY_NOT_SHORT: Option<f32> = Some(5.0);

#[gpui::test]
fn clicking_speed_or_delay_does_nothing_when_auto_hide_is_off(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "speed-fast");
    click(cx, "speed-instant");
    click(cx, "delay-short");
    click(cx, "delay-instant");

    // Assert
    let expected: [&str; 0] = [];
    let actual = changes_made();
    assert_eq!(
        actual, expected,
        "disabled auto-hide buttons should change nothing"
    );
}

#[gpui::test]
fn clicking_fast_twice_saves_and_restarts_once(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_ON,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "speed-fast");
    click(cx, "speed-fast");

    // Assert
    let expected = [SAVE_FAST_SPEED, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(actual, expected, "the second click should change nothing");
}

#[gpui::test]
fn clicking_again_after_a_failed_save_retries_it(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    fail_once(TURN_ON_AUTO_HIDE);
    let cx = open_settings(cx);

    // Act
    click(cx, "auto-hide-on");
    click(cx, "auto-hide-on");

    // Assert
    let expected = [TURN_ON_AUTO_HIDE, TURN_ON_AUTO_HIDE, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(
        actual, expected,
        "the Dock should only restart after the save that worked"
    );
}

#[gpui::test]
fn instant_speed_and_delay_can_be_set_independently(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_ON,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "speed-instant");
    click(cx, "delay-instant");

    // Assert
    let expected = [
        SAVE_INSTANT_SPEED,
        RESTART_DOCK,
        SAVE_INSTANT_DELAY,
        RESTART_DOCK,
    ];
    assert_eq!(
        changes_made(),
        expected,
        "each control should only change its own timing"
    );
}

#[gpui::test]
fn a_saved_zero_delay_is_instant_not_short(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_ON,
        speed: SPEED_NOT_FAST,
        delay: Some(0.0),
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "delay-instant");
    click(cx, "delay-short");

    // Assert
    let expected = [SAVE_SHORT_DELAY, RESTART_DOCK];
    assert_eq!(
        changes_made(),
        expected,
        "only Short should change a zero delay"
    );
}

#[gpui::test]
fn default_speed_is_still_selected_after_returning(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_ON,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);
    click(cx, "speed-default");
    leave_and_return(cx);

    // Act
    click(cx, "speed-default");

    // Assert
    let expected = [DELETE_SPEED, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(actual, expected, "default should still be selected");
}

#[gpui::test]
fn clicking_fast_again_after_a_failed_restart_only_restarts(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_ON,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    fail_once(RESTART_DOCK);
    let cx = open_settings(cx);

    // Act
    click(cx, "speed-fast");
    click(cx, "speed-fast");

    // Assert
    let expected = [SAVE_FAST_SPEED, RESTART_DOCK, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(actual, expected, "the second click should only restart");
}
