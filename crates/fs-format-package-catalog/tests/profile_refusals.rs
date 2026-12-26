//! Rows on the refusals of the profile reader: each refusal has a control twin.

mod common;

use common::profile_text::profile;
use fs_format_package_catalog::{PlatformProfile, ProfileError};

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
