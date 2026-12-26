//! Rows on the artifact of the chosen release: `native` and `wasm` are ready only when the newest installable release has an
//! artifact whose `platform` is the profile's platform by exact name; `data` and `remote` do not need one. Each rule has a
//! control twin. The `arch` rows are in `ready_artifact_arch.rs`.

mod common;

use common::ready_artifact::{NATIVE, WASM, offer, profile, stable};
use common::schema3::{DIGEST as SHA, release};
use fs_format_package_catalog::{
    Backend, NotReady, PublisherClass, choose_backend, chosen_release,
};

const OURS: PublisherClass = PublisherClass::Ours;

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
