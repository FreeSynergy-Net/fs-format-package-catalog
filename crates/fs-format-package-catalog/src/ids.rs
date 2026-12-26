//! Pattern: Value Object – the checked names of the catalog: the package id, the plain words of the `fs:` values and the
//! language tag. Each check is a shape check only; what a word means is the consumer's.

use std::fmt;

/// The longest package id.
pub const MAX_ID_BYTES: usize = 128;
/// The longest word of an `fs:` value (a kind, a field, a basic type, a module).
pub const MAX_WORD_BYTES: usize = 64;
/// The longest language tag.
pub const MAX_LANGUAGE_BYTES: usize = 35;

/// A plain package name: ASCII letters, digits, `.`, `_`, `-`; 1 to [`MAX_ID_BYTES`]; never starting with `.` or `-`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageId(String);

impl PackageId {
    /// The id when `written` (trimmed) is a plain package name.
    #[must_use]
    pub fn parse(written: &str) -> Option<Self> {
        let name = written.trim();
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
        let ok = !name.is_empty()
            && name.len() <= MAX_ID_BYTES
            && name.chars().all(plain)
            && !name.starts_with(['.', '-']);
        ok.then(|| Self(name.to_owned()))
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PackageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A version text as the catalog carries it (a release `version`, the version of a requirement or of a replaced package):
/// trimmed, not empty, at most [`MAX_ID_BYTES`] bytes. `None` for any other text.
pub(crate) fn bounded_version(written: &str) -> Option<&str> {
    let version = written.trim();
    (!version.is_empty() && version.len() <= MAX_ID_BYTES).then_some(version)
}

/// A plain word (`CatalogEntry`, `dateTime`, `icon-theme`): ASCII letters, digits, `-`, `_`, `.`; starts with a letter; 1 to
/// [`MAX_WORD_BYTES`]. Case counts.
pub(crate) fn is_word(word: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
    word.len() <= MAX_WORD_BYTES
        && word.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && word.bytes().all(plain)
}

/// A language tag as `AppStream` writes it (`de`, `pt_BR`, `sr@latin`, `zh-Hant`): letters, digits, `-`, `_`, `@`, `.`;
/// starts with a letter; 1 to [`MAX_LANGUAGE_BYTES`].
pub(crate) fn is_language(tag: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'@' | b'.');
    tag.len() <= MAX_LANGUAGE_BYTES
        && tag.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && tag.bytes().all(plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_id_shape() {
        assert_eq!(
            PackageId::parse(" fs-installer ").map(|i| i.0),
            Some("fs-installer".into())
        );
        for bad in ["", "-x", ".x", "a b", "a/b", "ä"] {
            assert_eq!(PackageId::parse(bad), None, "{bad:?}");
        }
        assert!(PackageId::parse(&"a".repeat(MAX_ID_BYTES)).is_some());
        assert!(PackageId::parse(&"a".repeat(MAX_ID_BYTES + 1)).is_none());
    }

    #[test]
    fn word_and_language_shape() {
        assert!(
            is_word("secret")
                && is_word("people.persons")
                && is_word("CatalogEntry")
                && is_word("dateTime")
        );
        assert!(
            !is_word("") && !is_word("1a") && !is_word("a b") && !is_word("a:b") && !is_word("ä")
        );
        assert!(!is_word(&"a".repeat(MAX_WORD_BYTES + 1)));
        assert!(is_language("de") && is_language("pt_BR") && is_language("sr@latin"));
        assert!(!is_language("") && !is_language("1de") && !is_language("d e"));
        assert!(!is_language(&"a".repeat(MAX_LANGUAGE_BYTES + 1)));
    }
}
