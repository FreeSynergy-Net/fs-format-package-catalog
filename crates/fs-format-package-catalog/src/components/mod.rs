//! Pattern: Value Objects / Specification – the component registry as DATA: which components exist, which renderers each runs
//! on, and which component stands in on a renderer it does not run on. Read by [`ComponentRegistry::from_toml`], checked by
//! [`check_registry`], used by [`fallback_chain`].
//!
//! # What this answers, and what it does not
//! A component is its own module; a renderer is our adapter over one engine. The question "which component draws on this
//! renderer" is answered here BY RENDERER NAME: the component itself if its list names the renderer, else the first of its
//! fallback chain that does, else "not available on this renderer" with the reason named. Whether a BACKEND (native, wasm,
//! remote, data) fits a PLATFORM stays with `platform_ready`. They are two checks on purpose: one is about the OS and the
//! artifact, the other about which drawing adapter exists; a device can pass one and fail the other. The platform-fit rule
//! (an exact name match, a closed list read from data) is reused, not copied.
//!
//! A chain is finite, acyclic, bounded and every named fallback exists; it MAY end in "not available" (a 3D book has no
//! meaning in a terminal), so nothing here requires a fallback to fit any given renderer.
//!
//! The parent and child rule (which object kind may use which component) is NOT in this crate: the caller's `offered` closure
//! decides it and the walk only asks the closure. A provisional entry is never offered by [`fallback_chain`]; the check does
//! not refuse it, [`ComponentRegistry::provisional_ids`] names it for the release check.
//!
//! A component may name `requires = [...]`, the parents it needs. [`check_registry`] refuses a parent that is not in the registry
//! and a parent chain that cycles; [`fallback_chain`] never offers a component whose parent (or a parent of it) is not offered.
//!
//! Renderers carry no interface version yet: the renderer NAME stands in for it.
//!
//! # Where the data comes from
//! The registry text is CATALOG OUTPUT built from the packages' own data (each package names its renderers and fallback); this
//! crate only reads it. The caller feeds it ONLY from the signed catalog, after the trust objects accepted the catalog. There is
//! no local, unsigned override and this crate reads no file.
//!
//! # Bounds
//! The ceilings are constants in code ([`MAX_FALLBACK_CHAIN`], [`MAX_WALK_NODES`], [`MAX_COMPONENTS`], [`MAX_RENDERERS`]); the
//! data file's `max_fallback_chain` may only LOWER the chain ceiling (a larger value refuses the file). The check and the run-time
//! walk are the same code.
//!
//! The frontend descriptor (`[[components]] id, min_version`) and its readiness check are not written: its home is undecided.

mod chain;
mod check;
mod entry;
mod error;
mod id;
mod read;
mod registry;
mod renderer;
mod requires;
mod version;
mod walk;

pub use chain::{Chosen, NotAvailable, NotAvailableReason, fallback_chain};
pub use check::{RegistryFinding, check_registry};
pub use entry::ComponentEntry;
pub use error::RegistryError;
pub use id::{ComponentId, MAX_COMPONENT_ID_BYTES};
pub use registry::{
    ChainBound, ComponentRegistry, MAX_COMPONENTS, MAX_FALLBACK_CHAIN, MAX_REGISTRY_BYTES,
    MAX_RENDERERS, MAX_REQUIRES, MAX_WALK_NODES,
};
pub use renderer::Renderer;
pub use version::ComponentVersion;
