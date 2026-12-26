//! Pattern: Value Object – the root of the catalog: serial, expiry, schema number, origin. They are only READ: whether
//! the serial is newer than the last accepted one, or the expiry is past, is decided by whoever holds the floor and the
//! clock, never here.

use fs_core_time::Utc;
use fs_format_appstream::Collection;

use crate::build_error::BuildError;
use crate::error::{ParseError, Place};
use crate::serial::Serial;

/// The schema number of the file (`fs-schema` on `<components>`; absent = 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Schema {
    /// Format 1 (no `fs-schema`, or `fs-schema="1"`).
    One,
    /// Format 2: `fs-issued` and `fs-expires` required; an artifact names `arch` and `platform` as two words.
    Two,
    /// Format 3: everything of format 2, plus the optional backend values of an offer (`fs:backends` and its parts). Readers
    /// of the earlier crate versions refuse `fs-schema="3"` (`UnknownSchema`): fail closed.
    Three,
}

/// What the root element says.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CatalogHead {
    /// `fs-serial`: counts up with every published catalog (required).
    pub serial: Serial,
    /// `fs-expires`: the instant after which the catalog is stale; `None` when not written. The file holds Unix seconds;
    /// the value is the same instant in milliseconds, within the years 0 to 9999.
    pub expires: Option<Utc>,
    /// `fs-issued`: the instant the catalog was issued (Unix seconds in the file, same conversion and refusals as
    /// `fs-expires`); `None` when not written. Schema 2 and 3 always has `Some` here and in `expires`, and the expiry is after
    /// the issue; schema 1 may omit both and then has NO protection against a frozen (replayed, never expiring) catalog.
    pub issued: Option<Utc>,
    /// `fs-schema`.
    pub schema: Schema,
    /// `origin`, when written.
    pub origin: Option<String>,
}

impl CatalogHead {
    /// A head from its parts, held to what the reader holds a root to: `issued` and `expires` are whole seconds the file can
    /// hold, a schema 2 or 3 head has both and the expiry is after the issue.
    ///
    /// # Errors
    /// [`BuildError::BadInstant`], [`BuildError::MissingFreshness`] or [`BuildError::ExpiryNotAfterIssue`]. The origin is
    /// bounded by [`Catalog::build`](crate::Catalog::build) and [`write`](crate::write), against their limits.
    pub fn new(
        serial: Serial,
        schema: Schema,
        issued: Option<Utc>,
        expires: Option<Utc>,
        origin: Option<String>,
    ) -> Result<Self, BuildError> {
        if issued
            .into_iter()
            .chain(expires)
            .any(|at| whole_seconds(at).is_none())
        {
            return Err(BuildError::BadInstant);
        }
        match freshness_fault(schema, issued, expires) {
            None => {}
            Some(ParseError::ExpiryNotAfterIssue) => return Err(BuildError::ExpiryNotAfterIssue),
            Some(_) => return Err(BuildError::MissingFreshness),
        }
        Ok(Self {
            serial,
            expires,
            issued,
            schema,
            origin,
        })
    }

    /// `(issued, expires)` when both are written: always `Some` for schema 2 and 3 (the parse refuses a schema 2 file without
    /// them, or with an expiry not after the issue; the same for schema 3), `None` for a schema 1 file that lacks one of them. Only READ: the
    /// caller compares it with its clock.
    #[must_use]
    pub fn freshness(&self) -> Option<(Utc, Utc)> {
        self.issued.zip(self.expires)
    }
}

const SERIAL: &str = "fs-serial";
const EXPIRES: &str = "fs-expires";
const ISSUED: &str = "fs-issued";
const SCHEMA: &str = "fs-schema";

/// A value as written, cut on a character boundary to at most `max` bytes.
fn cut(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

/// Unix seconds as an instant: checked multiplication, then only what has a canonical text counts.
fn instant(seconds: u64) -> Result<Utc, ParseError> {
    seconds
        .checked_mul(1000)
        .and_then(|millis| i64::try_from(millis).ok())
        .map(Utc::from_millis)
        .filter(|utc| utc.to_rfc3339().is_some())
        .ok_or(ParseError::ExpiresOutOfRange)
}

/// What a schema 2 or 3 head lacks: both instants, the expiry after the issue. The one rule of the reader and of
/// [`CatalogHead::new`]; schema 1 has none.
fn freshness_fault(
    schema: Schema,
    issued: Option<Utc>,
    expires: Option<Utc>,
) -> Option<ParseError> {
    if schema < Schema::Two {
        return None;
    }
    let (Some(issued), Some(expires)) = (issued, expires) else {
        return Some(if issued.is_none() {
            ParseError::MissingIssued
        } else {
            ParseError::MissingExpires
        });
    };
    (expires <= issued).then_some(ParseError::ExpiryNotAfterIssue)
}

/// The origin is a text like any other: at most `max` bytes.
pub(crate) fn origin_too_long(origin: Option<&str>, max: usize) -> bool {
    origin.is_some_and(|origin| origin.len() > max)
}

/// The Unix seconds of an instant that the file can hold: not before 1970, a whole second, and one that has a canonical
/// text (the inverse of the conversion of the reader). `None` for any other instant.
pub(crate) fn whole_seconds(at: Utc) -> Option<u64> {
    let millis = u64::try_from(at.millis()).ok()?;
    let seconds = millis / 1000;
    (millis % 1000 == 0 && instant(seconds).is_ok()).then_some(seconds)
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
        Some("3") => Schema::Three,
        Some(written) => {
            return Err(ParseError::UnknownSchema {
                written: cut(written, 32),
            });
        }
    };
    let expires = collection.fs_expires.map(instant).transpose()?;
    let issued = other(ISSUED)
        .map(|written| {
            // Digits only: `u64::from_str` would also take a leading `+`.
            Some(written)
                .filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|w| w.parse::<u64>().ok())
                .ok_or(ParseError::NotANumber { attribute: ISSUED })
                .and_then(instant)
        })
        .transpose()?;
    if let Some(fault) = freshness_fault(schema, issued, expires) {
        return Err(fault);
    }
    if origin_too_long(collection.origin.as_deref(), max_text_bytes) {
        return Err(ParseError::TextTooLong {
            place: Place::root(),
            limit: max_text_bytes,
        });
    }
    Ok(CatalogHead {
        serial: Serial::new(serial),
        expires,
        issued,
        schema,
        origin: collection.origin.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::{cut, instant};

    #[test]
    fn cut_keeps_whole_characters() {
        assert_eq!(cut("abc", 2), "ab");
        assert_eq!(cut("aä", 2), "a");
        assert_eq!(cut("", 5), "");
    }

    #[test]
    fn seconds_become_exact_milliseconds_inside_the_canonical_range() {
        assert_eq!(instant(0).map(|u| u.millis()), Ok(0));
        assert_eq!(instant(1).map(|u| u.millis()), Ok(1000));
        // 9999-12-31T23:59:59Z is the last second with a canonical text; one more is out.
        assert_eq!(
            instant(253_402_300_799).map(|u| u.millis()),
            Ok(253_402_300_799_000)
        );
        assert!(instant(253_402_300_800).is_err());
        assert!(instant(u64::MAX / 1000).is_err());
        assert!(instant(u64::MAX / 1000 + 1).is_err());
        assert!(instant(u64::MAX).is_err());
    }
}
