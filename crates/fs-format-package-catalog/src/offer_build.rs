//! Pattern: Builder – a [`SoftwareOffer`] from its parts, each part held to the rule the reader holds it to. Required parts
//! come with [`SoftwareOffer::new`], the others with the `with_` functions, each of which refuses what the reader would
//! refuse or leave out. The fields are public to read; a value changed by hand after the build is held by
//! [`write`](crate::write) and [`Catalog::build`](crate::Catalog::build), which check it again.

use std::collections::BTreeSet;

use fs_format_appstream::Custom;

use crate::backend::Backends;
use crate::build_error::BuildError;
use crate::declared::SoftwareDeclared;
use crate::declared::declared;
use crate::ids::PackageId;
use crate::offer::SoftwareOffer;
use crate::offer_parts::{Icon, OfferKind, is_reserved_key};
use crate::release::OfferRelease;
use crate::replaced::{MAX_REPLACED, Replaced};
use crate::requires::{Requirement, Requires};
use crate::screenshot::{MAX_SCREENSHOTS, OfferScreenshot};
use crate::texts::Texts;

const KIND_KEY: &str = "fs:kind";

/// A text of the offer as the reader keeps it: not blank, no white space around it.
fn trimmed(text: &str) -> Result<String, BuildError> {
    if text.trim().is_empty() {
        return Err(BuildError::BlankText);
    }
    if text.trim() != text {
        return Err(BuildError::NotTrimmed);
    }
    Ok(text.to_owned())
}

impl SoftwareOffer {
    /// An offer with its id, name and summary (each with at least one text that has content); kind `program`, nothing else.
    ///
    /// # Errors
    /// [`BuildError::BlankText`] for a name or summary without content.
    pub fn new(id: PackageId, title: Texts, summary: Texts) -> Result<Self, BuildError> {
        if title.is_blank() || summary.is_blank() {
            return Err(BuildError::BlankText);
        }
        Ok(Self {
            id,
            kind: OfferKind::Program,
            title,
            summary,
            description: Texts::default(),
            license: None,
            homepage: None,
            icon: None,
            media_types: Vec::new(),
            requires: Requires::Listed(Vec::new()),
            releases: Vec::new(),
            custom: Vec::new(),
            declared: SoftwareDeclared::default(),
            backends: None,
            screenshots: Vec::new(),
            replaces: Vec::new(),
        })
    }

    /// With the kind. The reader takes the kind from the custom value `fs:kind`: it is put there (first), or changed there when
    /// it is. `program` stays implicit when there is no such value.
    ///
    /// # Errors
    /// [`BuildError::UnreadableKind`] for a kind that is no plain word.
    pub fn with_kind(mut self, kind: OfferKind) -> Result<Self, BuildError> {
        let Some(word) = kind.word().map(str::to_owned) else {
            return Err(BuildError::UnreadableKind);
        };
        match self.custom.iter_mut().find(|(key, _)| key == KIND_KEY) {
            Some((_, value)) => value.clone_from(&word),
            None if kind != OfferKind::Program => {
                self.custom.insert(0, (KIND_KEY.to_owned(), word));
            }
            None => {}
        }
        self.kind = kind;
        Ok(self)
    }

    /// With the description (plain texts).
    ///
    /// # Errors
    /// [`BuildError::NotPlainText`].
    pub fn with_description(mut self, description: Texts) -> Result<Self, BuildError> {
        if !description.is_plain() {
            return Err(BuildError::NotPlainText);
        }
        self.description = description;
        Ok(self)
    }

    /// With the licence and the homepage (each not blank, without white space around it).
    ///
    /// # Errors
    /// [`BuildError::BlankText`] or [`BuildError::NotTrimmed`].
    pub fn with_links(
        mut self,
        license: Option<&str>,
        homepage: Option<&str>,
    ) -> Result<Self, BuildError> {
        self.license = license.map(trimmed).transpose()?;
        self.homepage = homepage.map(trimmed).transpose()?;
        Ok(self)
    }

