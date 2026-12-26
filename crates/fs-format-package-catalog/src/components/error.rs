//! Pattern: Value Object – why a registry file is refused. No raw text of the file is ever echoed.

use std::fmt;

use super::{MAX_COMPONENTS, MAX_FALLBACK_CHAIN, MAX_REGISTRY_BYTES, MAX_RENDERERS, MAX_REQUIRES};

/// Why a registry file is refused. Every variant has a stable [`code`](RegistryError::code).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegistryError {
    /// The text is longer than [`MAX_REGISTRY_BYTES`].
    TooBig,
    /// Not TOML.
    NotToml,
    /// A key this reader does not know, in the named table.
    UnknownKey {
        /// The table, a fixed name of this reader.
        table: &'static str,
    },
    /// A required key is missing.
    Missing {
        /// The key.
        key: &'static str,
    },
    /// A value of the wrong type, not a kebab word or not a full semantic version.
    BadValue {
        /// The key.
        key: &'static str,
    },
    /// More components, renderers, renderer words or parents than the ceilings allow.
    TooMany {
        /// What there is too much of.
        what: &'static str,
    },
    /// A component id twice.
    DuplicateId,
    /// A renderer word twice in one list.
    DoubledRenderer,
    /// `max_fallback_chain` is above the ceiling in code ([`MAX_FALLBACK_CHAIN`]); the data may only lower it.
    BoundAboveCeiling,
}

impl RegistryError {
    /// The stable code of this refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooBig => "registry-too-big",
            Self::NotToml => "registry-not-toml",
            Self::UnknownKey { .. } => "registry-unknown-key",
            Self::Missing { .. } => "registry-missing-key",
            Self::BadValue { .. } => "registry-bad-value",
            Self::TooMany { .. } => "registry-too-many",
            Self::DuplicateId => "registry-duplicate-id",
            Self::DoubledRenderer => "registry-doubled-renderer",
            Self::BoundAboveCeiling => "registry-bound-above-ceiling",
        }
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooBig => write!(f, "the registry is longer than {MAX_REGISTRY_BYTES} bytes"),
            Self::NotToml => f.write_str("the registry is not TOML"),
            Self::UnknownKey { table } => write!(f, "an unknown key in {table}"),
            Self::Missing { key } => write!(f, "missing key {key}"),
            Self::BadValue { key } => write!(f, "bad value of {key}"),
            Self::TooMany { what } => write!(
                f,
                "too many {what} (at most {MAX_COMPONENTS} components, {MAX_RENDERERS} renderers, {MAX_REQUIRES} parents per component)"
            ),
            Self::DuplicateId => f.write_str("a component id twice"),
            Self::DoubledRenderer => f.write_str("a renderer word twice in one list"),
            Self::BoundAboveCeiling => {
                write!(
                    f,
                    "max_fallback_chain is above the ceiling {MAX_FALLBACK_CHAIN}"
                )
            }
        }
    }
}

impl std::error::Error for RegistryError {}
