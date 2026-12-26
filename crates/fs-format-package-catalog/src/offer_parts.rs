//! Pattern: Value Object – the parts of an offer beside the texts and releases: kind, custom values, licence, homepage,
//! hashed icon and media types, each bounded.

use std::collections::BTreeSet;

use fs_format_appstream::Component;

use crate::backend_read::{is_derived_key, is_schema3_key};
use crate::build_error::BuildError;
use crate::error::{Field, ParseError};
use crate::ids::is_word;
use crate::left_out::{LeftOut, LeftOutReason};
use crate::scope::Scope;
use crate::sha256::Sha256;

/// `fs:kind` of an offer (absent = `Program`, as the catalog format says).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfferKind {
    /// `program`.
    Program,
    /// `frontend`.
    Frontend,
    /// `component`.
    Component,
    /// `theme`.
    Theme,
    /// `server`.
    Server,
    /// `icon-theme`.
    IconTheme,
    /// `format`.
    Format,
    /// A kind this version does not know (a plain word): old readers leave such an offer out, they never fail.
    Other(String),
    /// A value that is not a plain word.
    Unreadable,
}

impl OfferKind {
    /// The kind of a written word, as the reader takes it from `fs:kind`: a known word, another plain word as `Other`, any
    /// other text as `Unreadable` (which no builder or writer accepts).
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        match word {
            "program" => Self::Program,
            "frontend" => Self::Frontend,
            "component" => Self::Component,
            "theme" => Self::Theme,
            "server" => Self::Server,
            "icon-theme" => Self::IconTheme,
            "format" => Self::Format,
            other if is_word(other) => Self::Other(other.to_owned()),
            _ => Self::Unreadable,
        }
    }
}

impl OfferKind {
    /// The word of `fs:kind`; `None` for `Unreadable`.
    #[must_use]
    pub fn word(&self) -> Option<&str> {
        Some(match self {
            Self::Program => "program",
            Self::Frontend => "frontend",
            Self::Component => "component",
            Self::Theme => "theme",
            Self::Server => "server",
            Self::IconTheme => "icon-theme",
            Self::Format => "format",
            Self::Other(word) => word,
            Self::Unreadable => return None,
        })
    }
}

/// A remote icon with its `fs-sha256` (one without a hash, or with a hash that is not exactly 64 lower-case hex digits, is never used,
/// so it is not read; a bad hash is named in the left-out list).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Icon {
    /// The address.
    pub url: String,
    /// The `fs-sha256`: 64 lower-case hex digits. An icon whose hash is not that is not read (it is never used).
    pub sha256: Sha256,
}

impl Icon {
    /// An icon at `url` with the hash of its file. The address is held as the reader holds it: without white space around it.
    ///
    /// # Errors
    /// [`BuildError::NotTrimmed`] for an address with white space around it.
    pub fn new(url: &str, sha256: Sha256) -> Result<Self, BuildError> {
        if url.trim() != url {
            return Err(BuildError::NotTrimmed);
        }
        Ok(Self {
            url: url.to_owned(),
            sha256,
        })
    }
}

/// A custom key that the reader does not carry as an ordinary value (`requires/id`, a schema 3 key, a derived flag).
pub(crate) fn is_reserved_key(key: &str) -> bool {
    key == "requires/id" || is_schema3_key(key) || is_derived_key(key)
}

/// Every custom value by its key, the FIRST of a repeated key (each further one is named), bounded in count and length.
pub(crate) fn custom(
    scope: &Scope<'_>,
    component: &Component,
    left_out: &mut Vec<LeftOut>,
) -> Result<Vec<(String, String)>, ParseError> {
    let values = &component.custom.values;
    scope.count(
        Field::Custom,
        values.len(),
        scope.limits.max_custom_values(),
    )?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (key, value) in values {
        scope.text(Field::Custom, key)?;
        scope.text(Field::Custom, value)?;
        let leave = |reason| LeftOut {
            place: scope.place(Field::Custom),
            reason,
        };
        if is_schema3_key(key) {
            // Typed in `SoftwareOffer::backends` (a file below schema 3 never gets here: it is refused before).
            continue;
        }
        if key == "requires/id" {
            left_out.push(leave(LeftOutReason::ReservedKey));
        } else if seen.insert(key.as_str()) {
            out.push((key.clone(), value.clone()));
        } else {
            left_out.push(leave(LeftOutReason::RepeatedCustomKey));
        }
    }
    Ok(out)
}

pub(crate) fn kind(component: &Component) -> OfferKind {
    component
        .custom
        .first("fs:kind")
        .map_or(OfferKind::Program, |word| OfferKind::from_word(word.trim()))
}

/// Licence, homepage, hashed icon and media types.
pub(crate) type Properties = (Option<String>, Option<String>, Option<Icon>, Vec<String>);

pub(crate) fn properties(
    scope: &Scope<'_>,
    component: &Component,
    left_out: &mut Vec<LeftOut>,
) -> Result<Properties, ParseError> {
    let checked = |text: Option<&str>| -> Result<Option<String>, ParseError> {
        let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
            return Ok(None);
        };
        scope.text(Field::Property, text)?;
        Ok(Some(text.to_owned()))
    };
    let license = checked(component.project_license.as_deref())?;
    let homepage = component.urls.iter().find(|u| u.kind == "homepage");
    let homepage = checked(homepage.map(|u| u.value.as_str()))?;
    // One rule for every hash: exactly 64 lower-case hex digits, no trimming. A remote icon without the attribute is
    // simply no hashed icon; one with a bad value is named in the left-out list.
    let mut hashed = None;
    for found in component.icons.iter().filter(|i| i.kind == "remote") {
        let Some(text) = found.fs_sha256.as_deref() else {
            continue;
        };
        if let Ok(sha256) = Sha256::from_hex(text) {
            hashed = Some((found, sha256));
            break;
        }
        left_out.push(LeftOut {
            place: scope.place(Field::Property),
            reason: LeftOutReason::IconBadSha256,
        });
    }
    let icon = match hashed {
        None => None,
        Some((found, sha256)) => Some(Icon {
            url: checked(Some(&found.value))?.unwrap_or_default(),
            sha256,
        }),
    };
    scope.count(
        Field::MediaType,
        component.media_types.len(),
        scope.limits.max_custom_values(),
    )?;
    for media_type in &component.media_types {
        scope.text(Field::MediaType, media_type)?;
    }
    Ok((license, homepage, icon, component.media_types.clone()))
}
