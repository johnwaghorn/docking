use super::temporary_domain::TemporaryDomain;
use crate::dock::PreferenceError;
use crate::dock::macos_preferences::{
    read_bool, read_float, read_string, write_bool, write_optional_float, write_string,
};

const KEY: &str = "setting";
const OTHER_KEY: &str = "other-setting";
const DOUBLE_0_15: &str = "<real>0.15</real>";
const DOUBLE_0_1: &str = "<real>0.1</real>";
const TOO_BIG_FOR_F32: &str = "<real>1e300</real>";

#[test]
fn bools_are_saved_and_read_back() {
    let _domain = TemporaryDomain::new("bools");

    for value in [true, false] {
        // Act
        let saved = write_bool(KEY, value);

        // Assert
        assert!(saved.is_ok(), "should save {value}");
        let actual = read_bool(KEY);
        assert!(
            matches!(actual, Ok(Some(read)) if read == value),
            "should read back {value}, got {actual:?}"
        );
    }
}

#[test]
fn floats_are_saved_and_read_back_exactly() {
    let _domain = TemporaryDomain::new("floats");

    for value in [0.15, 0.1, 0.0, 2.5] {
        // Act
        let saved = write_optional_float(KEY, Some(value));

        // Assert
        assert!(saved.is_ok(), "should save {value}");
        assert_reads_exactly(value, "a value saved by the app");
    }
}

#[test]
fn strings_are_saved_and_read_back() {
    // Arrange
    let _domain = TemporaryDomain::new("strings");

    // Act
    let saved = write_string(KEY, "left");

    // Assert
    assert!(saved.is_ok(), "should save the text");
    let actual = read_string(KEY);
    assert!(
        matches!(&actual, Ok(Some(text)) if text == "left"),
        "should read back left, got {actual:?}"
    );
}

#[test]
fn saved_bools_are_seen_in_terminal() {
    let domain = TemporaryDomain::new("seen-bools");

    for (value, expected) in [(true, "1"), (false, "0")] {
        // Act
        let saved = write_bool(KEY, value);

        // Assert
        assert!(saved.is_ok(), "should save {value}");
        assert_seen_in_terminal(&domain, expected, "Type is boolean");
    }
}

#[test]
fn saved_floats_are_seen_in_terminal() {
    let domain = TemporaryDomain::new("seen-floats");

    for (value, expected) in [(0.15, "0.15"), (0.1, "0.1"), (0.0, "0")] {
        // Act
        let saved = write_optional_float(KEY, Some(value));

        // Assert
        assert!(saved.is_ok(), "should save {value}");
        assert_seen_in_terminal(&domain, expected, "Type is float");
    }
}

#[test]
fn saved_strings_are_seen_in_terminal() {
    // Arrange
    let domain = TemporaryDomain::new("seen-strings");

    // Act
    let saved = write_string(KEY, "left");

    // Assert
    assert!(saved.is_ok(), "should save the text");
    assert_seen_in_terminal(&domain, "left", "Type is string");
}

#[test]
fn a_missing_setting_is_none() {
    // Arrange
    let domain = TemporaryDomain::new("missing");
    domain.write_from_terminal(OTHER_KEY, &["-bool", "true"]);

    // Act
    let bool_value = read_bool(KEY);
    let float_value = read_float(KEY);
    let string_value = read_string(KEY);

    // Assert
    assert!(matches!(bool_value, Ok(None)), "got {bool_value:?}");
    assert!(matches!(float_value, Ok(None)), "got {float_value:?}");
    assert!(matches!(string_value, Ok(None)), "got {string_value:?}");
}

#[test]
fn a_domain_that_does_not_exist_is_unreadable() {
    // Arrange
    let _domain = TemporaryDomain::new("nonexistent");

    // Act
    let actual = read_bool(KEY);

    // Assert
    assert!(
        matches!(actual, Err(PreferenceError::Unreadable)),
        "should be an error, not a missing setting, got {actual:?}"
    );
}

#[test]
fn an_empty_domain_counts_as_unreadable() {
    // Arrange
    let domain = TemporaryDomain::new("empty");
    domain.write_from_terminal(KEY, &["-float", "0.15"]);
    let deleted = write_optional_float(KEY, None);
    assert!(deleted.is_ok(), "should delete the only setting");

    // Act
    let actual = read_float(KEY);

    // Assert
    assert!(
        matches!(actual, Err(PreferenceError::Unreadable)),
        "should be an error, got {actual:?}"
    );
}

