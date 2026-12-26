//! The typed values of the catalog: serial, expiry as an instant, the digest of the input, and the checksum of an artifact.
//! Each refusal has a control twin (the same file one step inside passes); the digest rows are proven against vectors
//! made with `sha256sum`, not with this crate.

mod common;

use std::fmt::Write;

use common::{artifact, catalog, component, good, read};
use fs_core_time::Utc;
use fs_format_package_catalog::{CatalogLimits, NotSha256Hex, ParseError, Serial, Sha256, parse};

/// `printf '<components fs-serial="1"/>' | sha256sum`
const TINY_DIGEST: &str = "2add623566d5abfa7a087066e7b7b991c62e9ceece065c00ab3501d18e561fe8";
/// The same with `fs-serial="2"`: one byte differs.
const TINY_DIGEST_ONE_BYTE_OTHER: &str =
    "2822c213fcd0be2495e837ae0033503068e5f6f8436c89ce95230372bc6e2029";
/// `printf abc | sha256sum` (the FIPS 180 vector)
const ABC_DIGEST: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
/// `sha256sum tests/data/catalog.xml`
const REAL_DIGEST: &str = "6140060a685715850c615a391289a2db0f53f935dfd76f8740a994dac6765400";

fn serial_of(attributes: &str) -> Serial {
    read(&catalog(attributes, "")).expect("reads").head.serial
}

#[test]
fn the_serial_is_typed_and_round_trips() {
    assert_eq!(serial_of("fs-serial=\"7\""), Serial::new(7));
    assert_eq!(serial_of("fs-serial=\"7\"").get(), 7);
    assert_eq!(serial_of("fs-serial=\"7\"").to_string(), "7");
    assert!(serial_of("fs-serial=\"7\"") < serial_of("fs-serial=\"10\""));
    assert_ne!(serial_of("fs-serial=\"7\""), serial_of("fs-serial=\"8\""));
}

#[test]
fn expires_is_exact_milliseconds_and_absent_is_none() {
    let head = read(&good("")).expect("reads").head;
    assert_eq!(head.expires, Some(Utc::from_millis(9000)));
    let at = |written: &str| {
        read(&catalog(
            &format!("fs-serial=\"1\" fs-expires=\"{written}\""),
            "",
        ))
        .map(|c| c.head.expires.map(|utc| utc.millis()))
    };
    assert_eq!(at("1801089004"), Ok(Some(1_801_089_004_000)));
    assert_eq!(at("0"), Ok(Some(0)));
    assert_eq!(
        read(&catalog("fs-serial=\"1\"", "")).map(|c| c.head.expires),
        Ok(None)
    );
}

#[test]
fn expires_out_of_range_is_refused_with_one_fixed_code() {
    let at = |written: &str| {
        read(&catalog(
            &format!("fs-serial=\"1\" fs-expires=\"{written}\""),
            "",
        ))
        .map(|c| c.head.expires.map(|utc| utc.millis()))
    };
    // Control: the last second of the year 9999 reads; the next second has no canonical text.
    assert_eq!(at("253402300799"), Ok(Some(253_402_300_799_000)));
    assert_eq!(at("253402300800"), Err(ParseError::ExpiresOutOfRange));
    // 18446744073709551 s fits u64 as milliseconds but not i64; one more second overflows u64 (checked multiplication).
    assert_eq!(at("18446744073709551"), Err(ParseError::ExpiresOutOfRange));
    assert_eq!(at("18446744073709552"), Err(ParseError::ExpiresOutOfRange));
    assert_eq!(
        at("18446744073709551615"),
        Err(ParseError::ExpiresOutOfRange)
    );
    // A number that is not a number keeps its own code.
    assert_eq!(
        at("soon"),
        Err(ParseError::NotANumber {
            attribute: "fs-expires"
        })
    );
    let text = ParseError::ExpiresOutOfRange.to_string();
    assert_eq!(text, "fs-expires is out of the range of an instant");
}

