use super::commands::{self, CommandError};

const KEY: &str = "orientation";

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Position {
    Left,
    #[default]
    Bottom,
    Right,
}

pub fn position() -> Result<Position, CommandError> {
    match commands::read_value(KEY)? {
        Some(text) => match text.as_str() {
            "left" => Ok(Position::Left),
            "bottom" => Ok(Position::Bottom),
            "right" => Ok(Position::Right),
            _ => Err(CommandError::InvalidValue(text)),
        },
        None => Ok(Position::default()),
    }
}

pub fn set_position(position: Position) -> Result<(), CommandError> {
    let text = match position {
        Position::Left => "left",
        Position::Bottom => "bottom",
        Position::Right => "right",
    };
    commands::write_string(KEY, text)
}
