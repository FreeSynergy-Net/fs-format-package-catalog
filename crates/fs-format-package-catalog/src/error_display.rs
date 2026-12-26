//! Pattern: Value Object – the one-line text of each [`ParseError`](crate::ParseError), for logs and tests; the closed enum, not this text, is the interface.

use std::fmt;

use crate::error::ParseError;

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
            Self::MissingIssued => f.write_str("a schema 2 or 3 catalog needs fs-issued"),
            Self::MissingExpires => f.write_str("a schema 2 or 3 catalog needs fs-expires"),
            Self::ExpiryNotAfterIssue => f.write_str("fs-expires is not after fs-issued"),
            Self::Schema3InOlderFile { place } => {
                write!(f, "{place}: a schema 3 value in a schema 1 or 2 file")
            }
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
