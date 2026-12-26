//! Pattern: Value Object – a text in several languages, as the catalog writes it. Every text passes one door: the language
//! tag is checked, the length is bounded, a description is made plain (markup dropped).

use fs_format_appstream::{Translated, flat_text};

use crate::error::{Field, ParseError};
use crate::ids::is_language;
use crate::scope::Scope;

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

    /// Texts from pairs, for the rows of this crate (a value of this type is otherwise only read).
    #[cfg(test)]
    pub(crate) fn from_entries(entries: Vec<(Option<String>, String)>) -> Self {
        Self { entries }
    }

    /// No text with any content.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        self.entries.iter().all(|(_, text)| text.trim().is_empty())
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
        let language = match tag.as_deref() {
            None | Some("C") => None,
            Some(tag) if is_language(tag) => Some(tag.to_owned()),
            Some(_) => {
                return Err(ParseError::BadLanguage {
                    place: scope.place(field),
                });
            }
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
