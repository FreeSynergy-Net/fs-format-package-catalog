//! Pattern: Value Object – why a profile file is refused.

use std::fmt;

use super::MAX_PROFILE_BYTES;

/// Why a profile file is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProfileError {
    /// The text is longer than [`MAX_PROFILE_BYTES`].
    TooBig,
    /// Not TOML (the parser's message).
    NotToml {
        /// The message of the TOML parser.
        message: String,
    },
    /// A key this reader does not know.
    UnknownKey {
        /// The key, as written (cut to 64 bytes).
        key: String,
    },
    /// A required key is missing.
    Missing {
        /// The key.
        key: &'static str,
    },
    /// A value of the wrong type or that is not a plain word.
    BadValue {
        /// The key.
        key: &'static str,
    },
    /// A `sandbox` word outside the closed set `landlock-seccomp | bubblewrap | app-sandbox | appcontainer | android-isolated`
    /// (the word is not echoed).
    UnknownSandbox,
    /// A backend word outside `native | wasm | remote | data`.
    UnknownBackend,
    /// A backend twice in one list.
    DoubledBackend,
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooBig => write!(f, "the profile is longer than {MAX_PROFILE_BYTES} bytes"),
            Self::NotToml { message } => write!(f, "not TOML: {message}"),
            Self::UnknownKey { key } => write!(f, "unknown key {key:?}"),
            Self::Missing { key } => write!(f, "missing key {key}"),
            Self::BadValue { key } => write!(f, "bad value of {key}"),
            Self::UnknownSandbox => f.write_str(
                "a sandbox word outside landlock-seccomp, bubblewrap, app-sandbox, appcontainer, android-isolated",
            ),
            Self::UnknownBackend => {
                f.write_str("a backend word outside native, wasm, remote, data")
            }
            Self::DoubledBackend => f.write_str("a backend twice in one list"),
        }
    }
}

impl std::error::Error for ProfileError {}
