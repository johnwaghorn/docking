pub mod macos_preferences;
pub mod restart;

use crate::dock::PreferenceError;
pub use macos_preferences::SavedSettings;
use std::cell::{Cell, RefCell};

thread_local! {
    static CHANGES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static FAILS_ONCE: Cell<Option<&'static str>> = const { Cell::new(None) };
}

pub fn start_with(saved: SavedSettings) {
    macos_preferences::SAVED.set(saved);
    CHANGES.take();
    FAILS_ONCE.set(None);
}

pub fn fail_once(action: &'static str) {
    FAILS_ONCE.set(Some(action));
}

pub fn changes_made() -> Vec<String> {
    CHANGES.with_borrow(Clone::clone)
}

fn record_attempt(change: String) -> Result<(), PreferenceError> {
    let result = fail_if_asked(&change, PreferenceError::NotSaved);
    CHANGES.with_borrow_mut(|changes| changes.push(change));
    result
}

fn fail_if_asked(action: &str, error: PreferenceError) -> Result<(), PreferenceError> {
    if FAILS_ONCE.get() == Some(action) {
        FAILS_ONCE.set(None);
        return Err(error);
    }
    Ok(())
}
