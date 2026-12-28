//! Pattern: Value Object – the word of an artifact format (`rpm`, `deb`, `tar.gz`) that a FORMAT offer is the home of, and the artifact words
//! that no given home covers.
//!
//! The word is the custom value `fs:artifact-format` of an offer of kind `format`, never parsed from the id. There is NO list of words
//! here: the format offers of a signed snapshot are the list. This crate gives only the PURE parts (the homes a catalog value holds and the
//! artifact words no given home covers); WHICH catalog's homes count (our own signed origin only, after the signature check) is the decision
//! of the consumer that holds the verified snapshot, never of this crate. An artifact word with no home is unknown.

use fs_format_appstream::Custom;

use crate::ids::{PackageId, is_word};
use crate::left_out::LeftOutReason;
use crate::offer::SoftwareOffer;
use crate::offer_parts::OfferKind;
use crate::parse::Catalog;

/// The custom key that names the artifact word a format offer is the home of.
pub const ARTIFACT_FORMAT_KEY: &str = "fs:artifact-format";

/// A plain artifact format word: ASCII letters, digits, `-`, `_`, `.`, a letter first, at most 64 bytes (the rule of the arch and platform words).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArtifactFormatWord(String);

impl ArtifactFormatWord {
    /// The word `text` as written (no trimming, case counts), or `None` when it is no plain word.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        is_word(text).then(|| Self(text.to_owned()))
    }

    /// The word.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ArtifactFormatWord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The word of an offer of this kind with these custom values: a format offer has exactly one usable word, any other kind has none.
pub(crate) fn read(
    kind: &OfferKind,
    custom: &Custom,
) -> Result<Option<ArtifactFormatWord>, LeftOutReason> {
    let written = custom.first(ARTIFACT_FORMAT_KEY);
    match (kind, written) {
        (OfferKind::Format, Some(text)) => ArtifactFormatWord::parse(text)
            .map(Some)
            .ok_or(LeftOutReason::FormatOfferWithoutWord),
        (OfferKind::Format, None) => Err(LeftOutReason::FormatOfferWithoutWord),
        (_, Some(_)) => Err(LeftOutReason::WordOnNonFormatOffer),
        (_, None) => Ok(None),
    }
}

impl SoftwareOffer {
    /// The artifact word this offer is the home of: only an offer of kind `format` has one (`fs:artifact-format`).
    #[must_use]
    pub fn artifact_format(&self) -> Option<ArtifactFormatWord> {
        if self.kind != OfferKind::Format {
            return None;
        }
        self.custom_value(ARTIFACT_FORMAT_KEY)
            .and_then(ArtifactFormatWord::parse)
    }
}

/// An artifact whose format word no given home covers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnknownArtifactFormat {
    /// The offer the artifact belongs to.
    pub offer: PackageId,
    /// The position of its release in the offer.
    pub release: usize,
    /// The position of the artifact in the release.
    pub artifact: usize,
    /// The word it carries (the resolved one: `fs-format`, else the offer's `fs:format`, else `tar.gz`).
    pub word: String,
}

impl Catalog {
    /// The artifact words the format offers of THIS catalog value are the home of, in file order (one home per word: a second holder was left
    /// out when the catalog was read). Whether these offers may count is the caller's decision: it passes them on only from a snapshot whose
    /// signature it verified and whose origin it trusts as the home of format words.
    #[must_use]
    pub fn artifact_format_homes(&self) -> Vec<ArtifactFormatWord> {
        self.offers
            .iter()
            .filter_map(SoftwareOffer::artifact_format)
            .collect()
    }

    /// Every artifact of this catalog whose resolved format word (`fs-format` on the artifact, else `fs:format` of the offer, else `tar.gz`) is
    /// none of `homes`, in file order. With no homes every artifact is unknown; a word is never passed through.
    #[must_use]
    pub fn unknown_artifact_formats(
        &self,
        homes: &[ArtifactFormatWord],
    ) -> Vec<UnknownArtifactFormat> {
        let mut unknown = Vec::new();
        for offer in &self.offers {
            for (release, found) in offer.releases.iter().enumerate() {
                for (artifact, one) in found.artifacts.iter().enumerate() {
                    if !homes.iter().any(|word| word.as_str() == one.format) {
                        unknown.push(UnknownArtifactFormat {
                            offer: offer.id.clone(),
                            release,
                            artifact,
                            word: one.format.clone(),
                        });
                    }
                }
            }
        }
        unknown
    }
}
