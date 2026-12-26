//! Pattern: Value Object – the small readers of one profile TOML table: keys, plain words, the sandbox word and the backend lists.

use super::ProfileError;
use crate::backend::Backend;
use crate::ids::is_word;
use crate::sandbox::Sandbox;

pub(super) fn cut(text: &str) -> String {
    text.chars().take(16).collect()
}

pub(super) fn only_keys(table: &toml::Table, known: &[&str]) -> Result<(), ProfileError> {
    match table.keys().find(|key| !known.contains(&key.as_str())) {
        None => Ok(()),
        Some(key) => Err(ProfileError::UnknownKey { key: cut(key) }),
    }
}

pub(super) fn word(table: &toml::Table, key: &'static str) -> Result<Option<String>, ProfileError> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::String(text)) if is_word(text) => Ok(Some(text.clone())),
        Some(_) => Err(ProfileError::BadValue { key }),
    }
}

pub(super) fn sandbox(table: &toml::Table) -> Result<Option<Sandbox>, ProfileError> {
    word(table, "sandbox")?
        .map(|text| Sandbox::from_word(&text).ok_or(ProfileError::UnknownSandbox))
        .transpose()
}

pub(super) fn backends(
    table: &toml::Table,
    key: &'static str,
) -> Result<Vec<Backend>, ProfileError> {
    let Some(toml::Value::Array(items)) = table.get(key) else {
        return Err(if table.contains_key(key) {
            ProfileError::BadValue { key }
        } else {
            ProfileError::Missing { key }
        });
    };
    let mut out = Vec::new();
    for item in items {
        let toml::Value::String(text) = item else {
            return Err(ProfileError::BadValue { key });
        };
        let backend = Backend::from_word(text).ok_or(ProfileError::UnknownBackend)?;
        if out.contains(&backend) {
            return Err(ProfileError::DoubledBackend);
        }
        out.push(backend);
    }
    Ok(out)
}
