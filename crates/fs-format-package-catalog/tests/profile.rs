//! Rows on the platform profile data: the ONE reader `PlatformProfile::from_toml`, its refusals each with a control twin, and
//! the two profile files of the tests (iOS and Linux).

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

fn profile(extra_top: &str, ours: &str, third: &str) -> String {
    format!("platform = \"p\"\n{extra_top}\n[backends]\nours = {ours}\nthird-party = {third}\n")
}

#[test]
fn every_refusal_of_the_reader_has_a_control_twin() {
    let good = profile("", "[\"native\"]", "[]");
    assert!(
        PlatformProfile::from_toml(&good).is_ok(),
        "control: an empty list is a profile that allows nothing"
    );
    let cases: Vec<(&str, String, ProfileError)> = vec![
        (
            "not toml",
            "platform = ".to_owned(),
            ProfileError::NotToml {
                message: String::new(),
            },
        ),
        (
            "an unknown top key",
            profile("colour = \"red\"", "[]", "[]"),
            ProfileError::UnknownKey {
                key: "colour".into(),
            },
        ),
        (
            "an unknown key in backends",
            good.replace("third-party", "third_party"),
            ProfileError::UnknownKey {
                key: "third_party".into(),
            },
        ),
        (
            "an unknown backend",
            profile("", "[\"gopher\"]", "[]"),
            ProfileError::UnknownBackend,
        ),
        (
            "a backend in capitals",
            profile("", "[\"Native\"]", "[]"),
            ProfileError::UnknownBackend,
        ),
        (
            "a doubled backend",
            profile("", "[\"data\", \"data\"]", "[]"),
            ProfileError::DoubledBackend,
        ),
        (
            "no platform",
            good.replace("platform = \"p\"\n", ""),
            ProfileError::Missing { key: "platform" },
        ),
        (
            "no backends table",
            "platform = \"p\"\n".to_owned(),
            ProfileError::Missing { key: "backends" },
        ),
        (
            "no ours list",
            good.replace("ours = [\"native\"]\n", ""),
            ProfileError::Missing { key: "ours" },
        ),
        (
            "no third-party list",
            good.replace("third-party = []\n", ""),
            ProfileError::Missing { key: "third-party" },
        ),
        (
            "a platform that is no word",
            good.replace("\"p\"", "\"a b\""),
            ProfileError::BadValue { key: "platform" },
        ),
        (
            "a platform that is a number",
            good.replace("\"p\"", "5"),
            ProfileError::BadValue { key: "platform" },
        ),
        (
            "a sandbox that is no word",
            profile("sandbox = \"../x\"", "[]", "[]"),
            ProfileError::BadValue { key: "sandbox" },
        ),
        (
            "a runtime that is a list",
            profile("wasm-runtime = [\"a\"]", "[]", "[]"),
            ProfileError::BadValue {
                key: "wasm-runtime",
            },
        ),
        (
            "a list that is a text",
            good.replace("[\"native\"]", "\"native\""),
            ProfileError::BadValue { key: "ours" },
        ),
        (
            "a backend that is a number",
            profile("", "[1]", "[]"),
            ProfileError::BadValue { key: "ours" },
        ),
    ];
    refuse_all(cases);
}

fn refuse_all(cases: Vec<(&str, String, ProfileError)>) {
    for (what, text, expected) in cases {
        let got = PlatformProfile::from_toml(&text).expect_err(what);
        match (&got, &expected) {
            (ProfileError::NotToml { .. }, ProfileError::NotToml { .. }) => {}
            _ => assert_eq!(got, expected, "{what}"),
        }
    }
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

#[test]
fn a_profile_that_names_no_sandbox_still_reads_third_party_native_is_refused_when_chosen() {
    // The file stays valid data; the refusal `native-needs-sandbox` is the answer of `choose_backend` (rows in ready.rs).
    let text = profile("", "[\"native\"]", "[\"native\"]");
    let read = PlatformProfile::from_toml(&text).expect("reads");
    assert_eq!(read.sandbox, None);
}

#[test]
fn the_sandbox_is_a_closed_set_each_word_reads_and_each_unknown_word_refuses_the_profile() {
    let words = [
        ("landlock-seccomp", Sandbox::LandlockSeccomp),
        ("bubblewrap", Sandbox::Bubblewrap),
        ("app-sandbox", Sandbox::AppSandbox),
        ("appcontainer", Sandbox::AppContainer),
        ("android-isolated", Sandbox::AndroidIsolated),
    ];
    assert_eq!(
        words.len(),
        Sandbox::ALL.len(),
        "the set has these five words"
    );
    for (word, expected) in words {
        let read =
            PlatformProfile::from_toml(&profile(&format!("sandbox = \"{word}\""), "[]", "[]"))
                .unwrap_or_else(|error| panic!("control: {word} reads: {error}"));
        assert_eq!(read.sandbox, Some(expected));
        assert_eq!(expected.word(), word);
    }
    for typo in [
        "landlock",
        "landlock_seccomp",
        "Bubblewrap",
        "APP-SANDBOX",
        "app-sandbox2",
        "none",
        "bubblewrap-x",
        "android",
        "firejail",
    ] {
        let got = PlatformProfile::from_toml(&profile(
            &format!("sandbox = \"{typo}\""),
            "[\"native\"]",
            "[\"native\"]",
        ));
        assert_eq!(got, Err(ProfileError::UnknownSandbox), "{typo}");
    }
}

#[test]
fn the_refusal_of_an_unknown_sandbox_does_not_echo_the_word() {
    let secret = "not-a-sandbox-word-9d1f";
    let error =
        PlatformProfile::from_toml(&profile(&format!("sandbox = \"{secret}\""), "[]", "[]"))
            .expect_err("refused");
    assert!(!format!("{error} {error:?}").contains(secret));
    let control = PlatformProfile::from_toml(&profile("sandbox = \"bubblewrap\"", "[]", "[]"));
    assert!(control.is_ok());
}

#[test]
fn a_sandbox_that_is_not_text_is_a_bad_value_not_an_unknown_word() {
    assert_eq!(
        PlatformProfile::from_toml(&profile("sandbox = 5", "[]", "[]")),
        Err(ProfileError::BadValue { key: "sandbox" })
    );
    assert_eq!(
        PlatformProfile::from_toml(&profile("sandbox = \"\"", "[]", "[]")),
        Err(ProfileError::BadValue { key: "sandbox" })
    );
}
