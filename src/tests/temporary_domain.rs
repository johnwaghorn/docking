//! A temporary place for tests to save real macOS preferences.
//! Used instead of `com.apple.dock`, so tests never change your Dock.

use crate::dock::macos_preferences::load_latest;
use objc2_core_foundation::{CFRetained, CFString};
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::{self, Command};
use std::{env, fs};

thread_local! {
    static DOMAIN: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn domain() -> CFRetained<CFString> {
    DOMAIN.with_borrow(|name| {
        assert!(!name.is_empty(), "create a TemporaryDomain first");
        CFString::from_str(name)
    })
}

pub struct TemporaryDomain {
    name: String,
}

impl TemporaryDomain {
    pub fn new(test: &str) -> Self {
        let name = format!("docking-test-{}-{test}", process::id());
        DOMAIN.set(name.clone());
        Self { name }
    }

    pub fn write_from_terminal(&self, key: &str, value: &[&str]) {
        let written = defaults(&[&["write", &self.name, key], value].concat());
        assert!(written.is_some(), "couldn't write {value:?} with defaults");
        assert!(load_latest().is_ok(), "couldn't pick up {value:?}");
    }

    pub fn value_in_terminal(&self, key: &str) -> Option<String> {
        defaults(&["read", &self.name, key])
    }

    pub fn type_in_terminal(&self, key: &str) -> Option<String> {
        defaults(&["read-type", &self.name, key])
    }
}

impl Drop for TemporaryDomain {
    fn drop(&mut self) {
        DOMAIN.set(String::new());
        defaults(&["delete", &self.name]);
        delete_leftover_file(&self.name);
    }
}

fn defaults(args: &[&str]) -> Option<String> {
    let output = Command::new("/usr/bin/defaults").args(args).output().ok();
    let code = output.as_ref().and_then(|output| output.status.code());
    assert!(
        matches!(code, Some(0 | 1)),
        "defaults failed unexpectedly: {output:?}"
    );
    let output = output.filter(|output| output.status.success())?;
    Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn delete_leftover_file(domain: &str) {
    if let Some(home) = env::var_os("HOME") {
        let folder = PathBuf::from(home).join("Library/Preferences");
        let _ = fs::remove_file(folder.join(format!("{domain}.plist")));
    }
}
