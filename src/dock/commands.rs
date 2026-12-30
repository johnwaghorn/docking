#[cfg(test)]
use crate::tests::mock_commands::execute_command;
use std::fmt;
#[cfg(not(test))]
use std::process::Command;

const DEFAULTS: &str = "defaults";
const DOMAIN: &str = "com.apple.dock";

#[derive(Debug)]
pub enum CommandError {
    NotStarted(String),
    Failed { code: Option<i32>, stderr: String },
    InvalidValue(String),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted(reason) => write!(f, "{reason}"),
            Self::Failed {
                code: Some(code),
                stderr,
            } => write!(f, "command exited with code {code}: {stderr}"),
            Self::Failed { code: None, stderr } => {
                write!(f, "command was stopped by a signal: {stderr}")
            }
            Self::InvalidValue(value) => write!(f, "unexpected value '{value}'"),
        }
    }
}

impl std::error::Error for CommandError {}

#[cfg(not(test))]
fn execute_command(program: &str, args: &[&str]) -> Result<String, CommandError> {
    let output = Command::new(program).args(args).output().map_err(|e| {
        CommandError::NotStarted(format!("Failed to execute '{program}' due to: {e}"))
    })?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(CommandError::Failed {
            code: output.status.code(),
            stderr: stderr.trim().to_owned(),
        })
    }
}

pub fn read_value(key: &str) -> Result<Option<String>, CommandError> {
    match execute_command(DEFAULTS, &["read", DOMAIN, key]) {
        Ok(text) => Ok(Some(text)),
        Err(CommandError::Failed { code: Some(1), .. }) => {
            check_settings_are_readable()?;
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

fn check_settings_are_readable() -> Result<(), CommandError> {
    execute_command(DEFAULTS, &["read", DOMAIN])?;
    Ok(())
}

pub fn read_bool(key: &str) -> Result<Option<bool>, CommandError> {
    match read_value(key)? {
        Some(text) => match text.as_str() {
            "1" => Ok(Some(true)),
            "0" => Ok(Some(false)),
            _ => Err(CommandError::InvalidValue(text)),
        },
        None => Ok(None),
    }
}

pub fn write_bool(key: &str, value: bool) -> Result<(), CommandError> {
    let flag = if value { "true" } else { "false" };
    execute_command(DEFAULTS, &["write", DOMAIN, key, "-bool", flag])?;
    Ok(())
}

pub fn write_string(key: &str, value: &str) -> Result<(), CommandError> {
    execute_command(DEFAULTS, &["write", DOMAIN, key, "-string", value])?;
    Ok(())
}

pub fn read_float(key: &str) -> Result<Option<f32>, CommandError> {
    match read_value(key)? {
        Some(text) => text
            .parse::<f32>()
            .map(Some)
            .map_err(|_| CommandError::InvalidValue(text)),
        None => Ok(None),
    }
}

pub fn write_optional_float(key: &str, value: Option<f32>) -> Result<(), CommandError> {
    match value {
        Some(seconds) => {
            let text = seconds.to_string();
            execute_command(DEFAULTS, &["write", DOMAIN, key, "-float", &text])?;
            Ok(())
        }
        None if read_value(key)?.is_some() => {
            execute_command(DEFAULTS, &["delete", DOMAIN, key])?;
            Ok(())
        }
        None => Ok(()),
    }
}

pub fn restart_dock() -> Result<(), CommandError> {
    execute_command("killall", &["Dock"])?;
    Ok(())
}
