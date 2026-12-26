//! Pattern: Value Object – the execution backends of a package (schema 3): the closed word set `native`, `wasm`, `remote`,
//! `data`, in the package's own order, with what each part needs. The words and the parts are READ here; whether a device may
//! run one of them is a platform profile (see [`PlatformProfile`](crate::PlatformProfile)), never a rule in this type.

use crate::backend_read::{backends_fit, names_fit};
use crate::build_error::BuildError;
use crate::sha256::Sha256;

/// The longest list of platform names of one backend.
pub const MAX_PLATFORM_NAMES: usize = 64;

/// One backend word. A new backend is a decision of the project, so the set is closed; a word outside it never becomes a
/// guessed backend (the package is left out).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Backend {
    /// `native`: compiled code (linked into the host, or an own service process).
    Native,
    /// `wasm`: a core WASM module with a byte ABI.
    Wasm,
    /// `remote`: runs on a server, the device is a client.
    Remote,
    /// `data`: no code at all (sheets, forms, texts, workflows).
    Data,
}

impl Backend {
    /// The word as the catalog and the profile files write it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Wasm => "wasm",
            Self::Remote => "remote",
            Self::Data => "data",
        }
    }

    /// The backend of exactly this word (case counts), `None` for any other text.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Native, Self::Wasm, Self::Remote, Self::Data]
            .into_iter()
            .find(|backend| backend.word() == word)
    }
}

/// A contract version `major.minor`, digits only (each at most 9 digits), as the command contract of the host names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContractVersion {
    /// The major number.
    pub major: u32,
    /// The minor number.
    pub minor: u32,
}

impl ContractVersion {
    /// `major.minor` from digits only; anything else (a sign, a blank, a third number, an empty part) is `None`.
    #[must_use]
    pub fn parse(written: &str) -> Option<Self> {
        let (major, minor) = written.split_once('.')?;
        let number = |part: &str| {
            (!part.is_empty() && part.len() <= 9 && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse().ok())
                .flatten()
        };
        Some(Self {
            major: number(major)?,
            minor: number(minor)?,
        })
    }
}

impl ContractVersion {
    /// The most digits of a part, as the reader holds it (9).
    const MAX_PART: u32 = 999_999_999;

    /// `major.minor`; `None` when a part has more than 9 digits (the reader would not read it back).
    #[must_use]
    pub const fn new(major: u32, minor: u32) -> Option<Self> {
        if major > Self::MAX_PART || minor > Self::MAX_PART {
            return None;
        }
        Some(Self { major, minor })
    }
}

impl std::fmt::Display for ContractVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// One declared backend with the platforms it was built and tested for (names of OS tree nodes as read, no list here).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BackendEntry {
    /// The backend.
    pub backend: Backend,
    /// `fs:platforms.<backend>`: the platform names, in file order; empty = none stated.
    pub platforms: Vec<String>,
}

impl BackendEntry {
    /// A declared backend with its platform names (empty: none stated), held to the rule of the reader: plain words, each
    /// once, at most [`MAX_PLATFORM_NAMES`].
    ///
    /// # Errors
    /// [`BuildError::BadWord`] for a list the reader would refuse.
    pub fn new(backend: Backend, platforms: Vec<String>) -> Result<Self, BuildError> {
        if !names_fit(&platforms) {
            return Err(BuildError::BadWord);
        }
        Ok(Self { backend, platforms })
    }
}

/// What `wasm` needs: the digest of the module artifact and the contract version it implements.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WasmPart {
    /// `fs:wasm-digest`: SHA-256 of the module, 64 lower-case hex digits. Only READ: whoever fetches the module checks it.
    pub digest: Sha256,
    /// `fs:wasm-contract`.
    pub contract: ContractVersion,
}

impl WasmPart {
    /// The wasm part: the digest of the module and the contract version.
    #[must_use]
    pub const fn new(digest: Sha256, contract: ContractVersion) -> Self {
        Self { digest, contract }
    }
}

/// What `remote` needs: the contract version, and whether a server is needed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RemotePart {
    /// `fs:remote-contract`.
    pub contract: ContractVersion,
    /// `fs:remote-needs-server` (`true` or `false`): the installer offers "install on my server".
    pub needs_server: bool,
}

impl RemotePart {
    /// The remote part: the contract version and whether a server is needed.
    #[must_use]
    pub const fn new(contract: ContractVersion, needs_server: bool) -> Self {
        Self {
            contract,
            needs_server,
        }
    }
}

/// The backends of an offer, schema 3 only. The derived flags (`needs-native`, `platform-ready`) are NOT stored here and not
/// read from the file: see [`needs_native`](crate::needs_native) and [`platform_ready`](crate::platform_ready).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Backends {
    /// `fs:backends`: at least one, each at most once, in the order of the package (the host takes the first it can run).
    pub entries: Vec<BackendEntry>,
    /// Present exactly when `wasm` is declared.
    pub wasm: Option<WasmPart>,
    /// Present exactly when `remote` is declared.
    pub remote: Option<RemotePart>,
}

impl Backends {
    /// The backends of an offer: at least one, each once, in the order of the package; `wasm` is `Some` exactly when `wasm`
    /// is declared, `remote` exactly when `remote` is. Only a schema 3 catalog carries them ([`write`](crate::write) refuses
    /// them below).
    ///
    /// # Errors
    /// [`BuildError::BadBackends`] when the list or a part does not fit.
    pub fn new(
        entries: Vec<BackendEntry>,
        wasm: Option<WasmPart>,
        remote: Option<RemotePart>,
    ) -> Result<Self, BuildError> {
        if !backends_fit(&entries, wasm.is_some(), remote.is_some()) {
            return Err(BuildError::BadBackends);
        }
        Ok(Self {
            entries,
            wasm,
            remote,
        })
    }

    /// The declared backends in order.
    pub fn order(&self) -> impl Iterator<Item = Backend> + '_ {
        self.entries.iter().map(|entry| entry.backend)
    }

    /// The platform names of `backend`; empty when it is not declared or none are stated.
    #[must_use]
    pub fn platforms(&self, backend: Backend) -> &[String] {
        self.entries
            .iter()
            .find(|entry| entry.backend == backend)
            .map_or(&[], |entry| entry.platforms.as_slice())
    }
}
