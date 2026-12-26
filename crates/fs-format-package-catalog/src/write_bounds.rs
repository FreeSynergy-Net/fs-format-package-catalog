//! Pattern: Guard – the writer keeps the limits of the reader: what the reader would refuse for its size is not written. The
//! texts are measured as the reader measures them (a description as the markup that is written, a name as it is).

use crate::error::{Field, Place};
use crate::head::origin_too_long;
use crate::limits::CatalogLimits;
use crate::offer::SoftwareOffer;
use crate::parse::Catalog;
use crate::replaced::MAX_REPLACED;
use crate::screenshot::MAX_SCREENSHOTS;
use crate::texts::Texts;
use crate::write::WriteError;
use crate::write_offer::paragraph;

struct Over<'a> {
    index: usize,
    offer: &'a SoftwareOffer,
    limits: &'a CatalogLimits,
}

impl Over<'_> {
    fn error(&self, field: Field, limit: usize) -> WriteError {
        WriteError::OverBound {
            place: Place::offer(self.index, self.offer.id.as_str(), field),
            limit,
        }
    }

    fn count(&self, field: Field, count: usize, limit: usize) -> Result<(), WriteError> {
        (count <= limit)
            .then_some(())
            .ok_or_else(|| self.error(field, limit))
    }

    fn text(&self, field: Field, text: &str) -> Result<(), WriteError> {
        let limit = self.limits.max_text_bytes();
        (text.len() <= limit)
            .then_some(())
            .ok_or_else(|| self.error(field, limit))
    }

    fn texts(&self, field: Field, texts: &Texts, markup: bool) -> Result<(), WriteError> {
        for (_, text) in texts.entries() {
            if markup {
                self.text(field, &paragraph(text))?;
            } else {
                self.text(field, text)?;
            }
        }
        Ok(())
    }
}

fn offer(index: usize, offer: &SoftwareOffer, limits: &CatalogLimits) -> Result<(), WriteError> {
    let over = Over {
        index,
        offer,
        limits,
    };
    over.texts(Field::Title, &offer.title, false)?;
    over.texts(Field::Summary, &offer.summary, false)?;
    over.texts(Field::Description, &offer.description, true)?;
    over.count(Field::Release, offer.releases.len(), limits.max_releases())?;
    over.count(
        Field::Custom,
        offer.custom.len(),
        limits.max_custom_values(),
    )?;
    over.count(
        Field::MediaType,
        offer.media_types.len(),
        limits.max_custom_values(),
    )?;
    over.count(Field::Screenshot, offer.screenshots.len(), MAX_SCREENSHOTS)?;
    over.count(Field::Replaces, offer.replaces.len(), MAX_REPLACED)?;
    for shot in &offer.screenshots {
        for text in [&shot.url, &shot.license, &shot.source] {
            over.text(Field::Screenshot, text)?;
        }
        over.texts(Field::Screenshot, &shot.captions, false)?;
    }
    for (key, value) in &offer.custom {
        over.text(Field::Custom, key)?;
        over.text(Field::Custom, value)?;
    }
    for text in offer
        .media_types
        .iter()
        .chain(&offer.license)
        .chain(&offer.homepage)
    {
        over.text(Field::Property, text)?;
    }
    if let Some(icon) = &offer.icon {
        over.text(Field::Property, &icon.url)?;
    }
    for release in &offer.releases {
        over.texts(Field::ReleaseNotes, &release.notes, true)?;
        over.count(
            Field::Artifact,
            release.artifacts.len(),
            limits.max_artifacts(),
        )?;
        for artifact in &release.artifacts {
            let words = artifact.platform.iter().chain(&artifact.arch);
            for text in artifact
                .locations
                .iter()
                .chain(words)
                .chain(artifact.signature.iter())
            {
                over.text(Field::Artifact, text)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn check_bounds(catalog: &Catalog, limits: &CatalogLimits) -> Result<(), WriteError> {
    if catalog.offers.len() > limits.max_components() {
        return Err(WriteError::OverBound {
            place: Place::root(),
            limit: limits.max_components(),
        });
    }
    if origin_too_long(catalog.head.origin.as_deref(), limits.max_text_bytes()) {
        return Err(WriteError::OverBound {
            place: Place::root(),
            limit: limits.max_text_bytes(),
        });
    }
    for (index, found) in catalog.offers.iter().enumerate() {
        offer(index, found, limits)?;
    }
    Ok(())
}
