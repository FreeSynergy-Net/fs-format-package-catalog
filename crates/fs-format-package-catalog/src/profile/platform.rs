//! Pattern: Value Object – one platform profile and its one reader, [`PlatformProfile::from_toml`].

use super::read::{backends, only_keys, sandbox, word};
use super::{ProfileError, PublisherClass};
use crate::backend::Backend;
use crate::sandbox::Sandbox;

/// The largest profile file read.
pub const MAX_PROFILE_BYTES: usize = 16 * 1024;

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
