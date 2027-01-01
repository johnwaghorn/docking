use super::{fail_if_asked, record_attempt};
use crate::dock::PreferenceError;
use std::cell::RefCell;

pub struct SavedSettings {
    pub position: String,
    pub auto_hide: bool,
    pub speed: Option<f32>,
    pub delay: Option<f32>,
}

thread_local! {
    pub static SAVED: RefCell<SavedSettings> = const {
        RefCell::new(SavedSettings {
            position: String::new(),
            auto_hide: false,
            speed: None,
            delay: None,
        })
    };
}

pub fn load_latest() -> Result<(), PreferenceError> {
    fail_if_asked("load latest", PreferenceError::Unreadable)
}

pub fn read_bool(key: &str) -> Result<Option<bool>, PreferenceError> {
    fail_if_asked(&format!("read {key}"), PreferenceError::Unreadable)?;
    SAVED.with_borrow(|saved| match key {
        "autohide" => Ok(Some(saved.auto_hide)),
        _ => Err(PreferenceError::Unreadable),
    })
}

pub fn read_float(key: &str) -> Result<Option<f32>, PreferenceError> {
    fail_if_asked(&format!("read {key}"), PreferenceError::Unreadable)?;
    SAVED.with_borrow(|saved| match key {
        "autohide-time-modifier" => Ok(saved.speed),
        "autohide-delay" => Ok(saved.delay),
        _ => Err(PreferenceError::Unreadable),
    })
}

pub fn read_string(key: &str) -> Result<Option<String>, PreferenceError> {
    fail_if_asked(&format!("read {key}"), PreferenceError::Unreadable)?;
    SAVED.with_borrow(|saved| match key {
        "orientation" => Ok(Some(saved.position.clone())),
        _ => Err(PreferenceError::Unreadable),
    })
}

pub fn write_bool(key: &str, value: bool) -> Result<(), PreferenceError> {
    record_attempt(format!("set {key} to {value}"))?;
    SAVED.with_borrow_mut(|saved| match key {
        "autohide" => {
            saved.auto_hide = value;
            Ok(())
        }
        _ => Err(PreferenceError::NotSaved),
    })
}

pub fn write_string(key: &str, value: &str) -> Result<(), PreferenceError> {
    record_attempt(format!("set {key} to {value}"))?;
    SAVED.with_borrow_mut(|saved| match key {
        "orientation" => {
            value.clone_into(&mut saved.position);
            Ok(())
        }
        _ => Err(PreferenceError::NotSaved),
    })
}

pub fn write_optional_float(key: &str, value: Option<f32>) -> Result<(), PreferenceError> {
    match value {
        Some(number) => record_attempt(format!("set {key} to {number}"))?,
        None => record_attempt(format!("delete {key}"))?,
    }
    SAVED.with_borrow_mut(|saved| {
        match key {
            "autohide-time-modifier" => saved.speed = value,
            "autohide-delay" => saved.delay = value,
            _ => return Err(PreferenceError::NotSaved),
        }
        Ok(())
    })
}
