use super::mock_commands::{SavedSettings, changes_made, fail_once, start_with};
use super::settings_window::{click, open_settings};
use gpui::TestAppContext;

const TURN_ON_AUTO_HIDE: &str = "defaults write com.apple.dock autohide -bool true";
const SAVE_FAST_SPEED: &str = "defaults write com.apple.dock autohide-time-modifier -float 0.15";
const RESTART_DOCK: &str = "killall Dock";

const POSITION_BOTTOM: &str = "bottom";
const AUTO_HIDE_OFF: &str = "0";
const AUTO_HIDE_ON: &str = "1";
const SPEED_NOT_FAST: &str = "1";
const DELAY_NOT_SHORT: &str = "5";

#[gpui::test]
fn clicking_speed_or_delay_does_nothing_when_auto_hide_is_off(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM,
        auto_hide: AUTO_HIDE_OFF,
        speed: SPEED_NOT_FAST,
        delay: DELAY_NOT_SHORT,
    });
    let cx = open_settings(cx);

    // Act
    click(cx, "speed-fast");
    click(cx, "delay-short");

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
        position: POSITION_BOTTOM,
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
        position: POSITION_BOTTOM,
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
fn clicking_fast_again_after_a_failed_restart_only_restarts(cx: &mut TestAppContext) {
    // Arrange
    start_with(SavedSettings {
        position: POSITION_BOTTOM,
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
