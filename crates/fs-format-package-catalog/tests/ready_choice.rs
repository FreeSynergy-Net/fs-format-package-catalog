//! Rows on the choice of a backend by platform and publisher class: the order of the package, the artifact of the platform, the sandbox.

mod common;

use common::schema3::{DIGEST as SHA, release, with_releases};
use fs_format_package_catalog::{
    Backend, NotReady, PlatformProfile, PublisherClass, SoftwareOffer, choose_backend,
    platform_ready,
};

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

fn choose(
    values: &[(&str, &str)],
    profile: &PlatformProfile,
    class: PublisherClass,
) -> Result<Backend, NotReady> {
    choose_backend(&offer(values), profile, class)
}

const THIRD: PublisherClass = PublisherClass::ThirdParty;
const OURS: PublisherClass = PublisherClass::Ours;

#[test]
fn ios_lets_third_party_run_wasm_remote_and_data_but_not_native() {
    let native = [("fs:backends", "native"), ("fs:platforms.native", "ios")];
    assert_eq!(
        choose(&native, &ios(), THIRD),
        Err(NotReady::NoAllowedBackend)
    );
    assert_eq!(
        choose(&native, &ios(), OURS),
        Ok(Backend::Native),
        "control: our own native is built into the app"
    );
    let wasm = [
        ("fs:backends", "wasm"),
        ("fs:platforms.wasm", "ios, linux"),
        ("fs:wasm-digest", SHA),
        ("fs:wasm-contract", "1.0"),
    ];
    assert_eq!(choose(&wasm, &ios(), THIRD), Ok(Backend::Wasm));
    assert_eq!(
        choose(
            &[
                ("fs:backends", "remote"),
                ("fs:remote-contract", "1.0"),
                ("fs:remote-needs-server", "true")
            ],
            &ios(),
            THIRD
        ),
        Ok(Backend::Remote)
    );
    assert_eq!(
        choose(&[("fs:backends", "data")], &ios(), THIRD),
        Ok(Backend::Data)
    );
}

#[test]
fn the_first_backend_of_the_package_that_works_is_taken_in_the_package_order() {
    let values = [
        ("fs:backends", "native, wasm, data"),
        ("fs:platforms.native", "ios"),
        ("fs:platforms.wasm", "ios"),
        ("fs:wasm-digest", SHA),
        ("fs:wasm-contract", "1.0"),
    ];
    assert_eq!(
        choose(&values, &ios(), THIRD),
        Ok(Backend::Wasm),
        "native is not allowed to third party on iOS"
    );
    assert_eq!(
        choose(&values, &ios(), OURS),
        Ok(Backend::Native),
        "control: for us the first in order is native"
    );
    let swapped = [
        ("fs:backends", "data, wasm, native"),
        ("fs:platforms.wasm", "ios"),
        ("fs:wasm-digest", SHA),
        ("fs:wasm-contract", "1.0"),
    ];
    assert_eq!(
        choose(&swapped, &ios(), OURS),
        Ok(Backend::Data),
        "the package's order decides, not ours"
    );
}

#[test]
fn native_and_wasm_need_their_platform_named_data_and_remote_do_not() {
    let wasm_elsewhere = [
        ("fs:backends", "wasm"),
        ("fs:platforms.wasm", "linux"),
        ("fs:wasm-digest", SHA),
        ("fs:wasm-contract", "1.0"),
    ];
    assert_eq!(
        choose(&wasm_elsewhere, &ios(), THIRD),
        Err(NotReady::NoArtifactForPlatform)
    );
    let wasm_here = [
        ("fs:backends", "wasm"),
        ("fs:platforms.wasm", "linux, ios"),
        ("fs:wasm-digest", SHA),
        ("fs:wasm-contract", "1.0"),
    ];
    assert_eq!(
        choose(&wasm_here, &ios(), THIRD),
        Ok(Backend::Wasm),
        "control"
    );
    let no_platforms = [("fs:backends", "native")];
    assert_eq!(
        choose(&no_platforms, &linux(), OURS),
        Err(NotReady::NoArtifactForPlatform),
        "no platform named = nothing built"
    );
    assert_eq!(
        choose(
            &[("fs:backends", "native"), ("fs:platforms.native", "linux")],
            &linux(),
            OURS
        ),
        Ok(Backend::Native)
    );
    // a platform is matched by its exact name: the OS tree is the consumer's
    assert_eq!(
        choose(
            &[("fs:backends", "native"), ("fs:platforms.native", "unix")],
            &linux(),
            OURS
        ),
        Err(NotReady::NoArtifactForPlatform)
    );
}

#[test]
fn third_party_native_needs_a_named_sandbox() {
    let native = [("fs:backends", "native"), ("fs:platforms.native", "linux")];
    assert_eq!(
        choose(&native, &linux(), THIRD),
        Ok(Backend::Native),
        "control: the Linux profile names a sandbox"
    );
    let without =
        PlatformProfile::from_toml(&LINUX.replace("sandbox = \"landlock-seccomp\"\n", ""))
            .expect("reads");
    assert_eq!(without.sandbox, None);
    assert_eq!(
        choose(&native, &without, THIRD),
        Err(NotReady::NativeNeedsSandbox)
    );
    assert!(!platform_ready(&offer(&native), &without, THIRD));
    assert_eq!(
        choose(&native, &without, OURS),
        Ok(Backend::Native),
        "our own native needs no sandbox of the profile"
    );
    // a later backend that works still wins over the sandbox refusal
    let then_data = [
        ("fs:backends", "native, data"),
        ("fs:platforms.native", "linux"),
    ];
    assert_eq!(choose(&then_data, &without, THIRD), Ok(Backend::Data));
    assert_eq!(NotReady::NativeNeedsSandbox.word(), "native-needs-sandbox");
}
