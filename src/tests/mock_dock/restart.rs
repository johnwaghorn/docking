use super::record_attempt;
use std::io;

pub fn restart_dock() -> io::Result<()> {
    record_attempt("restart the Dock".to_owned()).map_err(io::Error::other)
}
