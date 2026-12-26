//! Pattern: Value Object – why a whole catalog is refused, and where. A closed list: each refusal names its place, never
//! a word of the file beyond an id that has passed its check.

use std::fmt;

/// The part of the file a refusal or a left-out value is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The root element `<components>` and its attributes.
    Root,
    /// A `<component>` as a whole.
    Component,
    /// `<id>`.
    Id,
    /// `<name>`.
    Title,
    /// `<summary>`.
    Summary,
    /// `<description>`.
    Description,
    /// `<project_license>`, `<url type="homepage">` or `<icon>`.
    Property,
    /// A `<release>`.
    Release,
    /// The `<description>` of a release.
    ReleaseNotes,
    /// An `<artifact>`.
    Artifact,
    /// A `<custom><value>`.
    Custom,
    /// A `<provides><mediatype>`.
    MediaType,
    /// `<requires><id>`.
    Requires,
    /// The `fs:fields.` and `fs:uses.` values.
    Declared,
}

/// Where in the file: the component by its position (0 = the first `<component>`), its id when known, and the field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// Position of the component; `None` for the root.
    pub component: Option<usize>,
    /// The id of the component, once it has passed its check.
    pub id: Option<String>,
    /// The field.
    pub field: Field,
}

impl Place {
    /// The root element.
    #[must_use]
    pub const fn root() -> Self {
        Self {
            component: None,
            id: None,
            field: Field::Root,
        }
    }
}

/// Why the whole catalog is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The file is larger than the limit (or the limit is above the ceiling of the `AppStream` reader).
    TooBig {
        /// Size of the file.
        bytes: usize,
        /// The limit asked for.
        limit: usize,
    },
    /// The bytes are not UTF-8.
    NotUtf8 {
        /// Bytes before the first bad one.
        valid_up_to: usize,
    },
    /// Not well-formed XML, a DOCTYPE, too many nodes, or a root other than `<components>` (the reader's message).
    NotXml {
        /// The message of the `AppStream` reader.
        message: String,
    },
    /// The root has no `fs-serial`.
    NoSerial,
    /// `fs-serial`, `fs-expires` or `fs-issued` is present but not a number that fits 64 bits.
    NotANumber {
        /// The attribute name.
        attribute: &'static str,
    },
    /// `fs-expires` or `fs-issued` is a number, but no instant a calendar year 0 to 9999 can show (or its milliseconds overflow).
    ExpiresOutOfRange,
    /// A schema 2 catalog has no `fs-issued` (schema 1 may omit it).
    MissingIssued,
    /// A schema 2 catalog has no `fs-expires` (schema 1 may omit it).
    MissingExpires,
    /// A schema 2 catalog whose `fs-expires` is not after its `fs-issued`.
    ExpiryNotAfterIssue,
    /// `fs-schema` is neither `1` nor `2`.
    UnknownSchema {
        /// The value as written, cut to 32 bytes.
        written: String,
    },
    /// More components than the limit.
    TooManyComponents {
        /// Components in the file.
        count: usize,
        /// The limit.
        limit: usize,
    },
    /// The reader could not read a component (for example: no `<id>`).
    ComponentUnreadable {
        /// Where.
        place: Place,
    },
    /// The id is not a plain package name.
    BadId {
        /// Where.
        place: Place,
    },
    /// A second component with the id of an earlier one.
    DoubledId {
        /// The second one.
        place: Place,
        /// Position of the first one.
        first: usize,
    },
    /// A required field is missing or empty (`<name>`, `<summary>`).
    MissingField {
        /// Where.
        place: Place,
    },
    /// A language tag that is not one.
    BadLanguage {
        /// Where.
        place: Place,
    },
    /// A text longer than the limit.
    TextTooLong {
        /// Where.
        place: Place,
        /// The limit in bytes.
        limit: usize,
    },
    /// More releases, artifacts or custom values than the limit.
    TooMany {
        /// Where.
        place: Place,
        /// How many.
        count: usize,
        /// The limit.
        limit: usize,
    },
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.component, &self.id) {
            (None, _) => write!(f, "root, {:?}", self.field),
            (Some(at), None) => write!(f, "component {at}, {:?}", self.field),
            (Some(at), Some(id)) => write!(f, "component {at} ({id}), {:?}", self.field),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooBig { bytes, limit } => {
                write!(f, "{bytes} bytes, more than the limit {limit}")
            }
            Self::NotUtf8 { valid_up_to } => write!(f, "not UTF-8 after byte {valid_up_to}"),
            Self::NotXml { message } => write!(f, "not a catalog document: {message}"),
            Self::NoSerial => f.write_str("the root has no fs-serial"),
            Self::NotANumber { attribute } => write!(f, "{attribute} is not a number"),
            Self::ExpiresOutOfRange => f.write_str("fs-expires is out of the range of an instant"),
            Self::MissingIssued => f.write_str("a schema 2 catalog needs fs-issued"),
            Self::MissingExpires => f.write_str("a schema 2 catalog needs fs-expires"),
            Self::ExpiryNotAfterIssue => f.write_str("fs-expires is not after fs-issued"),
            Self::UnknownSchema { written } => write!(f, "unknown fs-schema {written:?}"),
            Self::TooManyComponents { count, limit } => {
                write!(f, "{count} components, more than the limit {limit}")
            }
            Self::ComponentUnreadable { place } => write!(f, "{place}: unreadable"),
            Self::BadId { place } => write!(f, "{place}: not a plain package name"),
            Self::DoubledId { place, first } => write!(f, "{place}: the id of component {first}"),
            Self::MissingField { place } => write!(f, "{place}: missing"),
            Self::BadLanguage { place } => write!(f, "{place}: not a language tag"),
            Self::TextTooLong { place, limit } => write!(f, "{place}: longer than {limit} bytes"),
            Self::TooMany {
                place,
                count,
                limit,
            } => {
                write!(f, "{place}: {count}, more than the limit {limit}")
            }
        }
    }
}

impl std::error::Error for ParseError {}
