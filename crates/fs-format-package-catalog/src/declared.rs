//! Pattern: Value Object – what an offer declares: the fields of its kinds and its uses of other modules, from the custom
//! values `fs:fields.<kind>` = `name:basic,name:basic` and `fs:uses.<module>` = `kind,kind`. The catalog generator writes
//! them from the package's own description; nobody types them twice.
//!
//! Every word is shape-checked only (ASCII letters, digits, `-` `_` `.`, at most [`MAX_WORD_BYTES`](crate::MAX_WORD_BYTES)); whether `basic` names a known
//! basic type is checked by the consumer, which holds that list. One item or key that does not parse, or a repeated key,
//! empties the WHOLE declared part of the offer: never a half list.

use std::collections::BTreeSet;

use fs_format_appstream::Custom;

use crate::ids::is_word;

const FIELDS: &str = "fs:fields.";
const USES: &str = "fs:uses.";

/// One declared field: its name and the word of its basic type.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeclaredField {
    /// The field name.
    pub name: String,
    /// The word of the basic type (`text`, `dateTime` ...), as written.
    pub basic: String,
}

/// The fields of one kind.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeclaredKind {
    /// The kind name.
    pub kind: String,
    /// Its fields in file order.
    pub fields: Vec<DeclaredField>,
}

/// The kinds of one other module the offer uses.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeclaredUse {
    /// The module name.
    pub module: String,
    /// The kinds used.
    pub kinds: Vec<String>,
}

/// The declared part of an offer; both lists empty = "not declared".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct SoftwareDeclared {
    /// `fs:fields.<kind>` in file order.
    pub kinds: Vec<DeclaredKind>,
    /// `fs:uses.<module>` in file order.
    pub uses: Vec<DeclaredUse>,
}

impl SoftwareDeclared {
    /// Nothing declared.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty() && self.uses.is_empty()
    }
}

/// The items of a comma list, trimmed, empty ones skipped.
fn items(list: &str) -> impl Iterator<Item = &str> {
    list.split(',').map(str::trim).filter(|i| !i.is_empty())
}

fn field(item: &str) -> Option<DeclaredField> {
    let (name, basic) = item.split_once(':')?;
    (is_word(name) && is_word(basic)).then(|| DeclaredField {
        name: name.to_owned(),
        basic: basic.to_owned(),
    })
}

/// `None` when anything did not parse (the caller names it once).
pub(crate) fn declared(custom: &Custom) -> Option<SoftwareDeclared> {
    let mut out = SoftwareDeclared::default();
    let mut seen = BTreeSet::new();
    for (key, value) in &custom.values {
        let (fields, uses) = (key.strip_prefix(FIELDS), key.strip_prefix(USES));
        if fields.is_none() && uses.is_none() {
            continue;
        }
        if !seen.insert(key.as_str()) {
            return None;
        }
        if let Some(kind) = fields.filter(|k| is_word(k)) {
            let parsed: Option<Vec<DeclaredField>> = items(value).map(field).collect();
            out.kinds.push(DeclaredKind {
                kind: kind.to_owned(),
                fields: parsed?,
            });
        } else {
            let module = uses.filter(|m| is_word(m))?;
            let kinds: Vec<String> = items(value)
                .filter(|k| is_word(k))
                .map(str::to_owned)
                .collect();
            if kinds.len() != items(value).count() {
                return None;
            }
            out.uses.push(DeclaredUse {
                module: module.to_owned(),
                kinds,
            });
        }
    }
    Some(out)
}
