mod delay;
mod enabled;
mod settings;
mod speed;

pub use delay::{delay, set_delay};
pub use enabled::{is_enabled, set_enabled};
pub use settings::AutoHideSettings;
pub use speed::{set_speed, speed};
