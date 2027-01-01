#[cfg(test)]
use crate::tests::temporary_domain::domain;
use objc2_core_foundation::{
    CFBoolean, CFNumber, CFPreferencesCopyKeyList, CFPreferencesCopyValue, CFPreferencesSetValue,
    CFPreferencesSynchronize, CFPropertyList, CFRetained, CFString, kCFPreferencesAnyHost,
    kCFPreferencesCurrentUser,
};
use std::fmt;

#[cfg(not(test))]
const DOMAIN: &str = "com.apple.dock";

#[derive(Debug)]
pub enum PreferenceError {
    Unreadable,
    NotSaved,
    InvalidValue(String),
}

impl fmt::Display for PreferenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable => write!(f, "macOS couldn't read the settings"),
            Self::NotSaved => write!(f, "macOS couldn't save the settings"),
            Self::InvalidValue(value) => write!(f, "unexpected value '{value}'"),
        }
    }
}

impl std::error::Error for PreferenceError {}

pub fn load_latest() -> Result<(), PreferenceError> {
    if CFPreferencesSynchronize(&domain(), current_user(), any_host()) {
        Ok(())
    } else {
        Err(PreferenceError::Unreadable)
    }
}

pub fn read_bool(key: &str) -> Result<Option<bool>, PreferenceError> {
    let Some(value) = read_value(key)? else {
        return Ok(None);
    };
    if let Some(flag) = value.downcast_ref::<CFBoolean>() {
        return Ok(Some(flag.as_bool()));
    }
    match as_text(&value).as_deref() {
        Some("1") => Ok(Some(true)),
        Some("0") => Ok(Some(false)),
        _ => Err(invalid_value(&value)),
    }
}

pub fn read_float(key: &str) -> Result<Option<f32>, PreferenceError> {
    let Some(value) = read_value(key)? else {
        return Ok(None);
    };
    match as_text(&value).map(|text| text.parse::<f32>()) {
        Some(Ok(number)) if number.is_finite() => Ok(Some(number)),
        _ => Err(invalid_value(&value)),
    }
}

pub fn read_string(key: &str) -> Result<Option<String>, PreferenceError> {
    let Some(value) = read_value(key)? else {
        return Ok(None);
    };
    match as_text(&value) {
        Some(text) => Ok(Some(text)),
        None => Err(invalid_value(&value)),
    }
}

pub fn write_bool(key: &str, value: bool) -> Result<(), PreferenceError> {
    write_value(key, CFBoolean::new(value))
}

pub fn write_string(key: &str, value: &str) -> Result<(), PreferenceError> {
    write_value(key, &CFString::from_str(value))
}

pub fn write_optional_float(key: &str, value: Option<f32>) -> Result<(), PreferenceError> {
    match value {
        Some(number) => write_value(key, &CFNumber::new_f32(number)),
        None => delete_value(key),
    }
}

fn as_text(value: &CFPropertyList) -> Option<String> {
    if let Some(number) = value.downcast_ref::<CFNumber>() {
        return number.as_f64().map(|number| number.to_string());
    }
    let text = value.downcast_ref::<CFString>()?.to_string();
    Some(text.trim().to_owned())
}

fn invalid_value(value: &CFPropertyList) -> PreferenceError {
    PreferenceError::InvalidValue(format!("{value:?}"))
}

fn read_value(key: &str) -> Result<Option<CFRetained<CFPropertyList>>, PreferenceError> {
    let key = CFString::from_str(key);
    let domain = domain();
    let value = CFPreferencesCopyValue(&key, &domain, current_user(), any_host());

    if value.is_none() && !has_any_settings() {
        return Err(PreferenceError::Unreadable);
    }
    Ok(value)
}

fn has_any_settings() -> bool {
    CFPreferencesCopyKeyList(&domain(), current_user(), any_host()).is_some()
}

fn write_value(key: &str, value: &CFPropertyList) -> Result<(), PreferenceError> {
    save(key, Some(value))
}

fn delete_value(key: &str) -> Result<(), PreferenceError> {
    save(key, None)
}

fn save(key: &str, value: Option<&CFPropertyList>) -> Result<(), PreferenceError> {
    let key = CFString::from_str(key);
    let domain = domain();

    unsafe { CFPreferencesSetValue(&key, value, &domain, current_user(), any_host()) };

    if CFPreferencesSynchronize(&domain, current_user(), any_host()) {
        Ok(())
    } else {
        Err(PreferenceError::NotSaved)
    }
}

#[cfg(not(test))]
fn domain() -> CFRetained<CFString> {
    CFString::from_str(DOMAIN)
}

fn current_user() -> &'static CFString {
    unsafe { kCFPreferencesCurrentUser }
}

fn any_host() -> &'static CFString {
    unsafe { kCFPreferencesAnyHost }
}
