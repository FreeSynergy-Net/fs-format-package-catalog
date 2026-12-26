//! Pattern: Value Object – why a value cannot be built. A closed list; no text of the refused input is echoed. Each reason is
//! a rule that the reader holds too: a value that a builder accepts is a value the reader reads back unchanged.

use std::fmt;

use crate::error::ParseError;
use crate::write::WriteError;

/// Why a builder refuses its input.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BuildError {
    /// A language tag the reader refuses, or would read as another one (`C` is read as no language).
    BadLanguage,
    /// A description, release note or caption that the reader would change (tags, a double blank, a line break).
    NotPlainText,
    /// A name or summary without any content, or a screenshot address, licence or source that is blank.
    BlankText,
    /// A text with white space around it where the reader takes the trimmed text (an address, a licence, a version).
    NotTrimmed,
    /// A version that is empty or longer than the bound of the reader (release, requirement, replaced package).
    BadVersion,
    /// A release date made of digits only (a Unix timestamp): the reader does not carry it.
    TimestampDate,
    /// An artifact without a `<location>`.
    NoLocation,
    /// A `platform` that is no plain word beside an `arch` (the schema 2 and 3 form), or an `arch` that is no plain word.
    BadPlatformWord,
    /// An `arch` without a `platform`.
    ArchWithoutPlatform,
    /// A word (a platform name of a backend) of the wrong shape, doubled, or a list over its bound.
    BadWord,
    /// The backend values do not read back: an empty or doubled list, or a wasm or remote part that does not match the list.
    BadBackends,
    /// A custom key the reader does not carry as a custom value: `requires/id`, a schema 3 key (typed in the backends), a
    /// derived flag.
    ReservedKey,
    /// A custom key that is there twice (the reader keeps the first and names the second).
    RepeatedKey,
    /// The `fs:fields.` and `fs:uses.` values do not parse, or a key is repeated.
    DeclaredRefused,
    /// The kind is not a plain word.
    UnreadableKind,
    /// The custom value `fs:kind` names another kind than the offer.
    KindDisagrees,
    /// An offer that requires itself.
    SelfRequirement,
    /// An offer that replaces itself.
    SelfReplaced,
    /// A package id replaced twice.
    DoubledReplaced,
    /// More entries than the bound of the list.
    TooMany {
        /// The bound.
        limit: usize,
    },
    /// `expires` or `issued` is not a whole second, or no instant the format can write.
    BadInstant,
    /// A schema 2 or 3 head without `issued` or `expires`.
    MissingFreshness,
    /// A schema 2 or 3 head whose `expires` is not after its `issued`.
    ExpiryNotAfterIssue,
    /// A text over the bound of the limits (the origin of the head).
    TextTooLong {
        /// The bound in bytes.
        limit: usize,
    },
    /// The same package id twice among the offers.
    DoubledId,
    /// The catalog cannot be written: the writer's reason.
    Unwritable(WriteError),
    /// The written catalog does not read back: the reader's reason.
    NotReadBack(ParseError),
    /// The written catalog reads back as another value (the head or an offer differs).
    ReadsBackDifferent,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadLanguage => f.write_str("a language tag the reader does not keep"),
            Self::NotPlainText => f.write_str("a text that the reader would change"),
            Self::BlankText => f.write_str("a text without content"),
            Self::NotTrimmed => f.write_str("a text with white space around it"),
            Self::BadVersion => f.write_str("a version that is empty or too long"),
            Self::TimestampDate => f.write_str("a release date that is a Unix timestamp"),
            Self::NoLocation => f.write_str("an artifact without a location"),
            Self::BadPlatformWord => f.write_str("a platform or arch that is no plain word"),
            Self::ArchWithoutPlatform => f.write_str("an arch without a platform"),
            Self::BadWord => f.write_str("a word of the wrong shape, doubled, or too many"),
            Self::BadBackends => f.write_str("backend values that do not read back"),
            Self::ReservedKey => f.write_str("a custom key that is reserved or typed elsewhere"),
            Self::RepeatedKey => f.write_str("a custom key that is repeated"),
            Self::DeclaredRefused => f.write_str("fs:fields or fs:uses values that do not parse"),
            Self::UnreadableKind => f.write_str("a kind that is not a plain word"),
            Self::KindDisagrees => f.write_str("fs:kind names another kind than the offer"),
            Self::SelfRequirement => f.write_str("an offer that requires itself"),
            Self::SelfReplaced => f.write_str("an offer that replaces itself"),
            Self::DoubledReplaced => f.write_str("a package replaced twice"),
            Self::TooMany { limit } => write!(f, "more entries than the limit {limit}"),
            Self::BadInstant => f.write_str("an instant that is no whole second the file can hold"),
            Self::MissingFreshness => f.write_str("a schema 2 or 3 head needs issued and expires"),
            Self::ExpiryNotAfterIssue => f.write_str("expires is not after issued"),
            Self::TextTooLong { limit } => write!(f, "a text longer than {limit} bytes"),
            Self::DoubledId => f.write_str("a package id that is used twice"),
            Self::Unwritable(error) => write!(f, "the catalog cannot be written: {error:?}"),
            Self::NotReadBack(error) => write!(f, "the written catalog does not read: {error}"),
            Self::ReadsBackDifferent => {
                f.write_str("the written catalog reads back as another value")
            }
        }
    }
}

impl std::error::Error for BuildError {}
