use crate::dock::{PreferenceError, preferences};

const KEY: &str = "autohide-delay";

pub fn delay() -> Result<Option<f32>, PreferenceError> {
    preferences::read_float(KEY)
}

pub fn set_delay(delay: Option<f32>) -> Result<(), PreferenceError> {
    preferences::write_optional_float(KEY, delay)
}
