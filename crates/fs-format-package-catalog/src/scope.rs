//! Pattern: Context Object – the component being read (position, checked id) with the limits, so every check names the
//! same place; plus the bound checks that every part uses.

use crate::error::{Field, ParseError, Place};
use crate::head::Schema;
use crate::limits::CatalogLimits;

/// One component during its read.
pub(crate) struct Scope<'a> {
    pub(crate) component: usize,
    pub(crate) id: Option<String>,
    pub(crate) limits: &'a CatalogLimits,
    pub(crate) schema: Schema,
}

impl Scope<'_> {
    pub(crate) fn place(&self, field: Field) -> Place {
        Place {
            component: Some(self.component),
            id: self.id.clone(),
            field,
        }
    }

    /// A text of at most [`CatalogLimits::max_text_bytes`].
    pub(crate) fn text(&self, field: Field, text: &str) -> Result<(), ParseError> {
        let limit = self.limits.max_text_bytes();
        if text.len() > limit {
            return Err(ParseError::TextTooLong {
                place: self.place(field),
                limit,
            });
        }
        Ok(())
    }

    /// At most `limit` items.
    pub(crate) fn count(&self, field: Field, count: usize, limit: usize) -> Result<(), ParseError> {
        if count > limit {
            return Err(ParseError::TooMany {
                place: self.place(field),
                count,
                limit,
            });
        }
        Ok(())
    }
}
