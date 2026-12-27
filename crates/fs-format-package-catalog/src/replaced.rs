//! Pattern: Value Object – what an offer takes over from: the packages it replaces (a renamed program, ADR 0080), each a row of
//! the old id, the version below which the old package is replaced, and optionally what kind of package the old one was.
//!
//! In the file a row is `<replaces><id fs-below="2.0" fs-kind="app">old-id</id></replaces>`; `fs-kind` is absent when the
//! old kind is not stated. The `AppStream` reader and writer carry the element typed (`Component::replaces`) and hold its values as
//! written; the bounds, the version rule and the kind rule are this crate's.

use fs_format_appstream::Component;

use crate::build_error::BuildError;
use crate::error::{Field, ParseError};
use crate::ids::{PackageId, bounded_version};
use crate::left_out::{LeftOut, LeftOutReason};
use crate::scope::Scope;

/// The most replaced packages of one offer.
pub const MAX_REPLACED: usize = 32;

/// What the old package was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplacedKind {
    /// `app`.
    App,
    /// `module`.
    Module,
    /// `data`.
    Data,
}

impl ReplacedKind {
    /// The word as the file writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Module => "module",
            Self::Data => "data",
        }
    }

    /// The kind of exactly this word (case counts), `None` for any other text.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::App, Self::Module, Self::Data]
            .into_iter()
            .find(|kind| kind.word() == word)
    }
}

/// One replaced package. A row is only a claim of the offer: the installer honours it only for an offer of the same
/// publisher (same signed origin) as the replaced package, never on the claim alone and never for a foreign repository.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Replaced {
    /// The id of the old package.
    pub id: PackageId,
    /// The version below which the old package is replaced, as written (trimmed, not empty, at most 128 bytes).
    pub below: String,
    /// What the old package was; `None` when not stated.
    pub kind: Option<ReplacedKind>,
}

impl Replaced {
    /// A row. The version is held as the reader holds it. That the row does not name the offer itself, and that no id is
    /// there twice, is held by [`SoftwareOffer::with_replaces`](crate::SoftwareOffer::with_replaces).
    ///
    /// # Errors
    /// [`BuildError::BadVersion`] or [`BuildError::NotTrimmed`].
    pub fn new(id: PackageId, below: &str, kind: Option<ReplacedKind>) -> Result<Self, BuildError> {
        match bounded_version(below) {
            None => Err(BuildError::BadVersion),
            Some(trimmed) if trimmed != below => Err(BuildError::NotTrimmed),
            Some(_) => Ok(Self {
                id,
                below: below.to_owned(),
                kind,
            }),
        }
    }
}

fn row(item: &fs_format_appstream::Replaced) -> Option<Replaced> {
    let kind = match item.kind.as_deref() {
        None => None,
        Some(word) => Some(ReplacedKind::from_word(word)?),
    };
    let id = PackageId::parse(&item.id)?;
    Replaced::new(id, item.below.as_deref()?.trim(), kind).ok()
}

/// The typed row for the `AppStream` writer: the id, `fs-below` and, when stated, `fs-kind`.
pub(crate) fn written(row: &Replaced) -> fs_format_appstream::Replaced {
    let mut out = fs_format_appstream::Replaced::new(row.id.as_str());
    out.below = Some(row.below.clone());
    out.kind = row.kind.map(|kind| kind.word().to_owned());
    out
}

/// The rows of `<replaces>` of `component`, in file order. A row that is no row, names the offer itself or repeats an
/// id is left out with its reason; more than [`MAX_REPLACED`] items refuse the file.
pub(crate) fn replaced(
    scope: &Scope<'_>,
    component: &Component,
    own: &PackageId,
    left_out: &mut Vec<LeftOut>,
) -> Result<Vec<Replaced>, ParseError> {
    let items = &component.replaces;
    scope.count(Field::Replaces, items.len(), MAX_REPLACED)?;
    let mut out: Vec<Replaced> = Vec::new();
    for item in items {
        let reason = match row(item) {
            None => LeftOutReason::ReplacedRowNotUsable,
            Some(found) if found.id == *own => LeftOutReason::ReplacedSelf,
            Some(found) if out.iter().any(|earlier| earlier.id == found.id) => {
                LeftOutReason::ReplacedRepeated
            }
            Some(found) => {
                out.push(found);
                continue;
            }
        };
        left_out.push(LeftOut {
            place: scope.place(Field::Replaces),
            reason,
        });
    }
    Ok(out)
}
