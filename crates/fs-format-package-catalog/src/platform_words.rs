//! Pattern: Value Object – the two words of an artifact that say where it runs: `platform` (the name of a node of the OS
//! tree) and `arch` (the machine word). Schema 1 keeps the one free `platform` text as before; schema 2 and 3 read two plain
//! words that come together. There is NO list here: the consumer validates both against its OS data, and a foreign triple
//! (`x86_64-linux-gnu`) is mapped there from data, never in this crate.

use fs_format_appstream::Artifact;

use crate::head::Schema;
use crate::ids::is_word;
use crate::left_out::LeftOutReason;

const ARCH: &str = "arch";

/// The words of one artifact as they are carried.
pub(crate) struct Words {
    pub(crate) platform: Option<String>,
    pub(crate) arch: Option<String>,
}

/// The attribute `arch` as written (the pilot reader keeps it among the other attributes). A doubled attribute never gets here:
/// the XML layer refuses such a file as not well-formed (row in `tests/arch_platform.rs`), so there is no first-wins.
fn arch(written: &Artifact) -> Option<&str> {
    written
        .other_attributes
        .iter()
        .find(|(key, _)| key == ARCH)
        .map(|(_, value)| value.as_str())
}

/// Both words of a schema 2 or 3 artifact are plain words. The one rule of the reader and of
/// [`OfferArtifact::with_platform`](crate::OfferArtifact::with_platform).
pub(crate) fn words_fit(platform: &str, arch: &str) -> bool {
    is_word(platform) && is_word(arch)
}

/// Schema 1: `platform` as written, `arch` not read. Schema 2 and 3: both words or neither, each a plain word.
pub(crate) fn read(schema: Schema, written: &Artifact) -> Result<Words, LeftOutReason> {
    if schema == Schema::One {
        return Ok(Words {
            platform: written.platform.clone(),
            arch: None,
        });
    }
    let (platform, arch) = (written.platform.as_deref(), arch(written));
    match (platform, arch) {
        (None, None) => Ok(Words {
            platform: None,
            arch: None,
        }),
        (Some(platform), Some(arch)) if words_fit(platform, arch) => Ok(Words {
            platform: Some(platform.to_owned()),
            arch: Some(arch.to_owned()),
        }),
        (Some(_), Some(_)) => Err(LeftOutReason::ArtifactBadArchPlatform),
        _ => Err(LeftOutReason::ArtifactArchPlatformUnpaired),
    }
}
