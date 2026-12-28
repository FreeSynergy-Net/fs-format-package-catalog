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
    /// An artifact without a `sha256` checksum of exactly 64 lower-case hex digits (white space inside it counts as bad; the pilot reader already trims the element text).
    ArtifactWithoutSha256,
    /// A remote icon whose `fs-sha256` is not exactly 64 lower-case hex digits (also with surrounding white space): the
    /// icon is not read; a later remote icon with a good hash may still be taken.
    IconBadSha256,
    /// An artifact without a download size in bytes.
    ArtifactWithoutSize,
    /// A further value of a custom key already seen: the first one counts.
    RepeatedCustomKey,
    /// One `fs:fields.` or `fs:uses.` value did not parse, or a key was repeated: the WHOLE declared part is empty.
    DeclaredRefused,
    /// A `<requires><id>` that cannot be carried: the offer has `Requires::NotCarried`.
    RequirementRefused,
    /// An artifact of a schema 2 or 3 file with only one of `arch` and `platform`: the two come together or not at all.
    ArtifactArchPlatformUnpaired,
    /// An artifact of a schema 2 or 3 file whose `arch` or `platform` is not a plain word (the shape of a word: letters, digits,
    /// `-` `_` `.`, a letter first, at most 64 bytes). Foreign triples are never read as words: the consumer maps them from data.
    ArtifactBadArchPlatform,
    /// A schema 3 package whose `fs:backends` has a word outside `native | wasm | remote | data` (also in `fs:platforms.<word>`):
    /// the whole package is left out, never guessed.
    UnknownBackend,
    /// A schema 3 package whose backend values do not read (empty or doubled list, platforms of an undeclared backend or a bad
    /// platform name, a wasm or remote part missing, doubled or malformed, a repeated key): the whole package is left out.
    BackendsRefused,
    /// A schema 3 package that writes a derived flag (`fs:needs-native`, `fs:platform-ready`, `fs:ios-ready`): those are
    /// computed by the consumer, never declared, so the package is left out.
    DerivedFlagWritten,
    /// A `<screenshot>` without a usable source image (a hash of 64 lower-case hex digits, a licence and a source are needed).
    ScreenshotNotUsable,
    /// A `<replaces>` item that is no row: no plain id, no `fs-below` version, or an `fs-kind` that is not `app`, `module` or `data`.
    ReplacedRowNotUsable,
    /// A `<replaces>` row that names the offer itself.
    ReplacedSelf,
    /// A `<replaces>` row whose id an earlier row has: the first counts.
    ReplacedRepeated,
    /// An offer of kind `format` with no `fs:artifact-format` or one that is no plain word: the whole package is left out.
    FormatOfferWithoutWord,
    /// An offer that is not of kind `format` and carries `fs:artifact-format`: the whole package is left out.
    WordOnNonFormatOffer,
    /// A format offer whose `fs:artifact-format` word an earlier format offer of the file already holds: one home per word, the first counts, the
    /// whole package of the second is left out.
    FormatWordHeldTwice,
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
