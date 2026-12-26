//! The issue and expiry of the catalog head (`fs-issued`, `fs-expires`) and the typed icon hash. Each refusal has a control
//! twin (the same file one step inside passes), and schema 1 is the mutant twin of the schema 2 rules.

mod common;

use common::{catalog, component, good, read};
use fs_core_time::Utc;
use fs_format_package_catalog::ParseError;

fn root(attributes: &str) -> Result<fs_format_package_catalog::Catalog, ParseError> {
    read(&catalog(attributes, ""))
}

#[test]
fn issued_is_read_like_expires_and_schema_one_stays_tolerant() {
    let head = root("fs-serial=\"1\" fs-issued=\"5\" fs-expires=\"9\"")
        .expect("reads")
        .head;
    assert_eq!(head.issued, Some(Utc::from_millis(5000)));
    assert_eq!(
        head.freshness(),
        Some((Utc::from_millis(5000), Utc::from_millis(9000)))
    );
    // Schema 1: either or both may be absent; no check of the order.
    let none = root("fs-serial=\"1\"").expect("reads").head;
    assert_eq!(
        (none.issued, none.expires, none.freshness()),
        (None, None, None)
    );
    let only_issued = root("fs-serial=\"1\" fs-issued=\"5\"").expect("reads").head;
    assert_eq!(
        (only_issued.issued.is_some(), only_issued.freshness()),
        (true, None)
    );
    let backwards = root("fs-serial=\"1\" fs-issued=\"9\" fs-expires=\"5\"")
        .expect("schema 1 reads")
        .head;
    assert!(backwards.freshness().is_some());
    // The same number rules as fs-expires.
    assert_eq!(
        root("fs-serial=\"1\" fs-issued=\"soon\""),
        Err(ParseError::NotANumber {
            attribute: "fs-issued"
        })
    );
    assert_eq!(
        root("fs-serial=\"1\" fs-issued=\"-1\""),
        Err(ParseError::NotANumber {
            attribute: "fs-issued"
        })
    );
    assert_eq!(
        root("fs-serial=\"1\" fs-issued=\"253402300800\""),
        Err(ParseError::ExpiresOutOfRange)
    );
    assert_eq!(
        root("fs-serial=\"1\" fs-issued=\"253402300799\"")
            .map(|c| c.head.issued.map(|u| u.millis())),
        Ok(Some(253_402_300_799_000))
    );
}

#[test]
fn schema_two_needs_issued_and_expires_and_the_expiry_after_the_issue() {
    let two = |rest: &str| root(&format!("fs-serial=\"1\" fs-schema=\"2\" {rest}"));
    // Control: both, expiry after issue.
    let head = two("fs-issued=\"5\" fs-expires=\"6\"")
        .expect("control reads")
        .head;
    assert_eq!(
        head.freshness(),
        Some((Utc::from_millis(5000), Utc::from_millis(6000)))
    );
    assert_eq!(
        two("fs-expires=\"6\"").map(|_| ()),
        Err(ParseError::MissingIssued)
    );
    assert_eq!(two("").map(|_| ()), Err(ParseError::MissingIssued));
    assert_eq!(
        two("fs-issued=\"5\"").map(|_| ()),
        Err(ParseError::MissingExpires)
    );
    assert_eq!(
        two("fs-issued=\"5\" fs-expires=\"5\"").map(|_| ()),
        Err(ParseError::ExpiryNotAfterIssue)
    );
    assert_eq!(
        two("fs-issued=\"6\" fs-expires=\"5\"").map(|_| ()),
        Err(ParseError::ExpiryNotAfterIssue)
    );
    // The same facts under schema 1 pass (mutant twin of the schema rule).
    assert!(root("fs-serial=\"1\" fs-issued=\"5\" fs-expires=\"5\"").is_ok());
    assert!(root("fs-serial=\"1\" fs-expires=\"6\"").is_ok());
    assert_eq!(
        ParseError::ExpiryNotAfterIssue.to_string(),
        "fs-expires is not after fs-issued"
    );
}

#[test]
fn an_icon_hash_is_checked_like_an_artifact_checksum() {
    let icon = |hash: &str| {
        let inner = format!("<icon type=\"remote\" fs-sha256=\"{hash}\">https://x/i.png</icon>");
        read(&good(&component("a", &inner)))
            .expect("reads")
            .offers
            .remove(0)
            .icon
    };
    let good_hash = "cd".repeat(32);
    let found = icon(&good_hash).expect("control: a good hash gives the icon");
    assert_eq!(found.sha256.to_hex(), good_hash);
    assert_eq!(found.url, "https://x/i.png");
    for bad in ["CD".repeat(32), good_hash[..63].to_owned(), String::new()] {
        assert!(
            icon(&bad).is_none(),
            "a hash of {} characters: no icon",
            bad.len()
        );
    }
}
