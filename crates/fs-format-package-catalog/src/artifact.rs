//! Pattern: Value Object – one `<artifact>` of a release as the catalog offers it: where, which file, how big, which
//! signature. The checksum and the signature are only READ; nobody here downloads or verifies.

use fs_format_appstream::{Artifact, Custom};

use crate::error::{Field, ParseError};
use crate::left_out::LeftOutReason;
use crate::platform_words;
use crate::scope::Scope;
use crate::sha256::Sha256;

/// One file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OfferArtifact {
    /// Schema 1: `platform` as written (`x86_64-linux-gnu`), `None` = fits any machine. Schema 2 and 3: the NAME of a node of
    /// the OS tree (`linux`, `fedora`, `macos`), a plain word as written, no list here; `None` together with `arch` = platform
    /// independent. The consumer validates the word against its OS data and never uses it as a path or a command.
    pub platform: Option<String>,
    /// Schema 2 and 3: the machine word (`x86_64`, `aarch64`) as written, a plain word, no list here; `Some` exactly when
    /// `platform` is `Some`. Always `None` in schema 1 (the attribute is not part of that format and is not read).
    pub arch: Option<String>,
    /// The packaging: `fs-format` on the artifact, else the offer's `fs:format`, else `tar.gz`.
    pub format: String,
    /// Every `<location>`, in file order (at least one).
    pub locations: Vec<String>,
    /// The `sha256` checksum, written as exactly 64 lower-case hex digits (no surrounding white space).
    pub sha256: Sha256,
    /// `<size type="download">` in bytes.
    pub download_size: u64,
    /// `<size type="installed">` in bytes, when written.
    pub installed_size: Option<u64>,
    /// The detached signature address: `fs-signature` on the artifact; the offer's `fs:signature` only for an artifact
    /// without its own `fs-format` (the main one).
    pub signature: Option<String>,
}

/// `Ok(Err(reason))` when the artifact is left out; `Err` when a text breaks a bound.
pub(crate) fn artifact(
    scope: &Scope<'_>,
    custom: &Custom,
    written: &Artifact,
) -> Result<Result<OfferArtifact, LeftOutReason>, ParseError> {
    if written.kind.as_deref() == Some("source") {
        return Ok(Err(LeftOutReason::SourceArtifact));
    }
    for text in written
        .locations
        .iter()
        .chain(&written.platform)
        .chain(&written.fs_format)
    {
        scope.text(Field::Artifact, text)?;
    }
    if let Some(text) = &written.fs_signature {
        scope.text(Field::Artifact, text)?;
    }
    let words = match platform_words::read(scope.schema, written) {
        Ok(words) => words,
        Err(reason) => return Ok(Err(reason)),
    };
    if written.locations.is_empty() {
        return Ok(Err(LeftOutReason::ArtifactWithoutLocation));
    }
    let sha256 = written
        .checksums
        .iter()
        .find(|c| c.kind == "sha256")
        .map(|c| c.value.as_str())
        .and_then(|value| Sha256::from_hex(value).ok());
    let Some(sha256) = sha256 else {
        return Ok(Err(LeftOutReason::ArtifactWithoutSha256));
    };
    let size = |kind: &str| {
        written
            .sizes
            .iter()
            .find(|s| s.kind == kind)
            .and_then(|s| s.bytes)
    };
    let Some(download_size) = size("download") else {
        return Ok(Err(LeftOutReason::ArtifactWithoutSize));
    };
    let main = || {
        written
            .fs_format
            .is_none()
            .then(|| custom.first("fs:signature"))
            .flatten()
    };
    Ok(Ok(OfferArtifact {
        platform: words.platform,
        arch: words.arch,
        format: written
            .fs_format
            .as_deref()
            .or_else(|| custom.first("fs:format"))
            .unwrap_or("tar.gz")
            .to_owned(),
        locations: written.locations.clone(),
        sha256,
        download_size,
        installed_size: size("installed"),
        signature: written
            .fs_signature
            .as_deref()
            .or_else(main)
            .map(str::to_owned),
    }))
}
