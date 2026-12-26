//! Pattern: Value Object – whose package it is: the class of the signing key that verified a catalog.

/// Whose package it is. Not a claim of the catalog: the consumer takes it from the CLASS of the signing key that verified the
/// catalog (a key of ours gives [`Ours`](Self::Ours), every other key [`ThirdParty`](Self::ThirdParty)), never from a text the
/// publisher wrote. There is deliberately NO `Default` and no function in this crate that returns a class: a caller that has
/// not verified a key has no class, and a missing class must never turn into `Ours`. The rows in `tests/publisher_class.rs` and
/// the doc tests below hold that.
///
/// ```compile_fail
/// // A class cannot be defaulted: it must come from a verified key.
/// let _class: fs_format_package_catalog::PublisherClass = Default::default();
/// ```
///
/// ```
/// // Control of the line above: naming the class compiles.
/// let _class = fs_format_package_catalog::PublisherClass::ThirdParty;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PublisherClass {
    /// Our own packages.
    Ours,
    /// Every other publisher.
    ThirdParty,
}
