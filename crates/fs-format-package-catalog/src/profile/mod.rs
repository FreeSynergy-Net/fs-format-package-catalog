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

mod class;
mod error;
mod platform;
mod read;

pub use class::PublisherClass;
pub use error::ProfileError;
pub use platform::{MAX_PROFILE_BYTES, PlatformProfile};
