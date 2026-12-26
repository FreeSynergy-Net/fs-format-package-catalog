//! Rows on the artifact of the chosen release: `native` and `wasm` are ready only when the newest installable release has an
//! artifact whose `platform` is the profile's platform by exact name (and, when the profile names an `arch`, whose `arch` equals it: an artifact without one never fits);
//! `data` and `remote` do not need one. Each rule has a control twin.

mod common;

use common::schema3::{DIGEST as SHA, release, with_releases};
use fs_format_package_catalog::{
    Backend, NotReady, PlatformProfile, PublisherClass, SoftwareOffer, choose_backend,
    chosen_release,
};

const OURS: PublisherClass = PublisherClass::Ours;

const NATIVE: [(&str, &str); 2] = [("fs:backends", "native"), ("fs:platforms.native", "linux")];
const WASM: [(&str, &str); 4] = [
    ("fs:backends", "wasm"),
    ("fs:platforms.wasm", "linux"),
    ("fs:wasm-digest", SHA),
    ("fs:wasm-contract", "1.0"),
];

fn profile(arch: Option<&str>) -> PlatformProfile {
    let arch = arch.map_or(String::new(), |a| format!("arch = \"{a}\"\n"));
    PlatformProfile::from_toml(&format!(
        "platform = \"linux\"\n{arch}[backends]\nours = [\"native\", \"wasm\", \"remote\", \"data\"]\nthird-party = []\n"
    ))
    .expect("profile")
}

fn offer(values: &[(&str, &str)], releases: &str) -> SoftwareOffer {
    let xml = with_releases("3", values, releases);
    common::read(&xml).expect("reads").offers.remove(0)
}

fn stable(version: &str, artifacts: &[(&str, &str)]) -> String {
    release(version, "stable", artifacts)
}

#[test]
fn native_and_wasm_need_an_artifact_of_the_chosen_release_for_the_platform() {
    for values in [&NATIVE[..], &WASM[..]] {
        let word = if values == &NATIVE[..] {
            Backend::Native
        } else {
            Backend::Wasm
        };
        let right = offer(values, &stable("1.0", &[("linux", "x86_64")]));
        assert_eq!(
            choose_backend(&right, &profile(None), OURS),
            Ok(word),
            "control: an artifact for the platform"
        );
        let other = offer(values, &stable("1.0", &[("macos", "aarch64")]));
        assert_eq!(
            choose_backend(&other, &profile(None), OURS),
            Err(NotReady::NoArtifactForPlatform),
            "an artifact for another platform"
        );
        let none = offer(values, "");
        assert_eq!(
            choose_backend(&none, &profile(None), OURS),
            Err(NotReady::NoArtifactForPlatform),
            "no release, no artifact"
        );
        let unnamed = offer(
            values,
            &format!(
                "<release version=\"1.0\"><artifacts><artifact type=\"binary\"><location>https://x/a</location><checksum type=\"sha256\">{SHA}</checksum><size type=\"download\">1</size></artifact></artifacts></release>"
            ),
        );
        assert_eq!(
            choose_backend(&unnamed, &profile(None), OURS),
            Err(NotReady::NoArtifactForPlatform),
            "a platform independent artifact is not an artifact for the platform"
        );
    }
}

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
        let mixed = without_arch(offer(values, &stable("1.0", &[("linux", "x86_64")])));
        assert_eq!(
            choose_backend(&mixed, &profile(None), OURS),
            Ok(word),
            "control: no arch on either side"
        );
    }
}

#[test]
fn only_the_chosen_release_counts() {
    let both = format!(
        "{}{}",
        stable("1.0", &[("linux", "x86_64")]),
        stable("2.0", &[("macos", "aarch64")])
    );
    let package = offer(&NATIVE, &both);
    assert_eq!(
        choose_backend(&package, &profile(None), OURS),
        Err(NotReady::NoArtifactForPlatform),
        "the newest release (2.0) has none for linux, an older one does not help"
    );
    let fits = format!(
        "{}{}",
        stable("1.0", &[("macos", "aarch64")]),
        stable("2.0", &[("linux", "x86_64")])
    );
    assert_eq!(
        choose_backend(&offer(&NATIVE, &fits), &profile(None), OURS),
        Ok(Backend::Native),
        "control: the newest has it, wherever it stands in the file"
    );
}

#[test]
fn the_chosen_release_is_the_newest_installable_one() {
    let xml = format!(
        "{}{}{}{}{}",
        stable("1.9", &[("linux", "x86_64")]),
        stable("1.10", &[("linux", "x86_64")]),
        release("3.0", "development", &[("linux", "x86_64")]),
        stable("2.0", &[]),
        stable("not a version", &[("linux", "x86_64")]),
    );
    let package = offer(&NATIVE, &xml);
    let chosen = chosen_release(&package).expect("a release");
    assert_eq!(
        chosen.version, "1.10",
        "ordered as versions (1.10 after 1.9), development, no artifact and no version are skipped"
    );
    assert!(chosen_release(&offer(&NATIVE, "")).is_none());
    let only_development = release("1.0", "development", &[("linux", "x86_64")]);
    assert!(chosen_release(&offer(&NATIVE, &only_development)).is_none());
    assert_eq!(
        choose_backend(&offer(&NATIVE, &only_development), &profile(None), OURS),
        Err(NotReady::NoArtifactForPlatform)
    );
}

#[test]
fn data_and_remote_need_no_artifact() {
    let data = offer(&[("fs:backends", "data")], "");
    assert_eq!(
        choose_backend(&data, &profile(None), OURS),
        Ok(Backend::Data)
    );
    let remote = offer(
        &[
            ("fs:backends", "remote"),
            ("fs:remote-contract", "1.0"),
            ("fs:remote-needs-server", "true"),
        ],
        &stable("1.0", &[("macos", "aarch64")]),
    );
    assert_eq!(
        choose_backend(&remote, &profile(None), OURS),
        Ok(Backend::Remote)
    );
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
            Err(fs_format_package_catalog::ProfileError::BadValue { key: "arch" }),
            "{bad}"
        );
    }
}
