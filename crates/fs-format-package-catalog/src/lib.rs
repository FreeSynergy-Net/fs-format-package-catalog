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
//! use the result only for display. `fs-serial` ([`Serial`]) and `fs-expires` (a `fs_core_time::Utc`, from Unix seconds)
//! are READ and returned; comparing the serial with the last accepted one and the expiry with the clock is the caller's.
//! The crate COMPUTES the SHA-256 of the exact input bytes ([`Catalog::digest`]) as information and self-check, never as
//! a trust input (the digest of a trust decision comes from the verify side); comparing it with a vouch is the caller's.
//! A schema 2 file must carry `fs-issued` and `fs-expires` (expiry after issue); a schema 1 file may omit both and then
//! has no protection against a frozen, replayed catalog ([`CatalogHead::freshness`]). Which release is newest, which artifact fits a
//! machine, and whether an offer is installable are the consumer's questions.
#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod artifact;
mod backend;
mod backend_read;
mod declared;
mod error;
mod error_display;
mod head;
mod ids;
mod left_out;
mod limits;
mod offer;
mod offer_parts;
mod parse;
mod platform_words;
mod profile;
mod ready;
mod release;
mod requires;
mod scope;
mod serial;
mod sha256;
mod texts;
mod write;
mod write_backends;
mod write_bounds;
mod write_offer;
mod write_release;

pub use artifact::OfferArtifact;
pub use backend::{
    Backend, BackendEntry, Backends, ContractVersion, MAX_PLATFORM_NAMES, RemotePart, WasmPart,
};
pub use declared::{DeclaredField, DeclaredKind, DeclaredUse, SoftwareDeclared};
pub use error::{Field, ParseError, Place};
pub use head::{CatalogHead, Schema};
pub use ids::{MAX_ID_BYTES, MAX_LANGUAGE_BYTES, MAX_WORD_BYTES, PackageId};
pub use left_out::{LeftOut, LeftOutReason};
pub use limits::CatalogLimits;
pub use offer::SoftwareOffer;
pub use offer_parts::{Icon, OfferKind};
pub use parse::{Catalog, parse};
pub use profile::{MAX_PROFILE_BYTES, PlatformProfile, ProfileError, PublisherClass};
pub use ready::{NotReady, choose_backend, needs_native, platform_ready};
pub use release::OfferRelease;
pub use requires::{Compare, Requirement, Requires};
pub use serial::Serial;
pub use sha256::{NotSha256Hex, Sha256};
pub use texts::Texts;
pub use write::{WriteError, WriteRefusal, write};
