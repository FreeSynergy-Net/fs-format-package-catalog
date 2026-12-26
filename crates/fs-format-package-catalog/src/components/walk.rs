//! Pattern: Iterator – the ONE walk along a fallback chain, iterative with a visited set. The run-time choice and the catalog
//! check both use it, so they cannot disagree. It reads only the registry value: no I/O, no recursion.

use super::registry::MAX_WALK_NODES;
use super::{ComponentEntry, ComponentId, ComponentRegistry};

/// Why a walk stopped before the end of a chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stop<'a> {
    /// The component the walk started with is not in the registry.
    Unknown,
    /// `holder` names a fallback that is not in the registry.
    Missing {
        holder: &'a ComponentId,
        id: &'a ComponentId,
    },
    /// The chain came back to a component it already walked.
    Cycle,
    /// The chain has more steps than the bound (or more nodes than the walk ceiling).
    TooLong,
}

/// The walk: yields the entries of the chain in order, then ends, or yields one `Err` and ends.
pub(super) struct Walk<'a> {
    registry: &'a ComponentRegistry,
    next: Option<&'a ComponentId>,
    holder: Option<&'a ComponentId>,
    seen: Vec<&'a ComponentId>,
}

pub(super) fn walk<'a>(registry: &'a ComponentRegistry, start: &'a ComponentId) -> Walk<'a> {
    Walk {
        registry,
        next: Some(start),
        holder: None,
        seen: Vec::new(),
    }
}

impl<'a> Iterator for Walk<'a> {
    type Item = Result<&'a ComponentEntry, Stop<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        let id = self.next.take()?;
        if self.seen.contains(&id) {
            return Some(Err(Stop::Cycle));
        }
        let Some(entry) = self.registry.get(id) else {
            return Some(Err(match self.holder {
                None => Stop::Unknown,
                Some(holder) => Stop::Missing { holder, id },
            }));
        };
        let steps = self.seen.len();
        if steps > self.registry.chain_bound().steps() || steps >= MAX_WALK_NODES {
            return Some(Err(Stop::TooLong));
        }
        self.seen.push(&entry.id);
        self.holder = Some(&entry.id);
        self.next = entry.fallback.as_ref();
        Some(Ok(entry))
    }
}
