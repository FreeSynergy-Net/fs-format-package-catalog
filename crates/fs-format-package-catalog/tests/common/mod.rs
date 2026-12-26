//! Shared helpers of the rows: a small catalog written from parts, and the default read.
#![allow(dead_code)]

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
