//! A bad icon hash is named, `fs-issued` is digits only, and what the pilot reader does with `fs-serial` and `fs-expires`.
//! Each refusal has a control twin.

mod common;

use common::{catalog, component, good, read};
use fs_format_package_catalog::ParseError;

fn root(attributes: &str) -> Result<fs_format_package_catalog::Catalog, ParseError> {
    read(&catalog(attributes, ""))
}

#[test]
fn a_bad_icon_hash_is_named_not_skipped_and_surrounding_spaces_are_a_bad_hash() {
    let good_hash = "cd".repeat(32);
    let read_icon = |hash: &str| {
        let inner = format!("<icon type=\"remote\" fs-sha256=\"{hash}\">https://x/i.png</icon>");
        read(&good(&component("a", &inner))).expect("reads")
    };
    // Control: a good hash gives the icon and nothing is left out.
    let control = read_icon(&good_hash);
    assert!(control.offers[0].icon.is_some() && control.left_out.is_empty());
    for bad in [
        format!(" {good_hash}"),
        format!("{good_hash} "),
        format!("\t{good_hash}\n"),
        "CD".repeat(32),
        good_hash[..63].to_owned(),
        String::new(),
    ] {
        let catalog = read_icon(&bad);
        assert!(catalog.offers[0].icon.is_none(), "{bad:?}: no icon");
        let reasons: Vec<_> = catalog.left_out.iter().map(|l| l.reason).collect();
        assert_eq!(
            reasons,
            [fs_format_package_catalog::LeftOutReason::IconBadSha256],
            "{bad:?}"
        );
    }
    // A later remote icon with a good hash is still taken; the bad one is named.
    let two = component(
        "a",
        &format!(
            "<icon type=\"remote\" fs-sha256=\"{good_hash}x\">https://x/bad.png</icon><icon type=\"remote\" fs-sha256=\"{good_hash}\">https://x/ok.png</icon>"
        ),
    );
    let both = read(&good(&two)).expect("reads");
    assert_eq!(
        both.offers[0].icon.as_ref().map(|i| i.url.as_str()),
        Some("https://x/ok.png")
    );
    assert_eq!(both.left_out.len(), 1);
    // A remote icon with no fs-sha256 at all is not a malformed hash: not named.
    let none = read(&good(&component(
        "a",
        "<icon type=\"remote\">https://x/i.png</icon>",
    )))
    .expect("reads");
    assert!(none.offers[0].icon.is_none() && none.left_out.is_empty());
}

#[test]
fn the_issue_is_digits_only() {
    let issued = |written: &str| {
        root(&format!("fs-serial=\"1\" fs-issued=\"{written}\""))
            .map(|c| c.head.issued.map(|u| u.millis()))
    };
    assert_eq!(issued("5"), Ok(Some(5000)), "control: plain digits");
    for bad in ["+5", "-5", " 5", "5 ", "", "1_0", "0x5", "५"] {
        assert_eq!(
            issued(bad),
            Err(ParseError::NotANumber {
                attribute: "fs-issued"
            }),
            "{bad:?}"
        );
    }
}

/// The pilot reader (core-homes line) keeps the written text of `fs-serial` and `fs-expires` and takes digits only: a leading
/// `+` is refused like every other form beyond digits. (The earlier pilot line took `+5`; this row flipped with it.)
#[test]
fn the_serial_and_expiry_are_digits_only() {
    let serial =
        |written: &str| root(&format!("fs-serial=\"{written}\"")).map(|c| c.head.serial.get());
    assert_eq!(serial("5"), Ok(5), "control: plain digits");
    for bad in ["-5", " 5", "5 ", "", "1_0"] {
        assert_eq!(
            serial(bad),
            Err(ParseError::NotANumber {
                attribute: "fs-serial"
            }),
            "{bad:?}"
        );
    }
    assert_eq!(
        serial("+5"),
        Err(ParseError::NotANumber {
            attribute: "fs-serial"
        }),
        "a leading plus is refused"
    );
    let expires = |written: &str| {
        root(&format!("fs-serial=\"1\" fs-expires=\"{written}\""))
            .map(|c| c.head.expires.map(|u| u.millis()))
    };
    assert_eq!(expires("5"), Ok(Some(5000)), "control: plain digits");
    for bad in ["-5", " 5", "", "1_0"] {
        assert_eq!(
            expires(bad),
            Err(ParseError::NotANumber {
                attribute: "fs-expires"
            }),
            "{bad:?}"
        );
    }
    assert_eq!(
        expires("+5"),
        Err(ParseError::NotANumber {
            attribute: "fs-expires"
        }),
        "a leading plus is refused"
    );
}
