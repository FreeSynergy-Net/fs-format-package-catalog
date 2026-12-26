//! Pattern: Value Object – one `<release>` of an offer with its usable artifacts, in the order of the file (which release
//! is newest is the consumer's question).

use fs_format_appstream::{Custom, Release};

use crate::artifact::{OfferArtifact, artifact};
use crate::build_error::BuildError;
use crate::error::{Field, ParseError};
use crate::ids::bounded_version;
use crate::left_out::{LeftOut, LeftOutReason};
use crate::scope::Scope;
use crate::texts::{Texts, texts};

/// One release.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OfferRelease {
    /// `version`, as written (non-empty, at most 128 bytes).
    pub version: String,
    /// `date`, as written (`YYYY-MM-DD` in our catalog); `None` when absent or a Unix timestamp.
    pub date: Option<String>,
    /// `type="development"` or `type="snapshot"`.
    pub development: bool,
    /// The release notes, made plain.
    pub notes: Texts,
    /// The usable artifacts; one without location, checksum or size is left out with its reason.
    pub artifacts: Vec<OfferArtifact>,
}

impl OfferRelease {
    /// A release. The version is held as the reader holds it (trimmed, not empty, at most 128 bytes); a date is not made of
    /// digits only (that is a Unix timestamp, which the reader does not carry); the notes are plain texts ([`Texts::new`]).
    ///
    /// # Errors
    /// [`BuildError::BadVersion`], [`BuildError::NotTrimmed`] or [`BuildError::TimestampDate`]. The number of artifacts and
    /// the length of the texts are bounded by [`write`](crate::write) and [`Catalog::build`](crate::Catalog::build).
    pub fn new(
        version: &str,
        date: Option<String>,
        development: bool,
        notes: Texts,
        artifacts: Vec<OfferArtifact>,
    ) -> Result<Self, BuildError> {
        match bounded_version(version) {
            None => return Err(BuildError::BadVersion),
            Some(trimmed) if trimmed != version => return Err(BuildError::NotTrimmed),
            Some(_) => {}
        }
        if date.as_deref().is_some_and(is_timestamp) {
            return Err(BuildError::TimestampDate);
        }
        if !notes.is_plain() {
            return Err(BuildError::NotPlainText);
        }
        Ok(Self {
            version: version.to_owned(),
            date,
            development,
            notes,
            artifacts,
        })
    }
}

/// A `date` that is a Unix timestamp (digits only, an empty text included): not the ISO form, so it is not carried.
pub(crate) fn is_timestamp(date: &str) -> bool {
    date.bytes().all(|b| b.is_ascii_digit())
}

/// `None` (with the reason in `left_out`) when the release has no usable version.
pub(crate) fn release(
    scope: &Scope<'_>,
    custom: &Custom,
    written: &Release,
    left_out: &mut Vec<LeftOut>,
) -> Result<Option<OfferRelease>, ParseError> {
    let mut leave = |reason| {
        left_out.push(LeftOut {
            place: scope.place(Field::Release),
            reason,
        });
    };
    let version = written.version.as_deref().and_then(bounded_version);
    let Some(version) = version else {
        leave(LeftOutReason::ReleaseWithoutVersion);
        return Ok(None);
    };
    scope.count(
        Field::Artifact,
        written.artifacts.len(),
        scope.limits.max_artifacts(),
    )?;
    let mut date = written.date.clone();
    if let Some(text) = &date {
        scope.text(Field::Release, text)?;
    }
    if date.as_deref().is_some_and(is_timestamp) {
        date = None;
        leave(LeftOutReason::TimestampDate);
    }
    let mut out = OfferRelease {
        version: version.to_owned(),
        date,
        development: matches!(written.kind.as_deref(), Some("development" | "snapshot")),
        notes: texts(scope, Field::ReleaseNotes, &written.description, true)?,
        artifacts: Vec::new(),
    };
    for written in &written.artifacts {
        match artifact(scope, custom, written)? {
            Ok(found) => out.artifacts.push(found),
            Err(reason) => left_out.push(LeftOut {
                place: scope.place(Field::Artifact),
                reason,
            }),
        }
    }
    Ok(Some(out))
}
