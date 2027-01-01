use super::mock_commands::{SavedSettings, changes_made, fail_once, start_with};
use super::settings_window::{click, open_settings};
use gpui::TestAppContext;

const MOVE_LEFT: &str = "defaults write com.apple.dock orientation -string left";
const MOVE_RIGHT: &str = "defaults write com.apple.dock orientation -string right";
const MOVE_TO_BOTTOM: &str = "defaults write com.apple.dock orientation -string bottom";
const RESTART_DOCK: &str = "killall Dock";

const POSITION_LEFT: &str = "left";
const POSITION_BOTTOM: &str = "bottom";
const AUTO_HIDE_OFF: &str = "0";
const SPEED_NOT_FAST: &str = "1";
const DELAY_NOT_SHORT: &str = "5";

#[gpui::test]
fn clicking_right_moves_the_dock_right(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM,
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
        position: POSITION_LEFT,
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
        position: POSITION_BOTTOM,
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
        position: POSITION_BOTTOM,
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
        position: POSITION_BOTTOM,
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
        position: POSITION_BOTTOM,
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
