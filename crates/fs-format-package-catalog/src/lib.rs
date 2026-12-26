//! Pattern: Parser / Value Objects – the package catalog format of FreeSynergy (an `AppStream` collection with our
//! extensions) read from bytes into typed values: the root (`fs-serial`, `fs-expires`, `fs-schema`), the offers with their
//! releases, artifacts, requirements, custom values and declared parts.
//!
//! The XML is read by `fs-format-appstream` (its bounded reader for foreign data); this crate adds only what is
//! particular to the catalog. It is PURE: [`parse`] takes bytes and [`CatalogLimits`] and returns a [`Catalog`] or one
//! [`ParseError`]; it reads no clock, no file and no network.
//!
//! # What is NOT done here
//! No signature check, no digest against a vouch, no trust decision: hand only bytes that the trust objects accepted, or
//! use the result only for display. `fs-serial` and `fs-expires` are READ and returned; comparing the serial with the
//! last accepted one and the expiry with the clock is the caller's. Which release is newest, which artifact fits a
//! machine, and whether an offer is installable are the consumer's questions.
#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod artifact;
mod declared;
mod error;
mod head;
mod ids;
mod left_out;
mod limits;
mod offer;
mod offer_parts;
mod parse;
mod release;
mod requires;
mod scope;
mod texts;

pub use artifact::OfferArtifact;
pub use declared::{DeclaredField, DeclaredKind, DeclaredUse, SoftwareDeclared};
pub use error::{Field, ParseError, Place};
pub use head::{CatalogHead, Schema};
pub use ids::{MAX_ID_BYTES, MAX_LANGUAGE_BYTES, MAX_WORD_BYTES, PackageId};
pub use left_out::{LeftOut, LeftOutReason};
pub use limits::CatalogLimits;
pub use offer::SoftwareOffer;
pub use offer_parts::{Icon, OfferKind};
pub use parse::{Catalog, parse};
pub use release::OfferRelease;
pub use requires::{Compare, Requirement, Requires};
pub use texts::Texts;
