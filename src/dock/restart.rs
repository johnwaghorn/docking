use std::io;
use std::process::Command;

pub fn restart_dock() -> io::Result<()> {
    let output = Command::new("/usr/bin/killall").arg("Dock").output()?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = format!("killall failed with {}: {}", output.status, stderr.trim());
    Err(io::Error::other(reason))
}
