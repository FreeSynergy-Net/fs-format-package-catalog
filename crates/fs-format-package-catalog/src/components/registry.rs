//! Pattern: Value Object – the component registry: the closed list of renderers, the chain bound and the components.

use super::read::read_registry;
use super::{ComponentEntry, ComponentId, RegistryError, Renderer};

/// The longest registry file read.
pub const MAX_REGISTRY_BYTES: usize = 64 * 1024;
/// The most components in one registry.
pub const MAX_COMPONENTS: usize = 256;
/// The most parents one component may require.
pub const MAX_REQUIRES: usize = 8;
/// The most renderers in the closed list.
pub const MAX_RENDERERS: usize = 16;
/// The ceiling of a fallback chain in code: the number of fallback STEPS after the first component. The data may only lower it.
pub const MAX_FALLBACK_CHAIN: usize = 8;
/// The most components one walk looks at, whatever the bound says (a second guard, same code for check and run time).
pub const MAX_WALK_NODES: usize = MAX_FALLBACK_CHAIN + 1;

/// The longest fallback chain a registry allows, in fallback steps (A, B, C is two steps). At most [`MAX_FALLBACK_CHAIN`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainBound(usize);

impl ChainBound {
    /// The bound `steps`, or `None` when it is above [`MAX_FALLBACK_CHAIN`] (the data may only lower the ceiling).
    #[must_use]
    pub fn new(steps: usize) -> Option<Self> {
        (steps <= MAX_FALLBACK_CHAIN).then_some(Self(steps))
    }

    /// The bound in steps.
    #[must_use]
    pub fn steps(self) -> usize {
        self.0
    }
}

/// The registry of components, read from the signed catalog's data (see [`ComponentRegistry::from_toml`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentRegistry {
    renderers: Vec<Renderer>,
    bound: ChainBound,
    entries: Vec<ComponentEntry>,
}

impl ComponentRegistry {
    /// Reads the registry from TOML text: the ONE reader of this data. Shape (underscores as written, unknown keys refuse):
    /// ```toml
    /// renderers = ["blinc", "bevy", "html", "terminal"]   # the closed list
    /// [bounds]
    /// max_fallback_chain = 3                              # at most the ceiling in code
    /// [[components]]
    /// id = "kanban"
    /// contract_version = "0.1.0"
    /// renderers = ["blinc", "html"]
    /// fallback = "lists"                                  # optional
    /// provisional = true                                  # optional
    /// requires = ["lists"]                                # optional: parents, at most MAX_REQUIRES
    /// ```
    /// A cycle, a missing fallback, a missing or cyclic parent, a renderer word outside the list and a too long chain are NOT read errors: they are
    /// findings of [`super::check_registry`], so a hostile file can be read and then refused with every reason named.
    ///
    /// The text must come only from the SIGNED catalog, handed in by the caller; there is no local, unsigned override.
    ///
    /// # Errors
    /// A [`RegistryError`]: too big, not TOML, an unknown or missing key, a bad value, too many items, a duplicate id, a doubled
    /// renderer word, a bound above the ceiling. No text of the file is echoed.
    pub fn from_toml(text: &str) -> Result<Self, RegistryError> {
        read_registry(text)
    }

    /// Builds a registry from parts (for a caller that merges data); sizes are checked, nothing else. A doubled id is NOT
    /// refused here: [`super::check_registry`] reports it as `duplicate-id` (with every other reason, so a merged registry is
    /// refused with all of them named), which changes no signature; a typed error here would be a second place for the same rule.
    ///
    /// # Errors
    /// [`RegistryError::TooMany`] above the ceilings.
    pub fn from_parts(
        renderers: Vec<Renderer>,
        bound: ChainBound,
        entries: Vec<ComponentEntry>,
    ) -> Result<Self, RegistryError> {
        if renderers.len() > MAX_RENDERERS {
            return Err(RegistryError::TooMany { what: "renderers" });
        }
        if entries.len() > MAX_COMPONENTS {
            return Err(RegistryError::TooMany { what: "components" });
        }
        Ok(Self {
            renderers,
            bound,
            entries,
        })
    }

    /// The closed list of renderers, in file order.
    #[must_use]
    pub fn renderers(&self) -> &[Renderer] {
        &self.renderers
    }

    /// The chain bound read from the data file.
    #[must_use]
    pub fn chain_bound(&self) -> ChainBound {
        self.bound
    }

    /// The components, in file order.
    #[must_use]
    pub fn entries(&self) -> &[ComponentEntry] {
        &self.entries
    }

    /// The ids of the provisional entries (data under construction), in file order; a doubled id counts once, by its first entry.
    /// [`super::check_registry`] does NOT refuse them; the release check of the catalog tool refuses a release catalog that
    /// lists any, and [`super::fallback_chain`] never offers one.
    #[must_use]
    pub fn provisional_ids(&self) -> Vec<&ComponentId> {
        self.entries
            .iter()
            .filter(|entry| {
                entry.provisional
                    && self
                        .get(&entry.id)
                        .is_some_and(|first| std::ptr::eq(first, *entry))
            })
            .map(|entry| &entry.id)
            .collect()
    }

    /// The first entry with this id. With a doubled id (only a registry from [`Self::from_parts`] can have one) the FIRST entry
    /// is the one every walk and every choice uses, so the answer is the same on every run; the check reports the doubled id.
    #[must_use]
    pub fn get(&self, id: &ComponentId) -> Option<&ComponentEntry> {
        self.entries.iter().find(|entry| &entry.id == id)
    }
}
