//! Pattern: Value Object – the name of a renderer as a checked kebab word.

use std::fmt;

use super::id::is_kebab;

/// The name of a renderer (our adapter crate over one engine, or a plain terminal). The list of renderers that EXIST is data:
/// the registry file names them ([`super::ComponentRegistry::renderers`]); this type only checks the shape of one word, so a
/// word the registry does not list is a finding of [`super::check_registry`], not a parse error.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Renderer(String);

impl Renderer {
    /// The renderer word when `written` is a kebab word (the shape of a [`super::ComponentId`]).
    #[must_use]
    pub fn new(written: &str) -> Option<Self> {
        is_kebab(written).then(|| Self(written.to_owned()))
    }

    /// The word as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Renderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
