//! Shared fixtures of the rows on the artifact of the chosen release.
#![allow(dead_code)]

use super::schema3::{DIGEST, release, with_releases};
use fs_format_package_catalog::{PlatformProfile, SoftwareOffer};

/// A native offer for linux.
pub const NATIVE: [(&str, &str); 2] = [("fs:backends", "native"), ("fs:platforms.native", "linux")];
/// A wasm offer for linux.
pub const WASM: [(&str, &str); 4] = [
    ("fs:backends", "wasm"),
    ("fs:platforms.wasm", "linux"),
    ("fs:wasm-digest", DIGEST),
    ("fs:wasm-contract", "1.0"),
];

/// The linux profile, with an `arch` when given.
pub fn profile(arch: Option<&str>) -> PlatformProfile {
    let arch = arch.map_or(String::new(), |a| format!("arch = \"{a}\"\n"));
    PlatformProfile::from_toml(&format!(
        "platform = \"linux\"\n{arch}[backends]\nours = [\"native\", \"wasm\", \"remote\", \"data\"]\nthird-party = []\n"
    ))
    .expect("profile")
}

/// An offer read from `values` and the `releases` text.
pub fn offer(values: &[(&str, &str)], releases: &str) -> SoftwareOffer {
    let xml = with_releases("3", values, releases);
    super::read(&xml).expect("reads").offers.remove(0)
}

/// A stable release with these `(platform, arch)` artifacts.
pub fn stable(version: &str, artifacts: &[(&str, &str)]) -> String {
    release(version, "stable", artifacts)
}
