//! Pattern: Builder – a release and its artifacts as the elements of `fs-format-appstream`. An artifact's `fs-format` and
//! `fs-signature` are written only where the reader would not give the same value from the offer's `fs:format` and
//! `fs:signature`.

use fs_format_appstream::{Artifact, Checksum, Release, Size};

use crate::artifact::OfferArtifact;
use crate::error::Field;
use crate::head::Schema;
use crate::limits::CatalogLimits;
use crate::offer::SoftwareOffer;
use crate::release::OfferRelease;
use crate::write::{WriteError, WriteRefusal};
use crate::write_offer::{markup_of, refuse};

const DEFAULT_FORMAT: &str = "tar.gz";

fn size(kind: &str, bytes: u64) -> Size {
    Size::from_text(kind, &bytes.to_string())
}

/// One artifact; `schema` decides whether `arch` may be written.
fn artifact(
    schema: Schema,
    index: usize,
    offer: &SoftwareOffer,
    found: &OfferArtifact,
) -> Result<Artifact, WriteError> {
    let bad = |reason| refuse(index, offer, Field::Artifact, reason);
    let mut out = Artifact::new();
    out.kind = Some("binary".to_owned());
    out.platform.clone_from(&found.platform);
    match (schema, &found.arch) {
        (Schema::One, Some(_)) => return Err(bad(WriteRefusal::NotInThisSchema)),
        (_, Some(arch)) if found.platform.is_some() => {
            out.other_attributes.push(("arch".into(), arch.clone()));
        }
        (Schema::One, None) => {}
        (_, arch) => {
            if arch.is_some() != found.platform.is_some() {
                return Err(bad(WriteRefusal::ArchPlatformUnpaired));
            }
        }
    }
    out.locations.clone_from(&found.locations);
    out.checksums
        .push(Checksum::new("sha256", found.sha256.to_hex()));
    out.sizes.push(size("download", found.download_size));
    out.sizes
        .extend(found.installed_size.map(|b| size("installed", b)));
    let default_format = offer.custom_value("fs:format").unwrap_or(DEFAULT_FORMAT);
    let inherited = offer.custom_value("fs:signature");
    // Without an own `fs-format` the reader gives the artifact the offer's signature: say the format when that would be wrong.
    let own_format =
        found.format != default_format || (found.signature.is_none() && inherited.is_some());
    if own_format {
        out.fs_format = Some(found.format.clone());
    }
    let given = if own_format { None } else { inherited };
    if found.signature.as_deref() != given {
        out.fs_signature.clone_from(&found.signature);
    }
    Ok(out)
}

pub(crate) fn release(
    schema: Schema,
    index: usize,
    offer: &SoftwareOffer,
    found: &OfferRelease,
    _limits: &CatalogLimits,
) -> Result<Release, WriteError> {
    let mut out = Release::new(Some(found.version.clone()));
    out.kind = found.development.then(|| "development".to_owned());
    out.date.clone_from(&found.date);
    out.description = markup_of(&found.notes);
    for written in &found.artifacts {
        out.artifacts.push(artifact(schema, index, offer, written)?);
    }
    Ok(out)
}
