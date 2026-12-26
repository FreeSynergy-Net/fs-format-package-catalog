//! Pattern: Strategy – the DERIVED answers about backends, computed from the declared values and a platform profile, never
//! stored in the file and never read from it (a publisher cannot declare them): [`needs_native`], [`platform_ready`] and the
//! one decision [`choose_backend`] they both rest on, which also says why not ([`NotReady`]).
//!
//! What "the artifact exists" means (decided here, in one place): `data` has no code and `remote` runs on a server, so both
//! exist on every platform; `native` and `wasm` exist where `fs:platforms.<backend>` names the platform of the profile, by
//! exact name (matching along the OS tree is the consumer's, it holds the tree).

use std::fmt;

use crate::backend::Backend;
use crate::offer::SoftwareOffer;
use crate::profile::{PlatformProfile, PublisherClass};

/// Why no backend of a package can run under a profile: the line the installer shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotReady {
    /// The package declares no backends (a file below schema 3, or none written): nothing says it can run.
    NoBackendsDeclared,
    /// None of the declared backends is allowed for this publisher class on this platform.
    NoAllowedBackend,
    /// A backend is allowed, but the package has no artifact for the platform (`native`, `wasm` without the platform named).
    NoArtifactForPlatform,
    /// Third-party `native` is allowed by the profile but the profile names no sandbox for it.
    NativeNeedsSandbox,
}

impl NotReady {
    /// The reason as a word (kebab case).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::NoBackendsDeclared => "no-backends-declared",
            Self::NoAllowedBackend => "no-allowed-backend",
            Self::NoArtifactForPlatform => "no-artifact-for-platform",
            Self::NativeNeedsSandbox => "native-needs-sandbox",
        }
    }
}

impl fmt::Display for NotReady {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// True when the package cannot run without native code: it declares backends and every one of them is `native`. Derived from
/// `fs:backends` only. A package that declares no backends is `false` here ("not declared" is not "needs native"); its
/// readiness is `false` as well ([`NotReady::NoBackendsDeclared`]).
#[must_use]
pub fn needs_native(offer: &SoftwareOffer) -> bool {
    offer
        .backends
        .as_ref()
        .is_some_and(|b| b.order().all(|backend| backend == Backend::Native))
}

/// The first backend, in the package's order, that the profile allows for `class` and whose artifact exists on the platform.
///
/// # Errors
/// [`NotReady`] with the most telling reason: the sandbox first (it names a fix), then the missing artifact, then that nothing
/// is allowed, and at the start that nothing is declared.
pub fn choose_backend(
    offer: &SoftwareOffer,
    profile: &PlatformProfile,
    class: PublisherClass,
) -> Result<Backend, NotReady> {
    let backends = offer
        .backends
        .as_ref()
        .ok_or(NotReady::NoBackendsDeclared)?;
    let allowed = profile.allowed(class);
    let mut why = NotReady::NoAllowedBackend;
    for backend in backends.order().filter(|b| allowed.contains(b)) {
        if backend == Backend::Native
            && class == PublisherClass::ThirdParty
            && profile.sandbox.is_none()
        {
            why = NotReady::NativeNeedsSandbox;
            continue;
        }
        let exists = match backend {
            Backend::Data | Backend::Remote => true,
            Backend::Native | Backend::Wasm => {
                backends.platforms(backend).contains(&profile.platform)
            }
        };
        if exists {
            return Ok(backend);
        }
        if why == NotReady::NoAllowedBackend {
            why = NotReady::NoArtifactForPlatform;
        }
    }
    Err(why)
}

/// True when some declared backend is allowed by `profile` for `class` and its artifact exists: derived, never declared.
/// (`ios-ready` is this with the profile `ios`.) `class` is what the consumer verified about the publisher.
#[must_use]
pub fn platform_ready(
    offer: &SoftwareOffer,
    profile: &PlatformProfile,
    class: PublisherClass,
) -> bool {
    choose_backend(offer, profile, class).is_ok()
}
