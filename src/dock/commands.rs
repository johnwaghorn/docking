use std::process::Command;

const DOMAIN: &str = "com.apple.dock";

#[derive(Debug)]
pub enum CommandError {
    NotStarted(String),
    Failed { code: Option<i32>, stderr: String },
}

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
    match execute_command("defaults", &["read", DOMAIN, key]) {
        Ok(text) => Ok(Some(text == "1")),
        Err(CommandError::Failed { code: Some(1), .. }) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write_bool(key: &str, value: bool) -> Result<(), CommandError> {
    let flag = if value { "true" } else { "false" };
    execute_command("defaults", &["write", DOMAIN, key, "-bool", flag])?;
    Ok(())
}

pub fn restart_dock() -> Result<(), CommandError> {
    execute_command("killall", &["Dock"])?;
    Ok(())
}
