pub mod auto_hide;
mod commands;
mod position;

pub use commands::{CommandError, restart_dock};
pub use position::{Position, position, set_position};
