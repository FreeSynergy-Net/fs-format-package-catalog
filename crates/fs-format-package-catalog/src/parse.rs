//! Pattern: Parser – bytes in, one typed [`Catalog`] out, or one [`ParseError`] for the whole file. Pure: no clock, no
//! file, no network, no signature; the `AppStream` reader for foreign data reads the XML, this module adds the catalog.

use std::collections::BTreeMap;

use fs_format_appstream::{LimitedMetainfo, Metainfo, ReadLimits};

use crate::error::{Field, ParseError, Place};
use crate::head::{CatalogHead, head};
use crate::left_out::{LeftOut, LeftOutReason};
use crate::limits::CatalogLimits;
use crate::offer::{SoftwareOffer, offer};
use crate::scope::Scope;
use crate::sha256::Sha256;

/// One read catalog: its root, its offers in file order, and every value left out with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Catalog {
    /// Serial, expiry, schema, origin (only read, never judged).
    pub head: CatalogHead,
    /// The SHA-256 of the exact bytes handed to [`parse`], computed here. INFORMATION and self-check only, never a trust
    /// input: the digest a trust decision uses comes from the verify side (the code that checked the signature over these
    /// bytes). The crate only COMPUTES it; comparing it with a vouch or signature is the caller's.
    pub digest: Sha256,
    /// The offers in file order; ids are unique.
    pub offers: Vec<SoftwareOffer>,
    /// Values left out while their offer stayed.
    pub left_out: Vec<LeftOut>,
}

/// Reads `bytes` as a package catalog within `limits`.
///
/// # Errors
/// A [`ParseError`] for the whole file: too big, not UTF-8, not a catalog document, a bad root attribute, too many
/// components, a component without id or with a bad or doubled id, a missing title or summary, a bad language tag, or
/// a text or list over its bound.
pub fn parse(bytes: &[u8], limits: &CatalogLimits) -> Result<Catalog, ParseError> {
    let too_big = ParseError::TooBig {
        bytes: bytes.len(),
        limit: limits.max_bytes(),
    };
    if bytes.len() > limits.max_bytes() {
        return Err(too_big);
    }
    let reader_limits = ReadLimits::untrusted()
        .with_max_bytes(limits.max_bytes())
        .map_err(|_| too_big)?;
    let xml = std::str::from_utf8(bytes).map_err(|e| ParseError::NotUtf8 {
        valid_up_to: e.valid_up_to(),
    })?;
    let collection = LimitedMetainfo::new(reader_limits)
        .read_collection(xml)
        .map_err(|e| ParseError::NotXml { message: e.message })?;
    let head = head(&collection, limits.max_text_bytes())?;
    let count = collection.components.len() + collection.errors.len();
    if count > limits.max_components() {
        return Err(ParseError::TooManyComponents {
            count,
            limit: limits.max_components(),
        });
    }
    if let Some(error) = collection.errors.iter().min_by_key(|e| e.index) {
        let place = Place {
            component: Some(error.index),
            id: None,
            field: Field::Component,
        };
        return Err(ParseError::ComponentUnreadable { place });
    }
    let mut left_out = Vec::new();
    let mut offers = Vec::with_capacity(collection.components.len());
    let mut first: BTreeMap<String, usize> = BTreeMap::new();
    let mut words = std::collections::BTreeSet::new();
    for (index, component) in collection.components.iter().enumerate() {
        let mut scope = Scope {
            component: index,
            id: None,
            limits,
            schema: head.schema,
        };
        let (id, found) = offer(&mut scope, component, &mut left_out)?;
        if let Some(&earlier) = first.get(id.as_str()) {
            return Err(ParseError::DoubledId {
                place: scope.place(Field::Id),
                first: earlier,
            });
        }
        first.insert(id.as_str().to_owned(), index);
        if let Some(word) = found.as_ref().and_then(SoftwareOffer::artifact_format) {
            if !words.insert(word) {
                left_out.push(LeftOut {
                    place: scope.place(Field::ArtifactFormat),
                    reason: LeftOutReason::FormatWordHeldTwice,
                });
                continue;
            }
        }
        offers.extend(found);
    }
    Ok(Catalog {
        head,
        digest: Sha256::of(bytes),
        offers,
        left_out,
    })
}
