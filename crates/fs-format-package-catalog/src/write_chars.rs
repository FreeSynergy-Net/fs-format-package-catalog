//! Pattern: Guard – the writer refuses every character that XML 1.0 cannot carry, in every text it would write, with a reason
//! of its own and the place of the offer: the control characters below U+0020 other than tab, line feed and carriage return,
//! and U+FFFE and U+FFFF. XML has no way to write them, not even as a reference. (The writer of `fs-format-appstream` refuses
//! them too, with only its message; this check comes first so the caller gets a closed reason and a place.) The reader never
//! hands such a character to the writer: the XML reader refuses them in a file, also as a reference (`&#1;`), so only a value
//! changed in place can hold one.

use crate::error::{Field, Place};
use crate::offer::SoftwareOffer;
use crate::parse::Catalog;
use crate::write::{WriteError, WriteRefusal};

/// True for a character XML 1.0 cannot carry in any form.
pub(crate) fn not_in_xml(character: char) -> bool {
    matches!(character, '\u{0}'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}')
}

fn clean(text: &str) -> bool {
    !text.chars().any(not_in_xml)
}

fn offer(index: usize, offer: &SoftwareOffer) -> Result<(), WriteError> {
    let bad = |field| WriteError::Refused {
        place: Place::offer(index, offer.id.as_str(), field),
        reason: WriteRefusal::CharacterNotInXml,
    };
    let check = |field, text: &str| clean(text).then_some(()).ok_or_else(|| bad(field));
    for (field, texts) in [
        (Field::Title, &offer.title),
        (Field::Summary, &offer.summary),
        (Field::Description, &offer.description),
    ] {
        for (language, text) in texts.entries() {
            check(field, language.as_deref().unwrap_or_default())?;
            check(field, text)?;
        }
    }
    for text in offer
        .media_types
        .iter()
        .chain(&offer.license)
        .chain(&offer.homepage)
        .chain(offer.icon.iter().map(|icon| &icon.url))
    {
        check(Field::Property, text)?;
    }
    for shot in &offer.screenshots {
        for text in [&shot.url, &shot.license, &shot.source] {
            check(Field::Screenshot, text)?;
        }
        for (language, text) in shot.captions.entries() {
            check(Field::Screenshot, language.as_deref().unwrap_or_default())?;
            check(Field::Screenshot, text)?;
        }
    }
    for (key, value) in &offer.custom {
        check(Field::Custom, key)?;
        check(Field::Custom, value)?;
    }
    for release in &offer.releases {
        for text in std::iter::once(&release.version).chain(&release.date) {
            check(Field::Release, text)?;
        }
        for (language, text) in release.notes.entries() {
            check(Field::ReleaseNotes, language.as_deref().unwrap_or_default())?;
            check(Field::ReleaseNotes, text)?;
        }
        for artifact in &release.artifacts {
            for text in artifact
                .locations
                .iter()
                .chain(&artifact.platform)
                .chain(&artifact.arch)
                .chain(&artifact.signature)
                .chain(std::iter::once(&artifact.format))
            {
                check(Field::Artifact, text)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn check_characters(catalog: &Catalog) -> Result<(), WriteError> {
    let root = |text: &str| {
        clean(text).then_some(()).ok_or(WriteError::Refused {
            place: Place::root(),
            reason: WriteRefusal::CharacterNotInXml,
        })
    };
    if let Some(origin) = &catalog.head.origin {
        root(origin)?;
    }
    for (index, found) in catalog.offers.iter().enumerate() {
        offer(index, found)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::CatalogLimits;
    use crate::texts::Texts;
    use crate::write::write;

    const FILE: &str = include_str!("../tests/data/catalog.example.schema-2.xml");

    fn catalog() -> Catalog {
        let xml = FILE.replace("fs-expires=\"0\"", "fs-issued=\"0\" fs-expires=\"1\"");
        let xml = xml.replace(
            "platform=\"x86_64-linux-gnu\"",
            "arch=\"x86_64\" platform=\"linux\"",
        );
        crate::parse::parse(xml.as_bytes(), &CatalogLimits::default()).expect("reads")
    }

    fn refused(catalog: &Catalog) -> Option<WriteRefusal> {
        match write(catalog, &CatalogLimits::default()) {
            Err(WriteError::Refused { reason, .. }) => Some(reason),
            Err(other) => panic!("another error: {other:?}"),
            Ok(bytes) => {
                assert!(
                    crate::parse::parse(&bytes, &CatalogLimits::default()).is_ok(),
                    "what is written reads back"
                );
                None
            }
        }
    }

    /// The texts of an offer that only this crate can set: descriptions (written as markup by `paragraph`), titles, notes.
    #[test]
    fn a_character_xml_cannot_carry_is_refused_in_the_texts_only_the_crate_can_set() {
        for bad in [
            '\u{1}', '\u{1F}', '\u{B}', '\u{FFFE}', '\u{FFFF}', '\u{0}', '\u{8}',
        ] {
            let text = format!("a{bad}b");
            let mut description = catalog();
            description.offers[0].description = Texts::from_entries(vec![(None, text.clone())]);
            assert_eq!(
                refused(&description),
                Some(WriteRefusal::CharacterNotInXml),
                "U+{:04X} in a description",
                u32::from(bad)
            );
            let mut title = catalog();
            title.offers[0].title = Texts::from_entries(vec![(None, text.clone())]);
            assert_eq!(refused(&title), Some(WriteRefusal::CharacterNotInXml));
            let mut notes = catalog();
            notes.offers[0].releases[0].notes = Texts::from_entries(vec![(None, text)]);
            assert_eq!(refused(&notes), Some(WriteRefusal::CharacterNotInXml));
        }
    }

    #[test]
    fn tab_line_feed_and_carriage_return_are_not_refused_as_characters() {
        // (the reader folds white space in a title or description, so these do not read back as the same value: the writer
        // then says so through the `AppStream` writer, never through this check)
        let mut plain = catalog();
        plain.offers[0].title = Texts::from_entries(vec![(None, "a\tb\nc\rd".to_owned())]);
        let result = write(&plain, &CatalogLimits::default());
        assert!(
            !matches!(
                result,
                Err(WriteError::Refused {
                    reason: WriteRefusal::CharacterNotInXml,
                    ..
                })
            ),
            "{result:?}"
        );
    }
}
