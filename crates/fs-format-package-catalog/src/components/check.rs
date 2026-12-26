//! Pattern: Specification – the catalog check of a registry: every reason a registry is refused, each named. A chain MAY end in
//! "not available" (the 3D book makes no sense in a terminal): that is no finding. Uses the same walk as the run-time choice.

use std::fmt;

use super::requires::{cycles, missing_parents};
use super::walk::{Stop, walk};
use super::{ComponentId, ComponentRegistry, Renderer};

/// One reason a registry is refused. A closed set with stable codes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegistryFinding {
    /// The chain of `component` comes back to a component it already walked.
    FallbackCycle {
        /// The component whose chain cycles.
        component: ComponentId,
    },
    /// The chain of `component` has more steps than the bound.
    ChainTooLong {
        /// The component whose chain is too long.
        component: ComponentId,
    },
    /// `component` names a fallback that is not in the registry.
    FallbackMissing {
        /// The component that names it.
        component: ComponentId,
        /// The fallback that does not exist.
        missing: ComponentId,
    },
    /// A component id is listed twice (the first one counts).
    DuplicateId {
        /// The id.
        component: ComponentId,
    },
    /// `component` names a renderer word that is not in the registry's closed list.
    UnknownRenderer {
        /// The component that names it.
        component: ComponentId,
        /// The word.
        renderer: Renderer,
    },
    /// `component` requires a parent that is not in the registry.
    RequiresMissing {
        /// The component that names it.
        component: ComponentId,
        /// The parent that does not exist.
        missing: ComponentId,
    },
    /// The parent chain of `component` comes back to `component` (a self-cycle included).
    RequiresCycle {
        /// The component whose parent chain cycles.
        component: ComponentId,
    },
}

impl RegistryFinding {
    /// The stable code (fixed kebab string).
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::FallbackCycle { .. } => "fallback-cycle",
            Self::ChainTooLong { .. } => "chain-too-long",
            Self::FallbackMissing { .. } => "fallback-missing",
            Self::DuplicateId { .. } => "duplicate-id",
            Self::UnknownRenderer { .. } => "unknown-renderer",
            Self::RequiresMissing { .. } => "requires-missing",
            Self::RequiresCycle { .. } => "requires-cycle",
        }
    }
}

impl fmt::Display for RegistryFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FallbackCycle { component }
            | Self::ChainTooLong { component }
            | Self::DuplicateId { component }
            | Self::RequiresCycle { component }
            | Self::RequiresMissing { component, .. }
            | Self::FallbackMissing { component, .. }
            | Self::UnknownRenderer { component, .. } => {
                write!(f, "{}: {}", self.code(), component)
            }
        }
    }
}

fn add(findings: &mut Vec<RegistryFinding>, finding: RegistryFinding) {
    if !findings.contains(&finding) {
        findings.push(finding);
    }
}

/// Checks a whole registry and returns every finding (empty = clean), in a stable order. Refuses: a cycle, a chain longer than
/// the bound, a fallback that names a missing component, a duplicate id, a renderer word outside the closed list, a required parent that is missing, a parent chain that cycles. A chain that
/// ends in "not available" on some renderer is NOT a finding.
#[must_use]
pub fn check_registry(registry: &ComponentRegistry) -> Vec<RegistryFinding> {
    let mut findings = Vec::new();
    for (index, entry) in registry.entries().iter().enumerate() {
        let id = &entry.id;
        if registry.entries()[..index]
            .iter()
            .any(|before| &before.id == id)
        {
            add(
                &mut findings,
                RegistryFinding::DuplicateId {
                    component: id.clone(),
                },
            );
        }
        for word in entry
            .renderers
            .iter()
            .filter(|w| !registry.renderers().contains(w))
        {
            let finding = RegistryFinding::UnknownRenderer {
                component: id.clone(),
                renderer: word.clone(),
            };
            add(&mut findings, finding);
        }
        for missing in missing_parents(registry, entry) {
            let finding = RegistryFinding::RequiresMissing {
                component: id.clone(),
                missing: missing.clone(),
            };
            add(&mut findings, finding);
        }
        if cycles(registry, entry) {
            let finding = RegistryFinding::RequiresCycle {
                component: id.clone(),
            };
            add(&mut findings, finding);
        }
        for step in walk(registry, id) {
            let Err(stop) = step else { continue };
            let finding = match stop {
                Stop::Cycle => RegistryFinding::FallbackCycle {
                    component: id.clone(),
                },
                Stop::TooLong => RegistryFinding::ChainTooLong {
                    component: id.clone(),
                },
                Stop::Missing {
                    holder,
                    id: missing,
                } => RegistryFinding::FallbackMissing {
                    component: holder.clone(),
                    missing: missing.clone(),
                },
                Stop::Unknown => continue,
            };
            add(&mut findings, finding);
        }
    }
    findings
}
