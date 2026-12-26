//! Pattern: Chain of Responsibility (as a pure function) – which component draws on a renderer: the component itself, else the
//! first of its fallback chain that runs there and is offered, else "not available" with the reason named.

use std::fmt;

use super::requires::parents_offered;
use super::walk::{Stop, walk};
use super::{ComponentId, ComponentRegistry, Renderer};

/// The component picked and the path walked to it (the first component first, the picked one last).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Chosen {
    /// The component that draws.
    pub component: ComponentId,
    /// Every component looked at, in order, ending with `component`.
    pub path: Vec<ComponentId>,
}

/// Why nothing was chosen. A closed set with stable codes: the host maps it by [`code`](NotAvailableReason::code), never by text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotAvailableReason {
    /// The chain ended and no component in it runs on this renderer and is offered (the chain may legitimately end here).
    ComponentNotAvailable,
    /// The component asked for is not in the registry.
    ComponentUnknown,
    /// The renderer is not in the registry's closed list.
    RendererUnknown,
    /// A fallback names a component that is not in the registry.
    FallbackMissing,
    /// The chain came back to a component it already walked.
    FallbackCycle,
    /// The chain is longer than the bound.
    ChainTooLong,
    /// A component that runs on this renderer was skipped because it is provisional (data under construction is never offered)
    /// and no later step was chosen.
    ComponentProvisional,
    /// A component that runs on this renderer was skipped because a parent it requires (or a parent of that) is missing,
    /// provisional or not offered, and no later step was chosen.
    ParentNotOffered,
}

impl NotAvailableReason {
    /// The stable code (fixed kebab string).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::ComponentNotAvailable => "component-not-available",
            Self::ComponentUnknown => "component-unknown",
            Self::RendererUnknown => "renderer-unknown",
            Self::FallbackMissing => "fallback-missing",
            Self::FallbackCycle => "fallback-cycle",
            Self::ChainTooLong => "chain-too-long",
            Self::ComponentProvisional => "component-provisional",
            Self::ParentNotOffered => "parent-not-offered",
        }
    }
}

/// "`first` is not available on `renderer`", never silent: the reason and the path walked are named.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct NotAvailable {
    /// The component that was asked for.
    pub first: ComponentId,
    /// The renderer it was asked for.
    pub renderer: Renderer,
    /// Why.
    pub reason: NotAvailableReason,
    /// The components looked at before the walk stopped.
    pub path: Vec<ComponentId>,
}

impl NotAvailable {
    /// The stable code of the reason.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.reason.code()
    }
}

impl fmt::Display for NotAvailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} is not available on {} ({})",
            self.first,
            self.renderer,
            self.code()
        )
    }
}

impl std::error::Error for NotAvailable {}

/// Picks the component that draws `first` on `renderer`: `first` itself when it runs on that renderer by NAME and
/// `offered` says yes, else the first fallback that does, else [`NotAvailable`]. `offered` is a plain closure (no I/O) that every
/// step must also pass, so a chain can never widen what the object kind offers: a component that fits the renderer but is
/// not offered is skipped to its fallback.
///
/// A PROVISIONAL entry is never offered: it is skipped like a component the closure refuses, and the walk moves to its fallback.
/// When the chain then ends with nothing chosen and a provisional entry that runs on the renderer was skipped, the reason is
/// `component-provisional` (a stronger statement than `component-not-available`).
///
/// Pure: it reads only its arguments, walks iteratively with a visited set and stops at the bound read from the registry (never
/// above the ceiling in code), so a hostile registry (a cycle) ends in [`NotAvailable`] with `fallback-cycle`. A fallback that is
/// missing at run time is [`NotAvailable`] too (never a silent skip). Renderer fit here is by renderer NAME; whether a backend
/// fits a platform is `platform_ready`'s question, a separate check.
///
/// A component that requires parents is offered only when every parent, and every parent of those, is in the registry, not
/// provisional, runs on `renderer` and passes `offered`; otherwise it is skipped to its fallback like a refused one, and the reason is
/// `parent-not-offered` when nothing later was chosen (a provisional skip is named first).
///
/// # Errors
/// [`NotAvailable`] with the reason and the path walked.
pub fn fallback_chain(
    registry: &ComponentRegistry,
    first: &ComponentId,
    renderer: &Renderer,
    offered: &dyn Fn(&ComponentId) -> bool,
) -> Result<Chosen, NotAvailable> {
    let mut path: Vec<ComponentId> = Vec::new();
    let mut skipped_provisional = false;
    let mut skipped_parent = false;
    let refuse = |reason, path: Vec<ComponentId>| NotAvailable {
        first: first.clone(),
        renderer: renderer.clone(),
        reason,
        path,
    };
    if !registry.renderers().contains(renderer) {
        return Err(refuse(NotAvailableReason::RendererUnknown, path));
    }
    for step in walk(registry, first) {
        match step {
            Ok(entry) => {
                path.push(entry.id.clone());
                if entry.runs_on(renderer) && entry.provisional {
                    skipped_provisional = true;
                } else if entry.runs_on(renderer) && offered(&entry.id) {
                    if parents_offered(registry, entry, renderer, offered) {
                        return Ok(Chosen {
                            component: entry.id.clone(),
                            path,
                        });
                    }
                    skipped_parent = true;
                }
            }
            Err(stop) => {
                let reason = match stop {
                    Stop::Unknown => NotAvailableReason::ComponentUnknown,
                    Stop::Missing { .. } => NotAvailableReason::FallbackMissing,
                    Stop::Cycle => NotAvailableReason::FallbackCycle,
                    Stop::TooLong => NotAvailableReason::ChainTooLong,
                };
                return Err(refuse(reason, path));
            }
        }
    }
    let reason = if skipped_provisional {
        NotAvailableReason::ComponentProvisional
    } else if skipped_parent {
        NotAvailableReason::ParentNotOffered
    } else {
        NotAvailableReason::ComponentNotAvailable
    };
    Err(refuse(reason, path))
}
