use std::fmt;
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

pub fn read_bool(key: &str) -> Result<Option<bool>, CommandError> {
    match execute_command(DEFAULTS, &["read", DOMAIN, key]) {
        Ok(text) => Ok(Some(text == "1")),
        Err(CommandError::Failed { code: Some(1), .. }) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write_bool(key: &str, value: bool) -> Result<(), CommandError> {
    let flag = if value { "true" } else { "false" };
    execute_command(DEFAULTS, &["write", DOMAIN, key, "-bool", flag])?;
    Ok(())
}

pub fn read_float(key: &str) -> Result<Option<f32>, CommandError> {
    match execute_command(DEFAULTS, &["read", DOMAIN, key]) {
        Ok(text) => text
            .parse::<f32>()
            .map(Some)
            .map_err(|_| CommandError::InvalidValue(text)),
        Err(CommandError::Failed { code: Some(1), .. }) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write_optional_float(key: &str, value: Option<f32>) -> Result<(), CommandError> {
    match value {
        Some(seconds) => {
            let text = seconds.to_string();
            execute_command(DEFAULTS, &["write", DOMAIN, key, "-float", &text])?;
            Ok(())
        }
        None => match execute_command(DEFAULTS, &["delete", DOMAIN, key]) {
            Ok(_) | Err(CommandError::Failed { code: Some(1), .. }) => Ok(()),
            Err(e) => Err(e),
        },
    }
}

pub fn restart_dock() -> Result<(), CommandError> {
    execute_command("killall", &["Dock"])?;
    Ok(())
}
