mod autohide;
mod commands;
mod delay;
mod speed;

pub use autohide::{is_autohide_on, set_autohide};
pub use delay::{auto_hide_delay, set_auto_hide_delay};
pub use speed::{auto_hide_speed, set_auto_hide_speed};
