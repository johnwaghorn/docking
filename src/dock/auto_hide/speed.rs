use crate::dock::{PreferenceError, preferences};

const KEY: &str = "autohide-time-modifier";

pub fn speed() -> Result<Option<f32>, PreferenceError> {
    preferences::read_float(KEY)
}

pub fn set_speed(speed: Option<f32>) -> Result<(), PreferenceError> {
    preferences::write_optional_float(KEY, speed)
}
