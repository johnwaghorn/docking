use super::commands::{self, CommandError};

const KEY: &str = "autohide-delay";

pub fn auto_hide_delay() -> Result<Option<f32>, CommandError> {
    commands::read_float(KEY)
}

pub fn set_auto_hide_delay(delay: Option<f32>) -> Result<(), CommandError> {
    commands::write_optional_float(KEY, delay)?;
    commands::restart_dock()
}
