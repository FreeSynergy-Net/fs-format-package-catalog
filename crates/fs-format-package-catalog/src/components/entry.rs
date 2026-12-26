//! Pattern: Value Object – one component of the registry.

use super::{ComponentId, ComponentVersion, Renderer};

/// One component: its id, the contract version it implements, the renderers it runs on and the component that stands in for it
/// on a renderer it does not run on, and the parents it requires.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ComponentEntry {
    /// The component id.
    pub id: ComponentId,
    /// The contract version, a full semantic version.
    pub contract_version: ComponentVersion,
    /// The renderers it runs on, in file order. These are renderer NAMES: whether a BACKEND fits a platform stays with
    /// `platform_ready`; the two are separate checks.
    pub renderers: Vec<Renderer>,
    /// The component that stands in on any other renderer, when one is named.
    pub fallback: Option<ComponentId>,
    /// `true` when the entry is a placeholder (its renderer list or its id is a proposal until the package is written).
    pub provisional: bool,
    /// The components this one needs (child requires parent), in file order; empty when none. Not the fallback: a fallback
    /// stands in on another renderer, a parent must itself be offered before this component is.
    pub requires: Vec<ComponentId>,
}

impl ComponentEntry {
    /// An entry that is not provisional.
    #[must_use]
    pub fn new(
        id: ComponentId,
        contract_version: ComponentVersion,
        renderers: Vec<Renderer>,
        fallback: Option<ComponentId>,
    ) -> Self {
        Self {
            id,
            contract_version,
            renderers,
            fallback,
            provisional: false,
            requires: Vec::new(),
        }
    }

    /// The same entry with the components it requires.
    #[must_use]
    pub fn with_requires(mut self, requires: Vec<ComponentId>) -> Self {
        self.requires = requires;
        self
    }

    /// The components this one requires (its parents), in file order.
    #[must_use]
    pub fn requires(&self) -> &[ComponentId] {
        &self.requires
    }

    /// `true` when the component runs on `renderer` (by name).
    #[must_use]
    pub fn runs_on(&self, renderer: &Renderer) -> bool {
        self.renderers.contains(renderer)
    }
}
