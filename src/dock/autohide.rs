use super::commands::{self, CommandError};

const KEY: &str = "autohide";

pub fn is_autohide_on() -> Result<bool, CommandError> {
    Ok(commands::read_bool(KEY)?.unwrap_or(false))
}

pub fn set_autohide(autohide: bool) -> Result<(), CommandError> {
    commands::write_bool(KEY, autohide)?;
    commands::restart_dock()
}
