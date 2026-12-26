//! Pattern: Value Object – a text in several languages, as the catalog writes it. Every text passes one door: the language
//! tag is checked, the length is bounded, a description is made plain (markup dropped).

use fs_format_appstream::{Translated, flat_text};

use crate::build_error::BuildError;
use crate::error::{Field, ParseError};
use crate::ids::is_language;
use crate::scope::Scope;
use crate::write_offer::paragraph;

/// `(language, text)` pairs in file order; the language `None` is the text without a language (`AppStream`'s `C`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Texts {
    entries: Vec<(Option<String>, String)>,
}

impl Texts {
    /// Every pair in file order.
    #[must_use]
    pub fn entries(&self) -> &[(Option<String>, String)] {
        &self.entries
    }

    /// The text written for exactly this language (`None` = without a language); no fallback.
    #[must_use]
    pub fn exact(&self, language: Option<&str>) -> Option<&str> {
        self.entries
            .iter()
            .find(|(written, _)| written.as_deref() == language)
            .map(|(_, text)| text.as_str())
    }

    /// Texts from pairs without any check, for the rows of this crate that need a value the checked builders refuse.
    #[cfg(test)]
    pub(crate) fn from_entries(entries: Vec<(Option<String>, String)>) -> Self {
        Self { entries }
    }

    /// Texts from `(language, text)` pairs, each held to what the reader gives back. The language tag is one the reader keeps
    /// (the shape of a tag: letters, digits, `-` `_` `@` `.`, a letter first, at most 35 bytes; `None` instead of `C`, which the
    /// reader reads as no language). The text is plain: the reader squeezes every run of white space to one blank and drops
    /// the tags of a description, so a text with a double blank, a tab or a line break, or with white space around it, does
    /// not read back as itself. The length is held by [`write`](crate::write) and [`Catalog::build`](crate::Catalog::build),
    /// against their [`CatalogLimits`](crate::CatalogLimits).
    ///
    /// # Errors
    /// [`BuildError::BadLanguage`] for a tag the reader would refuse or read as another one; [`BuildError::NotPlainText`]
    /// for a text the reader would change.
    pub fn new(entries: Vec<(Option<String>, String)>) -> Result<Self, BuildError> {
        let kept =
            |tag: &Option<String>| language_of(tag.as_deref()).is_ok_and(|read| read == *tag);
        if !entries.iter().all(|(tag, _)| kept(tag)) {
            return Err(BuildError::BadLanguage);
        }
        let built = Self { entries };
        if !built.is_plain() {
            return Err(BuildError::NotPlainText);
        }
        Ok(built)
    }

    /// Every text is what the reader makes of it as a description: it reads back as itself.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.entries
            .iter()
            .all(|(_, text)| flat_text(&paragraph(text)) == *text)
    }

    /// No text with any content.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        self.entries.iter().all(|(_, text)| text.trim().is_empty())
    }
}

/// A language tag of the wrong shape.
pub(crate) struct BadTag;

/// The language of a written tag: `None` for no language (absent or `C`), the tag for one of the right shape, `BadTag` for any
/// other text. The one rule of the reader and of [`Texts::new`].
pub(crate) fn language_of(tag: Option<&str>) -> Result<Option<String>, BadTag> {
    match tag {
        None | Some("C") => Ok(None),
        Some(tag) if is_language(tag) => Ok(Some(tag.to_owned())),
        Some(_) => Err(BadTag),
    }
}

/// Every language of `written`; `markup` = a description (made plain after the length check on the text as written).
pub(crate) fn texts(
    scope: &Scope<'_>,
    field: Field,
    written: &Translated,
    markup: bool,
) -> Result<Texts, ParseError> {
    let mut out = Texts::default();
    for (tag, text) in &written.texts {
        let Ok(language) = language_of(tag.as_deref()) else {
            return Err(ParseError::BadLanguage {
                place: scope.place(field),
            });
        };
        scope.text(field, text)?;
        let plain = if markup {
            flat_text(text)
        } else {
            text.clone()
        };
        out.entries.push((language, plain));
    }
    Ok(out)
}
