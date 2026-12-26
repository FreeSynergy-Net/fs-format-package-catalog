//! Rows on the derived answers: `needs_native`, `platform_ready` and `choose_backend` per platform profile and publisher
//! class. Each rule has a control twin (the same package with the one thing changed that makes it pass).

mod common;

use common::schema3::{release, with_releases};
use fs_format_package_catalog::{
    NotReady, PlatformProfile, PublisherClass, SoftwareOffer, choose_backend, needs_native,
    platform_ready,
};

const THIRD: PublisherClass = PublisherClass::ThirdParty;
const OURS: PublisherClass = PublisherClass::Ours;

const IOS: &str = include_str!("data/profiles/ios.toml");
const LINUX: &str = include_str!("data/profiles/linux.toml");

fn ios() -> PlatformProfile {
    PlatformProfile::from_toml(IOS).expect("ios")
}

fn linux() -> PlatformProfile {
    PlatformProfile::from_toml(LINUX).expect("linux")
}

/// The first offer of a schema 3 catalog with these custom values.
fn offer(values: &[(&str, &str)]) -> SoftwareOffer {
    let artifacts = [("ios", "arm64"), ("linux", "x86_64"), ("windows", "x86_64")];
    let xml = with_releases("3", values, &release("1.0", "stable", &artifacts));
    common::read(&xml).expect("reads").offers.remove(0)
}

#[test]
fn needs_native_is_true_only_when_every_declared_backend_is_native() {
    assert!(needs_native(&offer(&[("fs:backends", "native")])));
    assert!(!needs_native(&offer(&[("fs:backends", "data")])));
    assert!(!needs_native(&offer(&[("fs:backends", "native, data"),])));
    assert!(!needs_native(&offer(&[("fs:backends", "remote")])));
    assert!(
        !needs_native(&offer(&[("fs:maker", "x")])),
        "nothing declared is not 'needs native'"
    );
}

#[test]
fn a_package_that_declares_no_backends_is_not_ready_anywhere() {
    let plain = offer(&[("fs:maker", "x")]);
    for profile in [ios(), linux()] {
        for class in [OURS, THIRD] {
            assert_eq!(
                choose_backend(&plain, &profile, class),
                Err(NotReady::NoBackendsDeclared)
            );
            assert!(!platform_ready(&plain, &profile, class));
        }
    }
    assert!(
        platform_ready(&offer(&[("fs:backends", "data")]), &ios(), THIRD),
        "control: a declared one is ready"
    );
}

#[test]
fn the_reasons_have_their_words() {
    let words: Vec<&str> = [
        NotReady::NoBackendsDeclared,
        NotReady::NoAllowedBackend,
        NotReady::NoArtifactForPlatform,
        NotReady::NativeNeedsSandbox,
    ]
    .into_iter()
    .map(NotReady::word)
    .collect();
    assert_eq!(
        words,
        [
            "no-backends-declared",
            "no-allowed-backend",
            "no-artifact-for-platform",
            "native-needs-sandbox"
        ]
    );
    assert_eq!(NotReady::NoAllowedBackend.to_string(), "no-allowed-backend");
}

#[test]
fn a_third_party_whose_every_backend_is_native_is_not_ios_ready_and_the_catalog_says_so() {
    let values = [
        ("fs:backends", "native"),
        ("fs:platforms.native", "ios, linux"),
    ];
    let package = offer(&values);
    assert!(needs_native(&package));
    assert!(!platform_ready(&package, &ios(), THIRD));
    assert!(platform_ready(&package, &linux(), THIRD));
}
