//! Pattern: Value Object – `<requires><id>` of an offer: the other packages it needs, with an optional version bound.
//! This is NOT `fs:requires` (a capability list, kept among the custom values).
//!
//! A requirement that cannot be carried (no plain id, an unknown comparison, an empty or too long version, the offer
//! itself) is never dropped alone: whoever installs would not know of it. The offer then says `Requires::NotCarried`
//! and its consumer offers no file of it. The other items of `<requires>` (`memory`, `modalias` ...) are not read.

use fs_format_appstream::{Compare as Written, Component, RelationItem, RelationKind};

use crate::build_error::BuildError;
use crate::ids::{PackageId, bounded_version};

/// The comparison of a version bound (absent in the file = `Ge`, as the standard says).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compare {
    /// `eq`.
    Eq,
    /// `ne`.
    Ne,
    /// `lt`.
    Lt,
    /// `gt`.
    Gt,
    /// `le`.
    Le,
    /// `ge`.
    Ge,
}

/// One needed package.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Requirement {
    /// The package needed.
    pub id: PackageId,
    /// The version bound; `None` = any version.
    pub version: Option<(Compare, String)>,
}

impl Requirement {
    /// A needed package with an optional version bound. The version is held as the reader holds it: trimmed, not empty, at
    /// most [`MAX_ID_BYTES`](crate::MAX_ID_BYTES) bytes. That an offer does not require itself is held by
    /// [`SoftwareOffer::with_requires`](crate::SoftwareOffer::with_requires).
    ///
    /// # Errors
    /// [`BuildError::BadVersion`] for a version the reader would not carry; [`BuildError::NotTrimmed`] for one with white
    /// space around it.
    pub fn new(id: PackageId, version: Option<(Compare, String)>) -> Result<Self, BuildError> {
        if let Some((_, text)) = &version {
            match bounded_version(text) {
                None => return Err(BuildError::BadVersion),
                Some(trimmed) if trimmed != text => return Err(BuildError::NotTrimmed),
                Some(_) => {}
            }
        }
        Ok(Self { id, version })
    }
}

/// What `<requires>` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Requires {
    /// Every `<id>` item, in file order (empty: nothing needed).
    Listed(Vec<Requirement>),
    /// At least one item could not be carried: no file of this offer may be offered.
    NotCarried,
}

fn compare(written: Option<&Written>) -> Option<Compare> {
    Some(match written.unwrap_or(&Written::Ge) {
        Written::Eq => Compare::Eq,
        Written::Ne => Compare::Ne,
        Written::Lt => Compare::Lt,
        Written::Gt => Compare::Gt,
        Written::Le => Compare::Le,
        Written::Ge => Compare::Ge,
        _ => return None,
    })
}

fn entry(item: &RelationItem, own: &PackageId) -> Option<Requirement> {
    let id = PackageId::parse(&item.value).filter(|id| id != own)?;
    let Some(version) = &item.version else {
        return item
            .compare
            .is_none()
            .then_some(Requirement { id, version: None });
    };
    let version = bounded_version(version)?;
    let bound = compare(item.compare.as_ref())?;
    Some(Requirement {
        id,
        version: Some((bound, version.to_owned())),
    })
}

pub(crate) fn requires(component: &Component, own: &PackageId) -> Requires {
    let entries: Option<Vec<Requirement>> = component
        .relations
        .iter()
        .filter(|r| r.kind == RelationKind::Requires)
        .flat_map(|r| &r.items)
        .filter(|i| i.item == "id")
        .map(|i| entry(i, own))
        .collect();
    entries.map_or(Requires::NotCarried, Requires::Listed)
}
