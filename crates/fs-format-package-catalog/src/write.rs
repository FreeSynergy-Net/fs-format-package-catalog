//! Pattern: Builder – a [`Catalog`] back to bytes: the writer that stands beside [`parse`](crate::parse). It builds the typed
//! view of `fs-format-appstream` and lets its byte-stable writer (fixed order, one escaping rule, no `unsafe`) do the XML, so
//! the same value always gives the same bytes and what is written reads back as the same value (rows: write, then parse).
//!
//! Bounded like the reader: the same [`CatalogLimits`] apply to the counts and texts, and the output is at most
//! `max_bytes`. The writer holds the value as the source of truth; [`Catalog::digest`] and [`Catalog::left_out`] are not
//! written (the digest of the written bytes is what the next read computes; left-out values are gone).
//!
//! Normalisations (what the written text has that the read text may not, and the other way): the XML declaration and layout
//! of the pilot writer (two blanks per level); `version="1.0"` on the root; root attributes in the order version, origin,
//! `fs-serial`, `fs-expires`, `fs-schema`, `fs-issued`, `fs-schema` only for 2 and 3; descriptions as one `<p>` per language;
//! the component `type` derived from `fs:kind`; artifacts as `type="binary"`; a release of type snapshot as development; an
//! artifact `fs-format` and `fs-signature` only where they differ from what the offer's `fs:format` and `fs:signature` give;
//! the comparison of a version bound always written; screenshots as one `<screenshot>` each with one source image, the first
//! one the default; whatever the value does not hold (other `AppStream` parts) is not written.

use fs_format_appstream::{Collection, write_collection};

use crate::error::{Field, Place};
use crate::head::{CatalogHead, Schema};
use crate::limits::CatalogLimits;
use crate::parse::Catalog;
use crate::write_bounds::check_bounds;
use crate::write_chars::check_characters;
use crate::write_offer::component;

/// Why a catalog cannot be written.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteError {
    /// The output would be larger than [`CatalogLimits::max_bytes`].
    TooBig {
        /// Size of the output.
        bytes: usize,
        /// The limit.
        limit: usize,
    },
    /// `expires` or `issued` is not a whole number of seconds from 1970 on (the file holds Unix seconds).
    NotWholeSeconds,
    /// A part of the value is not writable; the place names the offer (by position and id) and the part.
    Refused {
        /// Where.
        place: Place,
        /// Why.
        reason: WriteRefusal,
    },
    /// A count or a text is over its bound (the reader would refuse the written file).
    OverBound {
        /// Where.
        place: Place,
        /// The limit that is passed.
        limit: usize,
    },
    /// The `AppStream` writer refused (its message).
    Appstream {
        /// The message of that writer.
        message: String,
    },
}

/// Why one part of a value is not writable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteRefusal {
    /// `kind` does not agree with the custom value `fs:kind` that the reader takes it from.
    KindDisagrees,
    /// The kind is not a plain word.
    UnreadableKind,
    /// `Requires::NotCarried`: there is nothing to write.
    RequirementsNotCarried,
    /// The title or the summary is blank (the reader refuses such a catalog).
    BlankTitleOrSummary,
    /// The value holds something the schema of the catalog does not have (`arch` in schema 1, backends below schema 3).
    NotInThisSchema,
    /// An artifact with only one of `arch` and `platform` in schema 2 or 3.
    ArchPlatformUnpaired,
    /// A backend value that does not read back (an empty list, a word that is no plain word, a part that is missing).
    BackendsNotWritable,
    /// The offer replaces packages: the writer has no element for them yet, so the value is refused rather than written
    /// without them.
    ReplacesNotWritten,
    /// A text holds a character that XML 1.0 cannot carry in any form (a control character below U+0020 other than tab, line
    /// feed and carriage return, or U+FFFE, U+FFFF): the writer never writes invalid XML.
    CharacterNotInXml,
}

fn seconds(at: Option<fs_core_time::Utc>) -> Result<Option<u64>, WriteError> {
    at.map(|utc| {
        let millis = u64::try_from(utc.millis()).map_err(|_| WriteError::NotWholeSeconds)?;
        (millis % 1000 == 0)
            .then_some(millis / 1000)
            .ok_or(WriteError::NotWholeSeconds)
    })
    .transpose()
}

fn root(head: &CatalogHead) -> Result<Collection, WriteError> {
    let mut out = Collection::new();
    out.version = Some("1.0".to_owned());
    out.origin.clone_from(&head.origin);
    out.fs_serial = Some(head.serial.get());
    out.fs_expires = seconds(head.expires)?;
    match head.schema {
        Schema::One => {}
        Schema::Two => out.other_attributes.push(("fs-schema".into(), "2".into())),
        Schema::Three => out.other_attributes.push(("fs-schema".into(), "3".into())),
    }
    if let Some(issued) = seconds(head.issued)? {
        out.other_attributes
            .push(("fs-issued".into(), issued.to_string()));
    }
    Ok(out)
}

/// Writes `catalog` as UTF-8 bytes within `limits`: pure, deterministic, bounded.
///
/// # Errors
/// A [`WriteError`]: the value holds something that cannot be written or would not read back, a count or text is over the
/// bound, or the output is larger than `limits.max_bytes()`.
pub fn write(catalog: &Catalog, limits: &CatalogLimits) -> Result<Vec<u8>, WriteError> {
    check_characters(catalog)?;
    check_bounds(catalog, limits)?;
    let mut collection = root(&catalog.head)?;
    for (index, offer) in catalog.offers.iter().enumerate() {
        collection
            .components
            .push(component(catalog.head.schema, index, offer, limits)?);
    }
    let text = write_collection(&collection).map_err(|error| WriteError::Appstream {
        message: error.to_string(),
    })?;
    if text.len() > limits.max_bytes() {
        return Err(WriteError::TooBig {
            bytes: text.len(),
            limit: limits.max_bytes(),
        });
    }
    Ok(text.into_bytes())
}

impl Place {
    pub(crate) fn offer(index: usize, id: &str, field: Field) -> Self {
        Self {
            component: Some(index),
            id: Some(id.to_owned()),
            field,
        }
    }
}
