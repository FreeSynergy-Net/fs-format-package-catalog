//! Pattern: Value Object – a platform profile: which backends a device may run, per publisher class, as DATA read from one TOML
//! file by [`PlatformProfile::from_toml`]. A new or changed profile is a row in that data, never a rule in code; the code
//! matches the closed backend set in one place ([`Backend`]) and reads the rest from here.
//!
//! The file (keys with a hyphen as written; unknown keys refuse the file):
//! ```toml
//! platform = "ios"            # the name of an OS tree node, a plain word
//! wasm-runtime = "webkit"     # optional: the runtime that runs `wasm` on this platform
//! arch = "aarch64"           # optional: the machine word of this device; when named, an artifact with another `arch` does not fit
//! sandbox = "app-sandbox"     # optional: the OS sandbox third-party native code runs in (a CLOSED set, see below)
//! [backends]
//! ours = ["native", "wasm", "remote", "data"]
//! third-party = ["wasm", "remote", "data"]
//! ```
//!
//! `sandbox` is a CLOSED set ([`Sandbox`]): `landlock-seccomp`, `bubblewrap`, `app-sandbox`, `appcontainer`,
//! `android-isolated`. A word outside it refuses the whole profile ([`ProfileError::UnknownSandbox`], the word is not echoed),
//! so a typo can never quietly allow third-party native code. Adding a word to the set is a decision of the user.

use std::fmt;

use crate::backend::Backend;
use crate::ids::is_word;
use crate::sandbox::Sandbox;

/// The largest profile file read.
pub const MAX_PROFILE_BYTES: usize = 16 * 1024;

/// Whose package it is. Not a claim of the catalog: the consumer takes it from the CLASS of the signing key that verified the
/// catalog (a key of ours gives [`Ours`](Self::Ours), every other key [`ThirdParty`](Self::ThirdParty)), never from a text the
/// publisher wrote. There is deliberately NO `Default` and no function in this crate that returns a class: a caller that has
/// not verified a key has no class, and a missing class must never turn into `Ours`. The rows in `tests/publisher_class.rs` and
/// the doc tests below hold that.
///
/// ```compile_fail
/// // A class cannot be defaulted: it must come from a verified key.
/// let _class: fs_format_package_catalog::PublisherClass = Default::default();
/// ```
///
/// ```
/// // Control of the line above: naming the class compiles.
/// let _class = fs_format_package_catalog::PublisherClass::ThirdParty;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PublisherClass {
    /// Our own packages.
    Ours,
    /// Every other publisher.
    ThirdParty,
}

/// One platform profile.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlatformProfile {
    /// The platform name (an OS tree node name, a plain word).
    pub platform: String,
    /// Backends allowed for our own packages, in file order.
    pub ours: Vec<Backend>,
    /// Backends allowed for third-party packages, in file order.
    pub third_party: Vec<Backend>,
    /// The machine word of the device (a plain word, as the artifact `arch` is written), when the profile names it: an artifact
    /// that carries an `arch` must then carry exactly this one. Without it every `arch` of an artifact fits.
    pub arch: Option<String>,
    /// The runtime that runs `wasm` here, when named.
    pub wasm_runtime: Option<String>,
    /// The OS sandbox for third-party native code, when named (a closed set). Without it third-party `native` is refused
    /// (`native-needs-sandbox`).
    pub sandbox: Option<Sandbox>,
}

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

fn cut(text: &str) -> String {
    text.chars().take(16).collect()
}

fn only_keys(table: &toml::Table, known: &[&str]) -> Result<(), ProfileError> {
    match table.keys().find(|key| !known.contains(&key.as_str())) {
        None => Ok(()),
        Some(key) => Err(ProfileError::UnknownKey { key: cut(key) }),
    }
}

fn word(table: &toml::Table, key: &'static str) -> Result<Option<String>, ProfileError> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::String(text)) if is_word(text) => Ok(Some(text.clone())),
        Some(_) => Err(ProfileError::BadValue { key }),
    }
}

fn sandbox(table: &toml::Table) -> Result<Option<Sandbox>, ProfileError> {
    word(table, "sandbox")?
        .map(|text| Sandbox::from_word(&text).ok_or(ProfileError::UnknownSandbox))
        .transpose()
}

fn backends(table: &toml::Table, key: &'static str) -> Result<Vec<Backend>, ProfileError> {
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

impl PlatformProfile {
    /// Reads one profile from TOML text: the ONE reader of this crate for the profile data.
    ///
    /// # Errors
    /// A [`ProfileError`]: too big, not TOML, an unknown key, a missing `platform` or `[backends]` list, a value that is not a
    /// plain word, an unknown sandbox word, an unknown or doubled backend word.
    pub fn from_toml(text: &str) -> Result<Self, ProfileError> {
        if text.len() > MAX_PROFILE_BYTES {
            return Err(ProfileError::TooBig);
        }
        let table: toml::Table =
            text.parse()
                .map_err(|error: toml::de::Error| ProfileError::NotToml {
                    message: error.message().to_owned(),
                })?;
        only_keys(
            &table,
            &["platform", "arch", "wasm-runtime", "sandbox", "backends"],
        )?;
        let Some(toml::Value::Table(lists)) = table.get("backends") else {
            return Err(ProfileError::Missing { key: "backends" });
        };
        only_keys(lists, &["ours", "third-party"])?;
        let platform =
            word(&table, "platform")?.ok_or(ProfileError::Missing { key: "platform" })?;
        Ok(Self {
            platform,
            ours: backends(lists, "ours")?,
            third_party: backends(lists, "third-party")?,
            arch: word(&table, "arch")?,
            wasm_runtime: word(&table, "wasm-runtime")?,
            sandbox: sandbox(&table)?,
        })
    }

    /// The backends this profile allows for `class`.
    #[must_use]
    pub fn allowed(&self, class: PublisherClass) -> &[Backend] {
        match class {
            PublisherClass::Ours => &self.ours,
            PublisherClass::ThirdParty => &self.third_party,
        }
    }
}
