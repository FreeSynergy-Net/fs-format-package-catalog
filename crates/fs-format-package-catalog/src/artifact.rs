//! Pattern: Value Object – one `<artifact>` of a release as the catalog offers it: where, which file, how big, which
//! signature. The checksum and the signature are only READ; nobody here downloads or verifies.

use fs_format_appstream::{Artifact, Custom};

use crate::error::{Field, ParseError};
use crate::left_out::LeftOutReason;
use crate::scope::Scope;

/// One file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OfferArtifact {
    /// `platform` (`x86_64-linux-gnu`); `None` = fits any machine.
    pub platform: Option<String>,
    /// The packaging: `fs-format` on the artifact, else the offer's `fs:format`, else `tar.gz`.
    pub format: String,
    /// Every `<location>`, in file order (at least one).
    pub locations: Vec<String>,
    /// The `sha256` checksum: 64 lower-case hex digits.
    pub sha256: String,
    /// `<size type="download">` in bytes.
    pub download_size: u64,
    /// `<size type="installed">` in bytes, when written.
    pub installed_size: Option<u64>,
    /// The detached signature address: `fs-signature` on the artifact; the offer's `fs:signature` only for an artifact
    /// without its own `fs-format` (the main one).
    pub signature: Option<String>,
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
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
    if written.locations.is_empty() {
        return Ok(Err(LeftOutReason::ArtifactWithoutLocation));
    }
    let sha256 = written
        .checksums
        .iter()
        .find(|c| c.kind == "sha256")
        .map(|c| c.value.trim())
        .filter(|value| is_sha256(value));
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
        platform: written.platform.clone(),
        format: written
            .fs_format
            .as_deref()
            .or_else(|| custom.first("fs:format"))
            .unwrap_or("tar.gz")
            .to_owned(),
        locations: written.locations.clone(),
        sha256: sha256.to_owned(),
        download_size,
        installed_size: size("installed"),
        signature: written
            .fs_signature
            .as_deref()
            .or_else(main)
            .map(str::to_owned),
    }))
}
