//! Rows on the `sandbox` key of a profile: a closed set of words, never echoed when unknown.

mod common;

use common::profile_text::profile;
use fs_format_package_catalog::{PlatformProfile, ProfileError, Sandbox};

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
