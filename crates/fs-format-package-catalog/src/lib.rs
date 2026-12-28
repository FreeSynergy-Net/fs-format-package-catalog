//! Pattern: Parser / Value Objects – the package catalog format of FreeSynergy (an `AppStream` collection with our
//! extensions) read from bytes into typed values: the root (`fs-serial`, `fs-expires`, `fs-schema`), the offers with their
//! releases, artifacts, requirements, custom values and declared parts.
//!
//! The XML is read by `fs-format-appstream` (its bounded reader for foreign data); this crate adds only what is
//! particular to the catalog. It is PURE: [`parse`] takes bytes and [`CatalogLimits`] and returns a [`Catalog`] or one
//! [`ParseError`]; it reads no clock, no file and no network. [`write()`] is its mirror: a [`Catalog`] back to bytes, the
//! same value reads back.
//!
//! # Schemas
//! 1: no `fs-schema`. 2: `fs-issued` and `fs-expires` required; an artifact names `arch` and `platform` as two plain
//! words (both or neither; the consumer validates them against its OS data, a foreign triple is mapped there). 3: schema 2
//! plus the backend values of an offer (`fs:backends` and its parts); in a schema 1 or 2 file they refuse the whole
//! catalog, and the readers of the earlier crate versions refuse `fs-schema="3"` (fail closed). The derived answers
//! ([`needs_native`], [`platform_ready`], [`choose_backend`]) are computed from the declared values and a
//! [`PlatformProfile`] (data), never stored in a file.
//!
//! # Building a value
//! Every value type has a public builder, so a generator needs no file to start from: [`Texts::new`],
//! [`Icon::new`], [`Requirement::new`], [`OfferArtifact::new`], [`OfferRelease::new`], [`BackendEntry::new`],
//! [`Backends::new`], [`OfferScreenshot::new`], [`Replaced::new`], [`SoftwareOffer::new`] with its `with_` functions,
//! [`CatalogHead::new`] and [`Catalog::build`]. Each refuses what the reader refuses or leaves out, by the same functions
//! (a [`BuildError`], never an echo of the input); what the parts cannot know (the schema, the limits) is held by
//! [`Catalog::build`], which writes the value and reads it back and returns it only when it reads back as itself.
//!
//! # What is NOT done here
//! No signature check, no digest against a vouch, no trust decision: hand only bytes that the trust objects accepted, or
//! use the result only for display. `fs-serial` ([`Serial`]) and `fs-expires` (a `fs_core_time::Utc`, from Unix seconds)
//! are READ and returned; comparing the serial with the last accepted one and the expiry with the clock is the caller's.
//! The crate COMPUTES the SHA-256 of the exact input bytes ([`Catalog::digest`]) as information and self-check, never as
//! a trust input (the digest of a trust decision comes from the verify side); comparing it with a vouch is the caller's.
//! A schema 2 or 3 file must carry `fs-issued` and `fs-expires` (expiry after issue); a schema 1 file may omit both and then
//! has no protection against a frozen, replayed catalog ([`CatalogHead::freshness`]). Which release is the one to install is
//! answered by [`chosen_release`] (used by [`choose_backend`] and [`platform_ready`]); matching `platform` along the OS tree and
//! the other questions of installability are the consumer's.
#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod artifact;
mod artifact_format;
mod backend;
mod backend_read;
mod build_error;
mod catalog_build;
mod components;
mod declared;
mod error;
mod error_display;
mod head;
mod ids;
mod left_out;
mod limits;
mod offer;
mod offer_build;
mod offer_parts;
mod parse;
mod platform_words;
mod profile;
mod ready;
mod release;
mod replaced;
mod requires;
mod sandbox;
mod scope;
mod screenshot;
mod serial;
mod sha256;
mod texts;
mod write;
mod write_backends;
mod write_bounds;
mod write_chars;
mod write_offer;
mod write_release;

pub use artifact::OfferArtifact;
pub use artifact_format::{
    ARTIFACT_FORMAT_KEY, ArtifactFormatWord, UnknownArtifactFormat, VerifiedOrigin,
};
pub use backend::{
    Backend, BackendEntry, Backends, ContractVersion, MAX_PLATFORM_NAMES, RemotePart, WasmPart,
};
pub use build_error::BuildError;
pub use components::{
    ChainBound, Chosen, ComponentEntry, ComponentId, ComponentRegistry, ComponentVersion,
    MAX_COMPONENT_ID_BYTES, MAX_COMPONENTS, MAX_FALLBACK_CHAIN, MAX_REGISTRY_BYTES, MAX_RENDERERS,
    MAX_REQUIRES, MAX_WALK_NODES, NotAvailable, NotAvailableReason, RegistryError, RegistryFinding,
    Renderer, check_registry, fallback_chain,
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
pub use ready::{NotReady, choose_backend, chosen_release, needs_native, platform_ready};
pub use release::OfferRelease;
pub use replaced::{MAX_REPLACED, Replaced, ReplacedKind};
pub use requires::{Compare, Requirement, Requires};
pub use sandbox::Sandbox;
pub use screenshot::{MAX_SCREENSHOTS, OfferScreenshot};
pub use serial::Serial;
pub use sha256::{NotSha256Hex, Sha256};
pub use texts::Texts;
pub use write::{WriteError, WriteRefusal, write};
