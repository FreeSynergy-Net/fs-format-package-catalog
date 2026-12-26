//! Shared helpers of the rows: a small catalog written from parts, and the default read.
#![allow(dead_code)]

pub mod built;
pub mod components;
pub mod profile_text;
pub mod ready_artifact;
pub mod schema3;
pub mod writing;

use fs_format_package_catalog::{Catalog, CatalogLimits, ParseError, parse};

/// A catalog root with `attributes` around `body`.
pub fn catalog(attributes: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<components version=\"1.0\" origin=\"freesynergy\" {attributes}>\n{body}</components>\n"
    )
}

/// One component with id, name and summary, plus `inner`.
pub fn component(id: &str, inner: &str) -> String {
    format!(
        "<component type=\"desktop-application\"><id>{id}</id><name>Name of {id}</name><summary>Summary of {id}</summary>{inner}</component>\n"
    )
}

/// A good artifact.
pub fn artifact() -> String {
    let sha = "ab".repeat(32);
    format!(
        "<artifact type=\"binary\" platform=\"x86_64-linux-gnu\"><location>https://x/a.tar.gz</location><checksum type=\"sha256\">{sha}</checksum><size type=\"download\">10</size></artifact>"
    )
}

/// A good catalog with serial 7 and the components `body`.
pub fn good(body: &str) -> String {
    catalog("fs-serial=\"7\" fs-expires=\"9\"", body)
}

/// Read with the default limits.
pub fn read(xml: &str) -> Result<Catalog, ParseError> {
    parse(xml.as_bytes(), &CatalogLimits::default())
}

/// Read with `limits`.
pub fn read_with(xml: &str, limits: &CatalogLimits) -> Result<Catalog, ParseError> {
    parse(xml.as_bytes(), limits)
}

/// The format-2 example of the catalog repository as this crate reads it: `tests/data/catalog.example.schema-2.xml`, the committed
/// copy with the three changes that schema 2 needs (see `tests/data/README.md`: `fs-issued` and an `fs-expires` after it, and
/// `arch` + `platform` as two words per artifact). The unchanged copy stays in `catalog.example.xml`.
pub fn example_with_freshness() -> Vec<u8> {
    let fixed = include_str!("../data/catalog.example.schema-2.xml");
    let original = include_str!("../data/catalog.example.xml");
    let again = original
        .replace("fs-expires=\"0\"", "fs-issued=\"0\" fs-expires=\"1\"")
        .replace(
            "platform=\"x86_64-linux-gnu\"",
            "arch=\"x86_64\" platform=\"linux\"",
        );
    assert_eq!(
        again, fixed,
        "the schema 2 copy is the original with the documented replacements only"
    );
    fixed.as_bytes().to_vec()
}
