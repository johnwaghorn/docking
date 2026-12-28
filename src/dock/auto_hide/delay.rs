use crate::dock::commands::{self, CommandError};

const KEY: &str = "autohide-delay";

pub fn delay() -> Result<Option<f32>, CommandError> {
    commands::read_float(KEY)
}

pub fn set_delay(delay: Option<f32>) -> Result<(), CommandError> {
    commands::write_optional_float(KEY, delay)?;
    commands::restart_dock()
}
