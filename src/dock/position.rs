use super::{PreferenceError, preferences};

const KEY: &str = "orientation";

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Position {
    Left,
    #[default]
    Bottom,
    Right,
}

pub fn position() -> Result<Position, PreferenceError> {
    match preferences::read_string(KEY)? {
        Some(text) => match text.as_str() {
            "left" => Ok(Position::Left),
            "bottom" => Ok(Position::Bottom),
            "right" => Ok(Position::Right),
            _ => Err(PreferenceError::InvalidValue(text)),
        },
        None => Ok(Position::default()),
    }
}

pub fn set_position(position: Position) -> Result<(), PreferenceError> {
    let text = match position {
        Position::Left => "left",
        Position::Bottom => "bottom",
        Position::Right => "right",
    };
    preferences::write_string(KEY, text)
}
