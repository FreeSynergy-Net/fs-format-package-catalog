//! Pattern: Iterator – the ONE walk over the parents a component requires (child requires parent), iterative with a visited
//! set and bounded by [`MAX_COMPONENTS`]. The catalog check and the run-time choice both use it. No I/O, no recursion.

use super::registry::MAX_COMPONENTS;
use super::{ComponentEntry, ComponentId, ComponentRegistry, Renderer};

/// The parents of `entry` that are not in the registry, in file order.
pub(super) fn missing_parents<'a>(
    registry: &ComponentRegistry,
    entry: &'a ComponentEntry,
) -> Vec<&'a ComponentId> {
    entry
        .requires
        .iter()
        .filter(|parent| registry.get(parent).is_none())
        .collect()
}

/// Every entry reachable from `entry` through `requires` (itself not included unless it is on a cycle), each once, and `true`
/// when `entry` itself was reached. A parent that is not in the registry is not followed.
fn ancestors<'a>(
    registry: &'a ComponentRegistry,
    entry: &'a ComponentEntry,
) -> (Vec<&'a ComponentEntry>, bool) {
    let mut seen: Vec<&ComponentEntry> = Vec::new();
    let mut open: Vec<&ComponentId> = entry.requires.iter().collect();
    let mut back = false;
    while let Some(id) = open.pop() {
        if id == &entry.id {
            back = true;
            continue;
        }
        let Some(parent) = registry.get(id) else {
            continue;
        };
        if seen.iter().any(|done| std::ptr::eq(*done, parent)) || seen.len() >= MAX_COMPONENTS {
            continue;
        }
        seen.push(parent);
        open.extend(parent.requires.iter());
    }
    (seen, back)
}

/// `true` when the parent chain of `entry` comes back to `entry` (a self-cycle included).
pub(super) fn cycles(registry: &ComponentRegistry, entry: &ComponentEntry) -> bool {
    ancestors(registry, entry).1
}

/// `true` when every parent of `entry`, and every parent of those, is in the registry, not provisional, runs on `renderer`
/// (a parent that cannot draw there cannot carry its child) and passes `offered`.
/// A cycle ends the walk (each component is looked at once); the check refuses it separately.
pub(super) fn parents_offered(
    registry: &ComponentRegistry,
    entry: &ComponentEntry,
    renderer: &Renderer,
    offered: &dyn Fn(&ComponentId) -> bool,
) -> bool {
    if !missing_parents(registry, entry).is_empty() {
        return false;
    }
    let (all, _) = ancestors(registry, entry);
    all.iter().all(|parent| {
        !parent.provisional
            && parent.runs_on(renderer)
            && offered(&parent.id)
            && missing_parents(registry, parent).is_empty()
    })
}
