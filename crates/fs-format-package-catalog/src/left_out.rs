//! Pattern: Value Object – a value the parse left out while the offer stays, with its place and a reason from a closed list.
//! Nothing is mended and nothing is dropped without one of these.

use crate::error::Place;

/// Why a value was left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOutReason {
    /// A release without a usable `version` (missing, empty or too long).
    ReleaseWithoutVersion,
    /// A release `date` that is a Unix timestamp: not the ISO form; the release stays, without a date.
    TimestampDate,
    /// A source artifact (`type="source"`): nothing to install.
    SourceArtifact,
    /// An artifact without `<location>`.
    ArtifactWithoutLocation,
    /// An artifact without a `sha256` checksum of 64 lower-case hex digits.
    ArtifactWithoutSha256,
    /// An artifact without a download size in bytes.
    ArtifactWithoutSize,
    /// A further value of a custom key already seen: the first one counts.
    RepeatedCustomKey,
    /// One `fs:fields.` or `fs:uses.` value did not parse, or a key was repeated: the WHOLE declared part is empty.
    DeclaredRefused,
    /// A `<requires><id>` that cannot be carried: the offer has `Requires::NotCarried`.
    RequirementRefused,
    /// A custom value under the reserved key `requires/id`.
    ReservedKey,
}

/// One value left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// Where.
    pub place: Place,
    /// Why.
    pub reason: LeftOutReason,
}
