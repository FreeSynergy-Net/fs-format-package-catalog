//! Pattern: Value Object – the root of the catalog: serial, expiry, schema number, origin. They are only READ: whether
//! the serial is newer than the last accepted one, or the expiry is past, is decided by whoever holds the floor and the
//! clock, never here.

use fs_format_appstream::Collection;

use crate::error::{ParseError, Place};

/// The schema number of the file (`fs-schema` on `<components>`; absent = 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Schema {
    /// Format 1 (no `fs-schema`, or `fs-schema="1"`).
    One,
    /// Format 2.
    Two,
}

/// What the root element says.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CatalogHead {
    /// `fs-serial`: counts up with every published catalog (required).
    pub serial: u64,
    /// `fs-expires`: a Unix time after which the catalog is stale; `None` when not written.
    pub expires: Option<u64>,
    /// `fs-schema`.
    pub schema: Schema,
    /// `origin`, when written.
    pub origin: Option<String>,
}

const SERIAL: &str = "fs-serial";
const EXPIRES: &str = "fs-expires";
const SCHEMA: &str = "fs-schema";

/// A value as written, cut on a character boundary to at most `max` bytes.
fn cut(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

pub(crate) fn head(
    collection: &Collection,
    max_text_bytes: usize,
) -> Result<CatalogHead, ParseError> {
    let other = |name: &str| {
        collection
            .other_attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };
    // The reader keeps a number it cannot parse among the other attributes: that is never "absent".
    for attribute in [SERIAL, EXPIRES] {
        if other(attribute).is_some() {
            return Err(ParseError::NotANumber { attribute });
        }
    }
    let serial = collection.fs_serial.ok_or(ParseError::NoSerial)?;
    let schema = match other(SCHEMA) {
        None | Some("1") => Schema::One,
        Some("2") => Schema::Two,
        Some(written) => {
            return Err(ParseError::UnknownSchema {
                written: cut(written, 32),
            });
        }
    };
    if let Some(origin) = &collection.origin
        && origin.len() > max_text_bytes
    {
        return Err(ParseError::TextTooLong {
            place: Place::root(),
            limit: max_text_bytes,
        });
    }
    Ok(CatalogHead {
        serial,
        expires: collection.fs_expires,
        schema,
        origin: collection.origin.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::cut;

    #[test]
    fn cut_keeps_whole_characters() {
        assert_eq!(cut("abc", 2), "ab");
        assert_eq!(cut("aä", 2), "a");
        assert_eq!(cut("", 5), "");
    }
}
