//! Rows on the `arch` of an artifact: when the profile names an `arch`, the artifact must carry exactly that one; an artifact
//! that can lack one never fits it. Each rule has a control twin.

mod common;

use common::ready_artifact::{NATIVE, WASM, offer, profile, stable};
use fs_format_package_catalog::{
    Backend, NotReady, PlatformProfile, ProfileError, PublisherClass, SoftwareOffer, choose_backend,
};

const OURS: PublisherClass = PublisherClass::Ours;

#[test]
fn the_arch_must_agree_when_the_profile_names_one() {
    let artifacts = stable("1.0", &[("linux", "x86_64")]);
    let package = offer(&NATIVE, &artifacts);
    assert_eq!(
        choose_backend(&package, &profile(Some("x86_64")), OURS),
        Ok(Backend::Native),
        "control: the same arch"
    );
    assert_eq!(
        choose_backend(&package, &profile(Some("aarch64")), OURS),
        Err(NotReady::NoArtifactForPlatform),
        "an artifact of another arch"
    );
    assert_eq!(
        choose_backend(&package, &profile(None), OURS),
        Ok(Backend::Native),
        "control: a profile without an arch accepts every arch"
    );
    let two = offer(
        &NATIVE,
        &stable("1.0", &[("linux", "x86_64"), ("linux", "aarch64")]),
    );
    assert_eq!(
        choose_backend(&two, &profile(Some("aarch64")), OURS),
        Ok(Backend::Native),
        "control: one of two artifacts fits"
    );
    // the words are compared as words: no joined string, no part match
    let triple = offer(&NATIVE, &stable("1.0", &[("linux", "x86_64-linux-gnu")]));
    assert_eq!(
        choose_backend(&triple, &profile(Some("x86_64")), OURS),
        Err(NotReady::NoArtifactForPlatform)
    );
}

/// The value of a schema 1 style artifact: a platform and no arch (a schema 2 or 3 file always pairs the two words).
fn without_arch(mut package: SoftwareOffer) -> SoftwareOffer {
    for release in &mut package.releases {
        for artifact in &mut release.artifacts {
            artifact.arch = None;
        }
    }
    package
}

#[test]
fn an_artifact_without_an_arch_never_fits_a_profile_that_names_one() {
    for values in [&NATIVE[..], &WASM[..]] {
        let word = if values == &NATIVE[..] {
            Backend::Native
        } else {
            Backend::Wasm
        };
        let artifacts = stable("1.0", &[("linux", "x86_64")]);
        assert_eq!(
            choose_backend(&offer(values, &artifacts), &profile(Some("x86_64")), OURS),
            Ok(word),
            "control: the artifact names the matching arch"
        );
        let unknown = without_arch(offer(values, &artifacts));
        assert_eq!(
            choose_backend(&unknown, &profile(Some("x86_64")), OURS),
            Err(NotReady::NoArtifactForPlatform),
            "raised: no arch on the artifact, the profile names one"
        );
        assert_eq!(
            choose_backend(&unknown, &profile(None), OURS),
            Ok(word),
            "control: the profile names no arch, the platform alone decides"
        );
    }
}

#[test]
fn the_profile_arch_is_a_plain_word_and_optional() {
    let text = |arch: &str| {
        format!("platform = \"linux\"\narch = {arch}\n[backends]\nours = []\nthird-party = []\n")
    };
    assert_eq!(
        PlatformProfile::from_toml(&text("\"x86_64\""))
            .expect("reads")
            .arch
            .as_deref(),
        Some("x86_64")
    );
    for bad in ["\"x86 64\"", "5", "[\"a\"]", "\"\""] {
        assert_eq!(
            PlatformProfile::from_toml(&text(bad)),
            Err(ProfileError::BadValue { key: "arch" }),
            "{bad}"
        );
    }
}
