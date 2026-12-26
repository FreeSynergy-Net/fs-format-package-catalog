//! Pattern: Value Object – one `<screenshot>` of an offer as the catalog carries it: the picture address, the hash of the
//! file, its licence and source, and the captions. The first screenshot of an offer is the default one. The hash is only
//! READ; whoever shows the picture checks it.

use fs_format_appstream::Component;

use crate::build_error::BuildError;
use crate::error::{Field, ParseError};
use crate::left_out::{LeftOut, LeftOutReason};
use crate::scope::Scope;
use crate::sha256::Sha256;
use crate::texts::{Texts, texts};

/// The most screenshots of one offer.
pub const MAX_SCREENSHOTS: usize = 32;

/// One screenshot.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OfferScreenshot {
    /// The address of the picture (`<image type="source">`).
    pub url: String,
    /// `fs-sha256` of the picture file: 64 lower-case hex digits.
    pub sha256: Sha256,
    /// `fs-license`: the licence of the picture.
    pub license: String,
    /// `fs-source`: where the picture comes from.
    pub source: String,
    /// `<caption>` in every language.
    pub captions: Texts,
}

impl OfferScreenshot {
    /// A screenshot. Address, licence and source are held as the reader holds them: not blank and without white space around
    /// them.
    ///
    /// # Errors
    /// [`BuildError::BlankText`] or [`BuildError::NotTrimmed`].
    pub fn new(
        url: &str,
        sha256: Sha256,
        license: &str,
        source: &str,
        captions: Texts,
    ) -> Result<Self, BuildError> {
        for text in [url, license, source] {
            if text.trim().is_empty() {
                return Err(BuildError::BlankText);
            }
            if text.trim() != text {
                return Err(BuildError::NotTrimmed);
            }
        }
        Ok(Self {
            url: url.to_owned(),
            sha256,
            license: license.to_owned(),
            source: source.to_owned(),
            captions,
        })
    }
}

/// The screenshots of `component` in file order; one without a usable source image (a hash, a licence, a source) is left out
/// with its reason. More than [`MAX_SCREENSHOTS`] refuse the file.
pub(crate) fn screenshots(
    scope: &Scope<'_>,
    component: &Component,
    left_out: &mut Vec<LeftOut>,
) -> Result<Vec<OfferScreenshot>, ParseError> {
    scope.count(
        Field::Screenshot,
        component.screenshots.len(),
        MAX_SCREENSHOTS,
    )?;
    let mut out = Vec::new();
    for written in &component.screenshots {
        let image = written
            .images
            .iter()
            .find(|image| image.kind.as_deref() == Some("source"));
        let parts = image.and_then(|image| {
            let sha256 = Sha256::from_hex(image.fs_sha256.as_deref()?).ok()?;
            let license = image.fs_license.as_deref()?.trim();
            let source = image.fs_source.as_deref()?.trim();
            Some((image.value.trim(), sha256, license, source))
        });
        let Some((url, sha256, license, source)) = parts else {
            left_out.push(LeftOut {
                place: scope.place(Field::Screenshot),
                reason: LeftOutReason::ScreenshotNotUsable,
            });
            continue;
        };
        for text in [url, license, source] {
            scope.text(Field::Screenshot, text)?;
        }
        let captions = texts(scope, Field::Screenshot, &written.caption, false)?;
        match OfferScreenshot::new(url, sha256, license, source, captions) {
            Ok(found) => out.push(found),
            Err(_) => left_out.push(LeftOut {
                place: scope.place(Field::Screenshot),
                reason: LeftOutReason::ScreenshotNotUsable,
            }),
        }
    }
    Ok(out)
}
