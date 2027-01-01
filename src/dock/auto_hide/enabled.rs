use crate::dock::{PreferenceError, preferences};

const KEY: &str = "autohide";
const APPLE_DEFAULT: bool = false;

pub fn is_enabled() -> Result<bool, PreferenceError> {
    let saved = preferences::read_bool(KEY)?;
    Ok(saved.unwrap_or(APPLE_DEFAULT))
}

pub fn set_enabled(enabled: bool) -> Result<(), PreferenceError> {
    preferences::write_bool(KEY, enabled)
}
