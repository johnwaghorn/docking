use super::mock_dock::{SavedSettings, changes_made, fail_once, start_with};
use super::settings_window::{click, leave_and_return, open_settings};
use gpui::TestAppContext;

const MOVE_LEFT: &str = "set orientation to left";
const MOVE_RIGHT: &str = "set orientation to right";
const MOVE_TO_BOTTOM: &str = "set orientation to bottom";
const SAVE_FAST_SPEED: &str = "set autohide-time-modifier to 0.15";
const RESTART_DOCK: &str = "restart the Dock";
const LOAD_LATEST: &str = "load latest";
const READ_POSITION: &str = "read orientation";

const POSITION_LEFT: &str = "left";
const POSITION_BOTTOM: &str = "bottom";
const AUTO_HIDE_OFF: bool = false;
const AUTO_HIDE_ON: bool = true;
const SPEED_NOT_FAST: Option<f32> = Some(1.0);
const DELAY_NOT_SHORT: Option<f32> = Some(5.0);

#[gpui::test]
fn clicking_right_moves_the_dock_right(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "position-right");

    // Assert
    let expected = [MOVE_RIGHT, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(actual, expected, "should save right, then restart the Dock");
}

#[gpui::test]
fn clicking_bottom_moves_the_dock_back_from_the_left(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_LEFT.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "position-bottom");

    // Assert
    let expected = [MOVE_TO_BOTTOM, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(
        actual, expected,
        "should save bottom, then restart the Dock"
    );
}

#[gpui::test]
fn clicking_left_twice_saves_and_restarts_once(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "position-left");
    click(cx, "position-left");

    // Assert
    let expected = [MOVE_LEFT, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(actual, expected, "the second click should change nothing");
}

#[gpui::test]
fn clicking_left_again_after_a_failed_restart_only_restarts(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    fail_once(RESTART_DOCK);
    let cx = open_settings(cx);

    // Act
    click(cx, "position-left");
    click(cx, "position-left");
    click(cx, "position-left");

    // Assert
    let expected = [MOVE_LEFT, RESTART_DOCK, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(
        actual, expected,
        "only the second click should retry the restart"
    );
}

#[gpui::test]
fn clicking_the_current_position_after_a_failed_save_does_nothing(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    fail_once(MOVE_LEFT);
    let cx = open_settings(cx);
    click(cx, "position-left");

    // Act
    click(cx, "position-bottom");

    // Assert
    let expected = [MOVE_LEFT];
    let actual = changes_made();
    assert_eq!(actual, expected, "nothing was saved, so nothing to restart");
}

#[gpui::test]
fn a_failed_save_does_not_stop_an_earlier_restart_being_retried(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    fail_once(RESTART_DOCK);
    let cx = open_settings(cx);
    click(cx, "position-left");
    fail_once(MOVE_RIGHT);
    click(cx, "position-right");

    // Act
    click(cx, "position-left");

    // Assert
    let expected = [MOVE_LEFT, RESTART_DOCK, MOVE_RIGHT, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(actual, expected, "left should still restart the Dock");
}

#[gpui::test]
fn a_saved_position_is_still_selected_after_returning(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);
    click(cx, "position-left");
    leave_and_return(cx);

    // Act
    click(cx, "position-left");

    // Assert
    let expected = [MOVE_LEFT, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(actual, expected, "left should still be selected");
}

#[gpui::test]
fn a_failed_refresh_keeps_the_previous_settings(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_LEFT.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_ON,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    fail_once(LOAD_LATEST);
    leave_and_return(cx);

    // Act
    click(cx, "position-left");
    click(cx, "speed-fast");

    // Assert
    let expected: [&str; 0] = [];
    let actual = changes_made();
    assert_eq!(
        actual, expected,
        "left should still be selected, and auto-hide should still be off"
    );
}

#[gpui::test]
fn an_unreadable_position_keeps_the_previous_one(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_LEFT.to_owned(),
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);
    start_with(SavedSettings {
        position: POSITION_BOTTOM.to_owned(),
        auto_hide: AUTO_HIDE_ON,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    fail_once(READ_POSITION);
    leave_and_return(cx);

    // Act
    click(cx, "position-left");
    click(cx, "speed-fast");

    // Assert
    let expected = [SAVE_FAST_SPEED, RESTART_DOCK];
    let actual = changes_made();
    assert_eq!(
        actual, expected,
        "left should still be selected, and auto-hide should have been read as on"
    );
}
