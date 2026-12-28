//! Pattern: Value Object – one `<component>` of the catalog as a software offer. The required fields (id, name, summary)
//! refuse the whole catalog when missing; values below them are left out with a reason and the offer stays.

use fs_format_appstream::Component;

use crate::backend::Backends;
use crate::backend_read::{Found, read as read_backends};
use crate::declared::{SoftwareDeclared, declared};
use crate::error::{Field, ParseError};
use crate::ids::PackageId;
use crate::left_out::{LeftOut, LeftOutReason};
use crate::offer_parts::{Icon, OfferKind, custom, kind, properties};
use crate::release::{OfferRelease, release};
use crate::replaced::{Replaced, replaced};
use crate::requires::{Requires, requires};
use crate::scope::Scope;
use crate::screenshot::{OfferScreenshot, screenshots};
use crate::texts::{Texts, texts};

/// One offer of the catalog. A component without a release is an offer too (announced, nothing to install).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SoftwareOffer {
    /// `<id>`.
    pub id: PackageId,
    /// `fs:kind`.
    pub kind: OfferKind,
    /// `<name>` in every language (at least one non-blank).
    pub title: Texts,
    /// `<summary>` in every language (at least one non-blank).
    pub summary: Texts,
    /// `<description>`, made plain.
    pub description: Texts,
    /// `<project_license>`.
    pub license: Option<String>,
    /// `<url type="homepage">`.
    pub homepage: Option<String>,
    /// The first remote icon with a hash.
    pub icon: Option<Icon>,
    /// `<provides><mediatype>`, in file order.
    pub media_types: Vec<String>,
    /// `<requires><id>`.
    pub requires: Requires,
    /// The releases with a usable version, in file order.
    pub releases: Vec<OfferRelease>,
    /// Every `<custom>` value (`fs:format`, `fs:provides`, `fs:maker` ...), the first of a repeated key, in file order.
    pub custom: Vec<(String, String)>,
    /// `fs:fields.` and `fs:uses.`.
    pub declared: SoftwareDeclared,
    /// The schema 3 backend values; `None` when the file has none (always `None` below schema 3).
    pub backends: Option<Backends>,
    /// `<screenshots>`, in file order; the first one is the default.
    pub screenshots: Vec<OfferScreenshot>,
    /// The packages this one takes over from (`<replaces>`), in file order.
    pub replaces: Vec<Replaced>,
}

impl SoftwareOffer {
    /// The first custom value of `key`.
    #[must_use]
    pub fn custom_value(&self, key: &str) -> Option<&str> {
        self.custom
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// The offer of the component at position `index`: its id (always, for the check of doubled ids) and the offer itself, or
/// `None` when the whole package was left out (with its reason in `left_out`).
pub(crate) fn offer(
    scope: &mut Scope<'_>,
    component: &Component,
    left_out: &mut Vec<LeftOut>,
) -> Result<(PackageId, Option<SoftwareOffer>), ParseError> {
    let Some(id) = PackageId::parse(&component.id) else {
        return Err(ParseError::BadId {
            place: scope.place(Field::Id),
        });
    };
    scope.id = Some(id.as_str().to_owned());
    let scope = &*scope;
    let title = texts(scope, Field::Title, &component.name, false)?;
    let summary = texts(scope, Field::Summary, &component.summary, false)?;
    for (field, text) in [(Field::Title, &title), (Field::Summary, &summary)] {
        if text.is_blank() {
            return Err(ParseError::MissingField {
                place: scope.place(field),
            });
        }
    }
    let description = texts(scope, Field::Description, &component.description, true)?;
    scope.count(
        Field::Release,
        component.releases.len(),
        scope.limits.max_releases(),
    )?;
    let mut releases = Vec::new();
    for written in &component.releases {
        releases.extend(release(scope, &component.custom, written, left_out)?);
    }
    let custom = custom(scope, component, left_out)?;
    let (license, homepage, icon, media_types) = properties(scope, component, left_out)?;
    let requires = requires(component, &id);
    if requires == Requires::NotCarried {
        left_out.push(LeftOut {
            place: scope.place(Field::Requires),
            reason: LeftOutReason::RequirementRefused,
        });
    }
    let declared = declared(&component.custom).unwrap_or_else(|| {
        left_out.push(LeftOut {
            place: scope.place(Field::Declared),
            reason: LeftOutReason::DeclaredRefused,
        });
        SoftwareDeclared::default()
    });
    let backends = match read_backends(scope, &component.custom)? {
        Found::Absent => None,
        Found::Backends(found) => Some(found),
        Found::LeftOut(reason) => {
            left_out.push(LeftOut {
                place: scope.place(Field::Backends),
                reason,
            });
            return Ok((id, None));
        }
    };
    if let Err(reason) = crate::artifact_format::read(&kind(component), &component.custom) {
        left_out.push(LeftOut {
            place: scope.place(Field::ArtifactFormat),
            reason,
        });
        return Ok((id, None));
    }
    let screenshots = screenshots(scope, component, left_out)?;
    let replaces = replaced(scope, component, &id, left_out)?;
    let found = SoftwareOffer {
        kind: kind(component),
        id: id.clone(),
        title,
        summary,
        description,
        license,
        homepage,
        icon,
        media_types,
        requires,
        releases,
        custom,
        declared,
        backends,
        screenshots,
        replaces,
    };
    Ok((id, Some(found)))
}
