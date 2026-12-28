use crate::dock::commands::{self, CommandError};

const KEY: &str = "autohide-time-modifier";

pub fn speed() -> Result<Option<f32>, CommandError> {
    commands::read_float(KEY)
}

pub fn set_speed(speed: Option<f32>) -> Result<(), CommandError> {
    commands::write_optional_float(KEY, speed)?;
    commands::restart_dock()
}
