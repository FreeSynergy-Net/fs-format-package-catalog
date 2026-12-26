//! Rows on the platform profile data: the ONE reader `PlatformProfile::from_toml` and the two profile files of the tests (iOS and
//! Linux), with the size bound. The refusals and the sandbox word are in `profile_refusals.rs` and `profile_sandbox.rs`.

mod common;

use common::profile_text::profile;
use fs_format_package_catalog::{
    Backend, MAX_PROFILE_BYTES, PlatformProfile, ProfileError, PublisherClass, Sandbox,
};

const IOS: &str = include_str!("data/profiles/ios.toml");
const LINUX: &str = include_str!("data/profiles/linux.toml");

#[test]
fn the_ios_and_linux_profiles_read() {
    let ios = PlatformProfile::from_toml(IOS).expect("ios reads");
    assert_eq!(ios.platform, "ios");
    assert_eq!(ios.wasm_runtime.as_deref(), Some("webkit"));
    assert_eq!(ios.sandbox, None);
    assert_eq!(
        ios.allowed(PublisherClass::Ours),
        [
            Backend::Native,
            Backend::Wasm,
            Backend::Remote,
            Backend::Data
        ]
    );
    assert_eq!(
        ios.allowed(PublisherClass::ThirdParty),
        [Backend::Wasm, Backend::Remote, Backend::Data]
    );
    let linux = PlatformProfile::from_toml(LINUX).expect("linux reads");
    assert_eq!(linux.sandbox, Some(Sandbox::LandlockSeccomp));
    assert_eq!(linux.allowed(PublisherClass::ThirdParty).len(), 4);
}

#[test]
fn the_size_of_a_profile_is_bounded_with_a_twin_at_the_bound() {
    let base = profile("", "[]", "[]");
    let comment = |len: usize| format!("{base}#{}\n", "x".repeat(len - base.len() - 2));
    assert!(
        PlatformProfile::from_toml(&comment(MAX_PROFILE_BYTES)).is_ok(),
        "control: exactly at the bound"
    );
    assert_eq!(
        PlatformProfile::from_toml(&comment(MAX_PROFILE_BYTES + 1)),
        Err(ProfileError::TooBig)
    );
}