    /// With the hashed icon.
    #[must_use]
    pub fn with_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// With the media types it provides, in order.
    ///
    /// # Errors
    /// [`BuildError::BlankText`] or [`BuildError::NotTrimmed`] for a media type the reader would not keep as written.
    pub fn with_media_types(mut self, media_types: Vec<String>) -> Result<Self, BuildError> {
        for media_type in &media_types {
            trimmed(media_type)?;
        }
        self.media_types = media_types;
        Ok(self)
    }

    /// With the packages it requires (`<requires><id>`); never the offer itself.
    ///
    /// # Errors
    /// [`BuildError::SelfRequirement`].
    pub fn with_requires(mut self, requirements: Vec<Requirement>) -> Result<Self, BuildError> {
        if requirements.iter().any(|r| r.id == self.id) {
            return Err(BuildError::SelfRequirement);
        }
        self.requires = Requires::Listed(requirements);
        Ok(self)
    }

    /// With the releases, in file order.
    #[must_use]
    pub fn with_releases(mut self, releases: Vec<OfferRelease>) -> Self {
        self.releases = releases;
        self
    }

    /// With the screenshots, the first one the default; at most [`MAX_SCREENSHOTS`].
    ///
    /// # Errors
    /// [`BuildError::TooMany`].
    pub fn with_screenshots(
        mut self,
        screenshots: Vec<OfferScreenshot>,
    ) -> Result<Self, BuildError> {
        if screenshots.len() > MAX_SCREENSHOTS {
            return Err(BuildError::TooMany {
                limit: MAX_SCREENSHOTS,
            });
        }
        self.screenshots = screenshots;
        Ok(self)
    }

    /// With the packages it replaces; at most [`MAX_REPLACED`], each id once, never the offer itself.
    ///
    /// # Errors
    /// [`BuildError::TooMany`], [`BuildError::SelfReplaced`] or [`BuildError::DoubledReplaced`].
    pub fn with_replaces(mut self, replaces: Vec<Replaced>) -> Result<Self, BuildError> {
        if replaces.len() > MAX_REPLACED {
            return Err(BuildError::TooMany {
                limit: MAX_REPLACED,
            });
        }
        if replaces.iter().any(|row| row.id == self.id) {
            return Err(BuildError::SelfReplaced);
        }
        let distinct: BTreeSet<&PackageId> = replaces.iter().map(|row| &row.id).collect();
        if distinct.len() != replaces.len() {
            return Err(BuildError::DoubledReplaced);
        }
        self.replaces = replaces;
        Ok(self)
    }

    /// With the schema 3 backend values (a catalog below schema 3 refuses them when it is written).
    #[must_use]
    pub fn with_backends(mut self, backends: Backends) -> Self {
        self.backends = Some(backends);
        self
    }

    /// With the custom values in order (`fs:format`, `fs:maker`, `fs:fields.<kind>` ...). A key is not repeated and is not one the
    /// reader types elsewhere (`requires/id`, a schema 3 key, a derived flag); `fs:fields.` and `fs:uses.` must parse (the
    /// declared part of the offer is read from them, as the reader does); an `fs:kind` among them names the kind of the offer.
    ///
    /// # Errors
    /// [`BuildError::ReservedKey`], [`BuildError::RepeatedKey`], [`BuildError::DeclaredRefused`] or
    /// [`BuildError::KindDisagrees`].
    pub fn with_custom(mut self, mut custom: Vec<(String, String)>) -> Result<Self, BuildError> {
        let mut seen = BTreeSet::new();
        for (key, _) in &custom {
            if is_reserved_key(key) {
                return Err(BuildError::ReservedKey);
            }
            if !seen.insert(key.as_str()) {
                return Err(BuildError::RepeatedKey);
            }
        }
        let mut values = Custom::new();
        values.values.clone_from(&custom);
        let found = declared(&values).ok_or(BuildError::DeclaredRefused)?;
        match custom.iter().find(|(key, _)| key == KIND_KEY) {
            Some((_, word)) if OfferKind::from_word(word.trim()) != self.kind => {
                return Err(BuildError::KindDisagrees);
            }
            None => {
                if let Some(word) = self.kind.word().filter(|_| self.kind != OfferKind::Program) {
                    custom.insert(0, (KIND_KEY.to_owned(), word.to_owned()));
                }
            }
            Some(_) => {}
        }
        self.custom = custom;
        self.declared = found;
        Ok(self)
    }
}
