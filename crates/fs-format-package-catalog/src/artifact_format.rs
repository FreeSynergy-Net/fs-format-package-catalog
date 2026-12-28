//! Pattern: Value Object – the word of an artifact format (`rpm`, `deb`, `tar.gz`) that a FORMAT offer is the home of, and the check of the
//! words artifacts carry against the format offers of the SAME catalog value.
//!
//! The word is the custom value `fs:artifact-format` of an offer of kind `format`, never parsed from the id. There is NO list of words
//! here: the format offers of the signed snapshot are the list, and only offers of the origin the consumer trusts count. An artifact word
//! with no such offer is unknown, never passed through.

use fs_format_appstream::Custom;

use crate::ids::{PackageId, is_word};
use crate::left_out::LeftOutReason;
use crate::offer::SoftwareOffer;
use crate::offer_parts::OfferKind;
use crate::parse::Catalog;
use crate::sha256::Sha256;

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

/// An artifact whose format word no trusted format offer is the home of.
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

/// The proof that the bytes of a catalog were verified and signed by the origin `origin`: built ONLY by the code that checked the signature
/// (the verify side of the consumer), from the digest of exactly the bytes it checked. It binds the trust to one snapshot: a proof for
/// other bytes, or for another origin, makes no format offer count. The catalog's own `origin` attribute is text it writes about itself and is
/// never trusted here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedOrigin {
    digest: Sha256,
    origin: String,
}

impl VerifiedOrigin {
    /// The proof for the verified bytes with `digest`, signed by the key of `origin`. Called by the verify path only.
    #[must_use]
    pub fn new(digest: Sha256, origin: impl Into<String>) -> Self {
        Self {
            digest,
            origin: origin.into(),
        }
    }

    /// The origin the key stands for.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.origin
    }
}

impl Catalog {
    /// Every artifact whose format word is not the `artifact_format` of an offer of kind `format` in THIS catalog value, in file order.
    /// The format offers count only when `proof` was made for exactly the bytes of this catalog (same digest) AND its origin equals
    /// `own_origin` (the origin whose format offers are the home of the words; compared exactly, never empty). Otherwise nothing counts and
    /// every artifact is unknown. The `origin` attribute written in the catalog is not read here. Nothing is fetched: the same snapshot is
    /// both the list and the subject.
    #[must_use]
    pub fn unknown_artifact_formats(
        &self,
        proof: &VerifiedOrigin,
        own_origin: &str,
    ) -> Vec<UnknownArtifactFormat> {
        let counts =
            !own_origin.is_empty() && proof.origin == own_origin && proof.digest == self.digest;
        let homes: Vec<ArtifactFormatWord> = if counts {
            self.offers
                .iter()
                .filter_map(SoftwareOffer::artifact_format)
                .collect()
        } else {
            Vec::new()
        };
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
