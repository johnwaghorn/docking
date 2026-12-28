use crate::dock::commands::{self, CommandError};

const KEY: &str = "autohide";
const APPLE_DEFAULT: bool = false;

pub fn is_enabled() -> Result<bool, CommandError> {
    let saved = commands::read_bool(KEY)?;
    Ok(saved.unwrap_or(APPLE_DEFAULT))
}

pub fn set_enabled(enabled: bool) -> Result<(), CommandError> {
    commands::write_bool(KEY, enabled)?;
    commands::restart_dock()
}
