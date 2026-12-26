//! Pattern: Value Object – one `<release>` of an offer with its usable artifacts, in the order of the file (which release
//! is newest is the consumer's question).

use fs_format_appstream::{Custom, Release};

use crate::artifact::{OfferArtifact, artifact};
use crate::error::{Field, ParseError};
use crate::ids::MAX_ID_BYTES;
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
    let version = written
        .version
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty() && v.len() <= MAX_ID_BYTES);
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
    if date
        .as_ref()
        .is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
    {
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
