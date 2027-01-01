pub mod auto_hide;
pub mod macos_preferences;
mod position;
#[cfg(not(test))]
mod restart;

#[cfg(test)]
use crate::tests::mock_dock::{macos_preferences as preferences, restart};
#[cfg(not(test))]
use macos_preferences as preferences;

pub use macos_preferences::PreferenceError;
pub use position::{Position, position, set_position};
pub use preferences::load_latest;
pub use restart::restart_dock;
