//! Pattern: Builder – a [`Catalog`] from its head and offers. The catalog is checked by the two functions that stand beside
//! each other: it is written, and the written bytes are read again; only a value that reads back as itself is returned, with
//! the digest of those bytes. So a value built here is one [`write()`] writes and [`parse`] reads back unchanged, by the same
//! rules, with nothing copied.

use std::collections::BTreeSet;

use crate::build_error::BuildError;
use crate::head::{CatalogHead, origin_too_long};
use crate::limits::CatalogLimits;
use crate::offer::SoftwareOffer;
use crate::parse::{Catalog, parse};
use crate::sha256::Sha256;
use crate::write::write;

impl Catalog {
    /// A catalog from its head and its offers, within `limits` (the bounds of [`parse`] and [`write()`]). The offers are in
    /// file order, their ids are unique, and the value is one the writer writes and the reader reads back as the same head
    /// and the same offers with nothing left out. [`Catalog::digest`] is the SHA-256 of the bytes the writer gives for it.
    ///
    /// # Errors
    /// A [`BuildError`]: the origin over the text bound, too many offers, a doubled id, a value the writer refuses
    /// ([`BuildError::Unwritable`]: for example `arch` in schema 1, backends below schema 3, a text over its bound, or an
    /// offer that replaces packages), or a written catalog that does not read back as the built value.
    pub fn build(
        head: CatalogHead,
        offers: Vec<SoftwareOffer>,
        limits: &CatalogLimits,
    ) -> Result<Self, BuildError> {
        if origin_too_long(head.origin.as_deref(), limits.max_text_bytes()) {
            return Err(BuildError::TextTooLong {
                limit: limits.max_text_bytes(),
            });
        }
        if offers.len() > limits.max_components() {
            return Err(BuildError::TooMany {
                limit: limits.max_components(),
            });
        }
        let ids: BTreeSet<&str> = offers.iter().map(|offer| offer.id.as_str()).collect();
        if ids.len() != offers.len() {
            return Err(BuildError::DoubledId);
        }
        let draft = Self {
            head,
            digest: Sha256::of(&[]),
            offers,
            left_out: Vec::new(),
        };
        let bytes = write(&draft, limits).map_err(BuildError::Unwritable)?;
        let read = parse(&bytes, limits).map_err(BuildError::NotReadBack)?;
        if read.head != draft.head || read.offers != draft.offers || !read.left_out.is_empty() {
            return Err(BuildError::ReadsBackDifferent);
        }
        Ok(read)
    }
}
