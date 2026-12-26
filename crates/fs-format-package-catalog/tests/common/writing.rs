//! Helpers of the rows on the writer: the default limits, read, write, and the round trip that every writer row ends with.
#![allow(dead_code)]

use fs_format_package_catalog::{Catalog, CatalogLimits, Sha256, parse, write};

pub fn limits() -> CatalogLimits {
    CatalogLimits::default()
}

pub fn read(bytes: &[u8]) -> Catalog {
    parse(bytes, &limits()).expect("reads")
}

pub fn written(catalog: &Catalog) -> Vec<u8> {
    write(catalog, &limits()).expect("writes")
}

/// Write, parse, and compare everything the value holds; the digest is that of the written bytes and nothing is left out.
pub fn round_trip(catalog: &Catalog) -> Vec<u8> {
    let bytes = written(catalog);
    let again = read(&bytes);
    assert_eq!(again.head, catalog.head);
    assert_eq!(again.offers, catalog.offers);
    assert_eq!(again.left_out, []);
    assert_eq!(again.digest, Sha256::of(&bytes));
    assert_eq!(
        written(&again),
        bytes,
        "writing the read-back value gives the same bytes"
    );
    bytes
}

pub fn example() -> Catalog {
    read(&super::example_with_freshness())
}
