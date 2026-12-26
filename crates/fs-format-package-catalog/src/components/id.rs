//! Pattern: Value Object – the checked names of the component registry: a component id and a renderer word, both a kebab word.

use std::fmt;

/// The longest component id or renderer word.
pub const MAX_COMPONENT_ID_BYTES: usize = 64;

/// A kebab word: lower-case ASCII letters, digits and single hyphens; starts with a letter; no hyphen at the end; 1 to
/// [`MAX_COMPONENT_ID_BYTES`] bytes.
pub(super) fn is_kebab(word: &str) -> bool {
    let bytes = word.as_bytes();
    let plain = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-';
    bytes.len() <= MAX_COMPONENT_ID_BYTES
        && bytes.first().is_some_and(u8::is_ascii_lowercase)
        && bytes.last() != Some(&b'-')
        && bytes.iter().all(plain)
        && !word.contains("--")
}

/// The id of a component (`kanban`, `datetime-pickers`): a kebab word, checked once here.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComponentId(String);

impl ComponentId {
    /// The id when `written` is a kebab word (lower-case letters, digits, single hyphens; starts with a letter; at most
    /// [`MAX_COMPONENT_ID_BYTES`] bytes). No trimming: white space is a bad id.
    #[must_use]
    pub fn new(written: &str) -> Option<Self> {
        is_kebab(written).then(|| Self(written.to_owned()))
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ComponentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
