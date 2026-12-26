//! Fuzz-like rows: no input makes the parse panic; it answers with a catalog or an error, never more.

mod common;

use common::{component, good, read};
use fs_format_package_catalog::{CatalogLimits, ParseError, parse};

const REAL: &[u8] = include_bytes!("data/catalog.xml");
const EXAMPLE: &[u8] = include_bytes!("data/catalog.example.xml");

#[test]
fn every_cut_of_the_example_and_many_of_the_real_catalog() {
    let limits = CatalogLimits::default();
    for end in 0..EXAMPLE.len() {
        let _ = parse(&EXAMPLE[..end], &limits);
    }
    let fixed = common::example_with_freshness();
    for end in 0..fixed.len() {
        let _ = parse(&fixed[..end], &limits);
    }
    assert!(
        parse(&fixed, &limits).is_ok(),
        "control: the whole fixed example reads"
    );
    for end in (0..REAL.len()).step_by(97) {
        let _ = parse(&REAL[..end], &limits);
    }
    assert!(
        parse(&REAL[..REAL.len() - 20], &limits).is_err(),
        "a cut catalog is not a catalog"
    );
}

#[test]
fn deep_nesting_huge_numbers_and_long_values() {
    let deep = format!("{}{}", "<x>".repeat(5000), "</x>".repeat(5000));
    let _ = read(&good(&component("a", &deep)));
    let _ = read(&good(&component("a", &format!("<custom>{deep}</custom>"))));
    let huge_size = "<releases><release version=\"1\"><artifacts><artifact type=\"binary\"><location>l</location><size type=\"download\">99999999999999999999999</size></artifact></artifacts></release></releases>";
    assert!(read(&good(&component("a", huge_size))).is_ok());
    let long_attribute = format!("fs-serial=\"1\" origin2=\"{}\"", "o".repeat(100_000));
    assert!(read(&common::catalog(&long_attribute, "")).is_ok());
    let long_id = "a".repeat(100_000);
    assert!(matches!(
        read(&good(&component(&long_id, ""))),
        Err(ParseError::BadId { .. })
    ));
}

#[test]
fn odd_documents() {
    for odd in [
        "",
        " ",
        "<",
        "<?xml version=\"1.0\"?>",
        "<components/>",
        "<components fs-serial=\"1\"/>",
        "\u{feff}<components fs-serial=\"1\"/>",
    ] {
        let _ = read(odd);
    }
    let mut noise = 0x2545_f491_u32;
    let mut bytes = Vec::with_capacity(4096);
    for _ in 0..4096 {
        noise ^= noise << 13;
        noise ^= noise >> 17;
        noise ^= noise << 5;
        bytes.push(noise.to_le_bytes()[0]);
    }
    for end in (0..bytes.len()).step_by(61) {
        let _ = parse(&bytes[..end], &CatalogLimits::default());
    }
}