#[test]
fn saving_none_deletes_the_setting() {
    // Arrange
    let domain = TemporaryDomain::new("delete");
    domain.write_from_terminal(OTHER_KEY, &["-bool", "true"]);
    domain.write_from_terminal(KEY, &["-float", "0.15"]);
    assert_reads_exactly(0.15, "the setting before it is deleted");

    // Act
    let deleted = write_optional_float(KEY, None);
    let deleted_again = write_optional_float(KEY, None);

    // Assert
    assert!(deleted.is_ok(), "should delete a saved setting");
    assert!(deleted_again.is_ok(), "should accept a missing setting");
    let actual = read_float(KEY);
    assert!(matches!(actual, Ok(None)), "should be gone, got {actual:?}");
    let seen = domain.value_in_terminal(KEY);
    assert_eq!(seen, None, "should be gone in Terminal too");
    let other_seen = domain.value_in_terminal(OTHER_KEY);
    assert_eq!(
        other_seen.as_deref(),
        Some("1"),
        "Terminal should still see other settings"
    );
    let other = read_bool(OTHER_KEY);
    assert!(
        matches!(other, Ok(Some(true))),
        "should keep other settings, got {other:?}"
    );
}

#[test]
fn bools_typed_in_terminal_are_accepted() {
    let domain = TemporaryDomain::new("terminal-bools");
    let cases: [(&[&str], bool); 7] = [
        (&["-bool", "true"], true),
        (&["-bool", "false"], false),
        (&["-int", "1"], true),
        (&["-int", "0"], false),
        (&["-float", "1"], true),
        (&["-string", "1"], true),
        (&["-string", "0"], false),
    ];

    for (typed, expected) in cases {
        // Arrange
        domain.write_from_terminal(KEY, typed);

        // Act
        let actual = read_bool(KEY);

        // Assert
        assert!(
            matches!(actual, Ok(Some(read)) if read == expected),
            "{typed:?} should be {expected}, got {actual:?}"
        );
    }
}

#[test]
fn floats_typed_in_terminal_are_accepted() {
    let domain = TemporaryDomain::new("terminal-floats");
    let cases: [(&[&str], f32); 8] = [
        (&["-float", "0.15"], 0.15),
        (&["-float", "0.1"], 0.1),
        (&["-float", "0"], 0.0),
        (&[DOUBLE_0_15], 0.15),
        (&[DOUBLE_0_1], 0.1),
        (&["-int", "2"], 2.0),
        (&["-string", "0.15"], 0.15),
        (&["-string", " 0 "], 0.0),
    ];

    for (typed, expected) in cases {
        // Act
        domain.write_from_terminal(KEY, typed);

        // Assert
        assert_reads_exactly(expected, &format!("{typed:?}"));
    }
}

#[test]
fn invalid_bools_are_rejected() {
    let domain = TemporaryDomain::new("invalid-bools");
    let cases: [&[&str]; 4] = [
        &["-int", "2"],
        &["-float", "0.5"],
        &["-string", "yes"],
        &["-array", "1"],
    ];

    for typed in cases {
        // Arrange
        domain.write_from_terminal(KEY, typed);

        // Act
        let actual = read_bool(KEY);

        // Assert
        assert!(
            matches!(actual, Err(PreferenceError::InvalidValue(_))),
            "{typed:?} should be invalid, got {actual:?}"
        );
    }
}

#[test]
fn invalid_floats_are_rejected() {
    let domain = TemporaryDomain::new("invalid-floats");
    let cases: [&[&str]; 7] = [
        &["-bool", "true"],
        &["-string", "fast"],
        &["-string", "inf"],
        &["-string", "nan"],
        &["<real>inf</real>"],
        &[TOO_BIG_FOR_F32],
        &["-array", "1"],
    ];

    for typed in cases {
        // Arrange
        domain.write_from_terminal(KEY, typed);

        // Act
        let actual = read_float(KEY);

        // Assert
        assert!(
            matches!(actual, Err(PreferenceError::InvalidValue(_))),
            "{typed:?} should be invalid, got {actual:?}"
        );
    }
}

#[test]
fn invalid_strings_are_rejected() {
    // Arrange
    let domain = TemporaryDomain::new("invalid-strings");
    domain.write_from_terminal(KEY, &["-array", "left"]);

    // Act
    let actual = read_string(KEY);

    // Assert
    assert!(
        matches!(actual, Err(PreferenceError::InvalidValue(_))),
        "a list should be invalid, got {actual:?}"
    );
}

fn assert_seen_in_terminal(domain: &TemporaryDomain, expected_value: &str, expected_type: &str) {
    let value = domain.value_in_terminal(KEY);
    let value_type = domain.type_in_terminal(KEY);
    assert_eq!(
        value.as_deref(),
        Some(expected_value),
        "Terminal should see the saved value"
    );
    assert_eq!(
        value_type.as_deref(),
        Some(expected_type),
        "Terminal should see the same type as defaults writes"
    );
}

fn assert_reads_exactly(expected: f32, description: &str) {
    let actual = read_float(KEY);
    assert!(
        matches!(actual, Ok(Some(read)) if read.to_bits() == expected.to_bits()),
        "{description} should be {expected}, got {actual:?}"
    );
}