#[test]
fn the_digest_is_the_sha256_of_the_exact_input() {
    let tiny = b"<components fs-serial=\"1\"/>";
    let digest = parse(tiny, &CatalogLimits::default())
        .expect("reads")
        .digest;
    assert_eq!(digest.to_hex(), TINY_DIGEST);
    assert_eq!(digest.to_string(), TINY_DIGEST);
    assert_eq!(digest, Sha256::from_hex(TINY_DIGEST).expect("hex"));
    // Mutant twin: one byte changes the input, so the digest changes (and is the other vector).
    let other = parse(b"<components fs-serial=\"2\"/>", &CatalogLimits::default())
        .expect("reads")
        .digest;
    assert_ne!(other, digest);
    assert_eq!(other.to_hex(), TINY_DIGEST_ONE_BYTE_OTHER);
    // The digest covers the bytes as given: a trailing newline is another input.
    let newline = parse(
        b"<components fs-serial=\"1\"/>\n",
        &CatalogLimits::default(),
    )
    .expect("reads")
    .digest;
    assert_ne!(newline, digest);
    assert_eq!(Sha256::of(b"abc").to_hex(), ABC_DIGEST);
}

#[test]
fn the_digest_of_the_real_catalog_is_that_of_the_file() {
    let real = include_bytes!("data/catalog.xml");
    let catalog = parse(real, &CatalogLimits::default()).expect("reads");
    assert_eq!(catalog.digest.to_hex(), REAL_DIGEST);
}

#[test]
fn the_hex_of_a_digest_is_lower_case_64_digits_and_nothing_else() {
    let good_hex = "ab".repeat(32);
    let value = Sha256::from_hex(&good_hex).expect("control: 64 lower-case digits");
    assert_eq!(value.to_hex(), good_hex);
    assert_eq!(value.as_bytes(), &[0xab; 32]);
    assert_eq!(format!("{value:?}"), format!("Sha256({good_hex})"));
    assert_eq!(Sha256::from_hex(&"AB".repeat(32)), Err(NotSha256Hex));
    assert_eq!(Sha256::from_hex(&good_hex[..63]), Err(NotSha256Hex));
    assert_eq!(Sha256::from_hex(&format!("{good_hex}a")), Err(NotSha256Hex));
    assert_eq!(Sha256::from_hex(""), Err(NotSha256Hex));
    assert_eq!(
        Sha256::from_hex(&format!("g{}", &good_hex[1..])),
        Err(NotSha256Hex)
    );
    assert_eq!(
        Sha256::from_hex(&format!(" {}", &good_hex[1..])),
        Err(NotSha256Hex)
    );
    // Not ASCII but 64 bytes long: refused, no panic.
    assert_eq!(
        Sha256::from_hex(&format!("{}é", "a".repeat(62))),
        Err(NotSha256Hex)
    );
    assert_eq!(NotSha256Hex.to_string(), "not 64 lower-case hex digits");
    // Every one of the 256 byte values survives hex and back.
    let mut all = String::new();
    for b in 0..=255_u8 {
        write!(all, "{b:02x}").expect("a string takes text");
    }
    for start in [0, 64, 128, 192] {
        let part = &all[start * 2..start * 2 + 64];
        assert_eq!(Sha256::from_hex(part).expect("hex").to_hex(), part);
    }
}

#[test]
fn an_artifact_carries_its_checksum_typed_and_a_bad_one_is_left_out() {
    let xml = good(&component(
        "a",
        &format!(
            "<releases><release version=\"1\"><artifacts>{}</artifacts></release></releases>",
            artifact()
        ),
    ));
    let read_back = read(&xml).expect("reads");
    let artifact = &read_back.offers[0].releases[0].artifacts[0];
    assert_eq!(
        artifact.sha256,
        Sha256::from_hex(&"ab".repeat(32)).expect("hex")
    );
    for bad in [
        "AB".repeat(32),
        "ab".repeat(32)[..63].to_owned(),
        format!("{}a", "ab".repeat(32)),
    ] {
        let broken = xml.replace(&"ab".repeat(32), &bad);
        let kept = &read(&broken).expect("reads").offers[0].releases[0].artifacts;
        assert!(
            kept.is_empty(),
            "a checksum of {} characters is left out",
            bad.len()
        );
        assert_eq!(read(&broken).expect("reads").left_out.len(), 1);
    }
}
